use glam::{Vec2, vec2};
use serde::{Deserialize, Serialize};

const PHI: f32 = 1.618_034;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub(crate) struct Composition {
    pub(crate) visible: bool,
    pub(crate) kind: Kind,
    pub(crate) rotation: Rotation,
    pub(crate) mirrored: bool,
    pub(crate) subdivisions: bool,
    pub(crate) reverse_diagonal: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) enum Kind {
    #[default]
    Thirds,
    GoldenGrid,
    Spiral,
    Triangles,
    Center,
    Diagonals,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) enum Rotation {
    #[default]
    Zero,
    Right,
    Half,
    Left,
}

impl Rotation {
    pub(crate) const ALL: [Self; 4] = [Self::Zero, Self::Right, Self::Half, Self::Left];

    pub(crate) fn degrees(self) -> u16 {
        match self {
            Self::Zero => 0,
            Self::Right => 90,
            Self::Half => 180,
            Self::Left => 270,
        }
    }

    fn apply(self, point: Vec2) -> Vec2 {
        match self {
            Self::Zero => point,
            Self::Right => vec2(-point.y, point.x),
            Self::Half => -point,
            Self::Left => vec2(point.y, -point.x),
        }
    }
}

#[derive(Default)]
pub(crate) struct Geometry {
    pub(crate) lines: Vec<[[f32; 2]; 2]>,
}

impl Geometry {
    fn line(&mut self, a: Vec2, b: Vec2) {
        self.lines.push([a.to_array(), b.to_array()]);
    }
}

impl Composition {
    pub(crate) fn geometry(self, (width, height): (u32, u32)) -> Geometry {
        if !self.visible {
            return Geometry::default();
        }

        let size = vec2(width.max(1) as f32, height.max(1) as f32);
        let mut geometry = match self.kind {
            Kind::Thirds => grid(size, 1.0 / 3.0),
            Kind::GoldenGrid => grid(size, 1.0 - 1.0 / PHI),
            Kind::Spiral => spiral(size, self.rotation, self.mirrored, self.subdivisions),
            Kind::Triangles => triangles(size, self.reverse_diagonal),
            Kind::Center => center(size, false),
            Kind::Diagonals => center(size, true),
        };

        for point in geometry.lines.iter_mut().flatten() {
            point[0] /= size.x;
            point[1] /= size.y;
        }
        geometry
    }
}

fn grid(size: Vec2, inset: f32) -> Geometry {
    let mut result = Geometry::default();
    let near = size * inset;
    let far = size - near;

    for point in [near, far] {
        result.line(vec2(point.x, 0.0), vec2(point.x, size.y));
        result.line(vec2(0.0, point.y), vec2(size.x, point.y));
    }
    result
}

fn center(size: Vec2, diagonals: bool) -> Geometry {
    let mut result = Geometry::default();
    let middle = size * 0.5;

    if diagonals {
        result.line(Vec2::ZERO, size);
        result.line(vec2(size.x, 0.0), vec2(0.0, size.y));
    } else {
        result.line(vec2(middle.x, 0.0), vec2(middle.x, size.y));
        result.line(vec2(0.0, middle.y), vec2(size.x, middle.y));
    }
    result
}

fn triangles(size: Vec2, reverse: bool) -> Geometry {
    let mut result = Geometry::default();
    let (top_x, bottom_x) = if reverse {
        (size.x, 0.0)
    } else {
        (0.0, size.x)
    };
    let start = vec2(top_x, 0.0);
    let end = vec2(bottom_x, size.y);
    let diagonal = end - start;
    let foot = |point: Vec2| {
        start + diagonal * ((point - start).dot(diagonal) / diagonal.length_squared())
    };
    let top = vec2(bottom_x, 0.0);
    let bottom = vec2(top_x, size.y);
    let (a, b) = (foot(top), foot(bottom));

    result.line(start, end);
    result.line(top, a);
    result.line(bottom, b);
    result
}

fn spiral(size: Vec2, rotation: Rotation, mirrored: bool, subdivisions: bool) -> Geometry {
    use std::f32::consts::{FRAC_PI_2, PI};

    let dimensions = vec2(PHI, 1.0);
    let fitted = rotation.apply(dimensions).abs();
    let scale = (size / fitted).min_element();
    let project = |point: Vec2| {
        let mut centered = point - dimensions * 0.5;
        if mirrored {
            centered.x = -centered.x;
        }
        size * 0.5 + rotation.apply(centered) * scale
    };

    // Each smaller golden rectangle is rotated and scaled inside the previous one.
    let step = |p: Vec2| vec2(PHI - p.y / PHI, p.x / PHI);
    let focus_x = PHI / (1.0 + 1.0 / (PHI * PHI));
    let focus = project(vec2(focus_x, focus_x / PHI));
    let mut result = Geometry::default();
    let mut previous = project(Vec2::Y);

    for depth in 0..12 {
        let place = |p| project((0..depth).fold(p, |point, _| step(point)));
        if subdivisions && depth < 6 {
            let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y].map(place);
            for i in 0..4 {
                result.line(corners[i], corners[(i + 1) % 4]);
            }
        }

        for segment in 1..=16 {
            let angle = PI + FRAC_PI_2 * (segment as f32 / 16.0);
            let point = place(Vec2::ONE + vec2(angle.cos(), angle.sin()));
            result.line(previous, point);
            previous = point;
        }
    }
    result.line(previous, focus);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spiral_fits_landscape_and_portrait_frames_and_reaches_its_focus() {
        for size in [(1920, 1080), (1080, 1920)] {
            for rotation in Rotation::ALL {
                for mirrored in [false, true] {
                    let guide = Composition {
                        visible: true,
                        kind: Kind::Spiral,
                        rotation,
                        mirrored,
                        subdivisions: true,
                        ..Composition::default()
                    }
                    .geometry(size);

                    for &[x, y] in guide.lines.iter().flatten() {
                        assert!((-0.000_001..=1.000_001).contains(&x));
                        assert!((-0.000_001..=1.000_001).contains(&y));
                    }
                    assert!((0.0..=1.0).contains(&guide.lines.last().unwrap()[1][0]));
                    assert!((0.0..=1.0).contains(&guide.lines.last().unwrap()[1][1]));
                }
            }
        }
    }
}
