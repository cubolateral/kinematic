use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Control handles are offsets from their vertex in world units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Vertex {
    pub point: Vec2,
    pub incoming: Vec2,
    pub outgoing: Vec2,
}

impl Vertex {
    pub fn at(point: Vec2) -> Self {
        Self {
            point,
            ..Self::default()
        }
    }

    pub fn segment(self, next: Self, t: f32) -> Vec2 {
        let [a, b, c, d] = self.controls(next);
        let u = 1.0 - t;
        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
    }

    pub fn controls(self, next: Self) -> [Vec2; 4] {
        [
            self.point,
            self.point + self.outgoing,
            next.point + next.incoming,
            next.point,
        ]
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Trajectory {
    pub vertices: Vec<Vertex>,
    distances: Vec<f32>,
}

impl Trajectory {
    const STEPS: usize = 64;

    pub fn new(vertices: Vec<Vertex>) -> Self {
        let mut distances = vec![0.0];
        let mut length = 0.0;
        for delta in Self::sample_deltas(&vertices) {
            length += delta.length();
            distances.push(length);
        }
        Self {
            vertices,
            distances,
        }
    }

    fn sample_deltas(vertices: &[Vertex]) -> impl Iterator<Item = Vec2> {
        vertices.windows(2).flat_map(|pair| {
            let mut previous = pair[0].point;
            (1..=Self::STEPS).map(move |step| {
                let point = pair[0].segment(pair[1], step as f32 / Self::STEPS as f32);
                let delta = point - previous;
                previous = point;
                delta
            })
        })
    }

    pub fn length(&self) -> f32 {
        *self.distances.last().unwrap()
    }

    fn parameter(&self, progress: f32) -> (usize, f32) {
        let distance = progress.clamp(0.0, 1.0) * self.length();
        let right = self
            .distances
            .partition_point(|d| *d < distance)
            .clamp(1, self.distances.len() - 1);
        let left = right - 1;
        let span = self.distances[right] - self.distances[left];
        let fraction = if span > 0.0 {
            (distance - self.distances[left]) / span
        } else {
            0.0
        };
        (
            left / Self::STEPS,
            ((left % Self::STEPS) as f32 + fraction) / Self::STEPS as f32,
        )
    }

    pub fn point(&self, progress: f32) -> Option<Vec2> {
        let first = self.vertices.first()?;
        if self.vertices.len() == 1 {
            return Some(first.point);
        }
        let (i, t) = self.parameter(progress);
        Some(self.vertices[i].segment(self.vertices[i + 1], t))
    }

    pub fn tangent(&self, progress: f32) -> Vec2 {
        if self.vertices.len() < 2 {
            return Vec2::ZERO;
        }
        let (i, t) = self.parameter(progress);
        let [a, b, c, d] = self.vertices[i].controls(self.vertices[i + 1]);
        let derivative =
            (b - a) * (1.0 - t).powi(2) + 2.0 * (c - b) * t * (1.0 - t) + (d - c) * t * t;
        if let Some(direction) = derivative.try_normalize() {
            return direction;
        }
        (self.point((progress + 0.001).min(1.0)).unwrap()
            - self.point((progress - 0.001).max(0.0)).unwrap())
        .normalize_or_zero()
    }
}

/// Samples the editor curve by world distance and optionally converts the result.
#[derive(Clone, Debug)]
pub(crate) struct TrajectoryView {
    pub curve: Arc<Trajectory>,
    local: Option<LocalCoordinates>,
}

#[derive(Clone, Debug)]
struct LocalCoordinates {
    origin: Vec2,
    scale: Vec2,
    length: f32,
}

impl TrajectoryView {
    pub fn world(curve: Arc<Trajectory>) -> Self {
        Self { curve, local: None }
    }

    pub fn is_world(&self) -> bool {
        self.local.is_none()
    }

    pub fn origin(&self) -> Vec2 {
        self.local.as_ref().map_or(Vec2::ZERO, |local| local.origin)
    }

    pub fn scale(&self) -> Vec2 {
        self.local.as_ref().map_or(Vec2::ONE, |local| local.scale)
    }

    pub fn to_local(
        &self,
        origin: Option<Vec2>,
        scale: Option<Vec2>,
    ) -> Result<Self, &'static str> {
        let origin = origin.unwrap_or_else(|| self.origin());
        let scale = scale.unwrap_or_else(|| self.scale());
        if !origin.is_finite() || !scale.is_finite() || scale.x == 0.0 || scale.y == 0.0 {
            return Err(
                "Trajectory origin and scale must be finite, and scale components must be nonzero.",
            );
        }

        let length = Trajectory::sample_deltas(&self.curve.vertices)
            .map(|delta| (delta / scale).length())
            .sum::<f32>();
        let finite = self.curve.vertices.iter().all(|vertex| {
            [Vec2::ZERO, vertex.incoming, vertex.outgoing]
                .into_iter()
                .all(|offset| ((vertex.point + offset - origin) / scale).is_finite())
        });
        if !finite || !length.is_finite() {
            return Err("Converted trajectory exceeds the supported coordinate range.");
        }

        Ok(Self {
            curve: self.curve.clone(),
            local: Some(LocalCoordinates {
                origin,
                scale,
                length,
            }),
        })
    }

    pub fn convert_point(&self, point: Vec2) -> Vec2 {
        self.local
            .as_ref()
            .map_or(point, |local| (point - local.origin) / local.scale)
    }

    pub fn point(&self, progress: f32) -> Option<Vec2> {
        self.curve
            .point(progress)
            .map(|point| self.convert_point(point))
    }

    pub fn tangent(&self, progress: f32) -> Vec2 {
        let tangent = self.curve.tangent(progress);
        self.local.as_ref().map_or(tangent, |local| {
            (tangent.as_dvec2() / local.scale.as_dvec2())
                .normalize_or_zero()
                .as_vec2()
        })
    }

    pub fn length(&self) -> f32 {
        self.local
            .as_ref()
            .map_or_else(|| self.curve.length(), |local| local.length)
    }
}

#[derive(Clone)]
pub(crate) struct ScheduledTrajectory {
    pub id: String,
    pub time: f32,
    pub fixed: bool,
    pub curve: Arc<Trajectory>,
}
