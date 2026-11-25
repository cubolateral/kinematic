use std::{fmt, sync::Arc};

use skia_safe::{
    Color4f, Matrix, Point, Shader, TileMode,
    gradient::{Colors, Gradient as SkiaGradient, Interpolation, shaders},
};

use crate::core::types::{Color, Vector2};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paint {
    pub color: Color,
    pub gradient: Option<Arc<Gradient>>,
}

impl From<Color> for Paint {
    fn from(color: Color) -> Self {
        Self {
            color,
            gradient: None,
        }
    }
}

impl Paint {
    pub(crate) fn to_skia(&self, opacity: f32, matrix: Option<&Matrix>) -> skia_safe::Paint {
        let mut paint = skia_safe::Paint::default();

        paint.set_anti_alias(true);

        if let Some(gradient) = &self.gradient {
            let shader = matrix.map_or_else(
                || gradient.shader.clone(),
                |matrix| gradient.shader.with_local_matrix(matrix),
            );

            paint.set_shader(shader);
            paint.set_alpha_f(opacity);
        } else {
            let [r, g, b, a] = self.color.rgba();

            paint.set_color4f(Color4f::new(r, g, b, a * opacity), None);
        }

        paint
    }
}

#[derive(Debug)]
pub struct Gradient {
    geometry: GradientGeometry,
    shader: Shader,
}

impl PartialEq for Gradient {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum GradientGeometry {
    Linear { from: Vector2, to: Vector2 },
    Radial { center: Vector2, radius: f32 },
    Sweep { center: Vector2, start_angle: f32 },
}

impl Gradient {
    pub(crate) fn new(
        geometry: GradientGeometry,
        colors: &[Color],
        positions: Option<&[f32]>,
        tile: TileMode,
    ) -> Option<Self> {
        let colors = colors
            .iter()
            .map(|c| {
                let [r, g, b, a] = c.rgba();

                Color4f::new(r, g, b, a)
            })
            .collect::<Vec<_>>();
        let gradient = SkiaGradient::new(
            Colors::new(&colors, positions, tile, None),
            Interpolation::default(),
        );
        let point = |v: Vector2| Point::new(v.x, v.y);

        let shader = match geometry {
            GradientGeometry::Linear { from, to } => {
                shaders::linear_gradient((point(from), point(to)), &gradient, None)
            }
            GradientGeometry::Radial { center, radius } => {
                shaders::radial_gradient((point(center), radius), &gradient, None)
            }
            GradientGeometry::Sweep {
                center,
                start_angle,
            } => {
                let center = point(center);
                let matrix = Matrix::rotate_deg_pivot(start_angle.to_degrees(), center);

                shaders::sweep_gradient(center, (0.0, 360.0), &gradient, Some(&matrix))
            }
        }?;

        Some(Self { geometry, shader })
    }
}

impl fmt::Display for Gradient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.geometry {
            GradientGeometry::Linear { .. } => "Linear gradient",
            GradientGeometry::Radial { .. } => "Radial gradient",
            GradientGeometry::Sweep { .. } => "Sweep gradient",
        })
    }
}
