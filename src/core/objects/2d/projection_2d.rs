use crate::core::{
    components::{Draw2D, Filter, Style, Transform2D, draw_styled_path},
    objects::{
        CanvasFilter, CanvasSettings, PanelShape, ProjectionCanvas, ProjectionSource, rect_path,
    },
    types::Color,
};
use kinematic_macros::Object;

/// 2D rectangle sampling the premultiplied output of a canvas.
#[derive(Object)]
#[object(spatial = "2d", builder = "projection_2d")]
pub struct Projection2D {
    #[trackable]
    pub shape: PanelShape,
    #[trackable]
    pub style: Style,
    #[trackable]
    pub transform: Transform2D,
    #[trackable]
    pub draw: Draw2D,
    #[trackable]
    pub filter: Filter,

    pub source: ProjectionSource,
}

impl Default for Projection2D {
    fn default() -> Self {
        Self {
            shape: PanelShape::default(),
            style: Style {
                fill: Color::TRANSPARENT.into(),
                ..Default::default()
            },
            transform: Transform2D::default(),
            draw: Draw2D {
                box_size: |world, entity| world.get::<&PanelShape>(entity).unwrap().size.abs(),
                visual_bounds: |world, entity| {
                    let shape = world.get::<&PanelShape>(entity).unwrap();
                    let style = world.get::<&Style>(entity).unwrap();
                    let transform = world.get::<&Transform2D>(entity).unwrap();

                    crate::core::components::styled_bounds(
                        *rect_path(&shape).bounds(),
                        &style,
                        transform.scale,
                    )
                },
                ..Default::default()
            },
            filter: Default::default(),
            source: ProjectionSource::default(),
        }
    }
}

impl Projection2DBuilder {
    /// Sets the canvas rendered by this projection and adopts its pixel dimensions.
    pub fn source(mut self, canvas: &impl ProjectionCanvas) -> Self {
        self.object.source = ProjectionSource(Some(canvas.texture()));
        self.object.shape.size = canvas.resolution();

        self
    }
}

pub(crate) fn draw_projection_2d(
    world: &hecs::World,
    entity: hecs::Entity,
    image: &skia_safe::Image,
    canvas: &skia_safe::Canvas,
    opacity: f32,
) {
    let shape = world.get::<&PanelShape>(entity).unwrap();
    let size = shape.size;

    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 {
        return;
    }

    let path = rect_path(&shape);
    let destination = skia_safe::Rect::from_xywh(-size.x * 0.5, -size.y * 0.5, size.x, size.y);
    let mut paint = skia_safe::Paint::default();

    paint.set_alpha_f(opacity);

    let save_count = canvas.save();

    canvas.clip_path(&path, None, true);

    let filter = world
        .get::<&ProjectionSource>(entity)
        .unwrap()
        .0
        .and_then(|source| {
            world
                .get::<&CanvasSettings>(source.entity)
                .ok()
                .map(|settings| settings.filter)
        })
        .unwrap_or_default();
    let sampling = match filter {
        CanvasFilter::Nearest => skia_safe::FilterMode::Nearest,
        CanvasFilter::Linear => skia_safe::FilterMode::Linear,
    };

    canvas.draw_image_rect_with_sampling_options(image, None, destination, sampling, &paint);
    canvas.restore_to_count(save_count);

    let style = world.get::<&Style>(entity).unwrap();
    let transform = world.get::<&Transform2D>(entity).unwrap();

    draw_styled_path(&path, &style, transform.scale, opacity, canvas);
}

#[cfg(test)]
mod tests {
    use super::draw_projection_2d;
    use crate::test_support::*;

    #[test]
    fn projection_clips_rounding_and_draws_style_over_the_image() {
        let mut scene = Scene::new();
        let projection = projection_2d()
            .size(vec2(40.0, 40.0))
            .round(12)
            .fill(Color::new(1.0, 0.0, 0.0, 0.5))
            .stroke(Color::WHITE)
            .stroke_width(4.0)
            .build(&mut scene);
        let mut source = skia_safe::surfaces::raster_n32_premul((40, 40)).unwrap();

        source.canvas().clear(skia_safe::colors::BLUE);

        let image = source.image_snapshot();
        let mut target = skia_safe::surfaces::raster_n32_premul((64, 64)).unwrap();

        target.canvas().translate((32.0, 32.0));

        draw_projection_2d(
            &scene.world(),
            projection.entity(),
            &image,
            target.canvas(),
            1.0,
        );

        let pixels = target.peek_pixels().unwrap();

        assert_eq!(pixels.get_color((12, 12)).a(), 0);

        let center = pixels.get_color((32, 32));

        assert!(center.r().abs_diff(128) <= 1);
        assert_eq!(center.g(), 0);
        assert!(center.b().abs_diff(127) <= 1);

        let stroke = pixels.get_color((32, 12));

        assert!(
            stroke.r() >= 250 && stroke.g() >= 250 && stroke.b() >= 250,
            "Stroke pixel was {stroke:?}."
        );
    }
}
