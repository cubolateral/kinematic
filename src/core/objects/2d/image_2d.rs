use std::path::Path;

use kinematic_macros::Object;

use crate::core::{
    components::{Draw2D, Filter, Style, Transform2D, draw_styled_path, styled_bounds},
    objects::{ImageSource, PanelShape, rect_path},
    types::{Color, Vector2},
};

/// Image drawn inside a styled rectangular shape.
#[derive(Object)]
#[object(spatial = "2d", builder = "image_2d")]
pub struct Image2D {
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

    source: ImageSource,
}

impl Default for Image2D {
    fn default() -> Self {
        Self {
            shape: PanelShape::default(),
            style: Style {
                fill: Color::TRANSPARENT.into(),
                ..Default::default()
            },
            transform: Transform2D::default(),
            draw: Draw2D {
                on_draw: draw_image_object,
                box_size: |world, entity| world.get::<&PanelShape>(entity).unwrap().size.abs(),
                visual_bounds: |world, entity| {
                    let shape = world.get::<&PanelShape>(entity).unwrap();
                    let style = world.get::<&Style>(entity).unwrap();
                    let transform = world.get::<&Transform2D>(entity).unwrap();

                    styled_bounds(*rect_path(&shape).bounds(), &style, transform.scale)
                },
                ..Default::default()
            },
            filter: Default::default(),
            source: ImageSource::default(),
        }
    }
}

impl Image2DBuilder {
    /// Loads an image and adopts its pixel dimensions as the rectangle size.
    pub fn source(mut self, path: impl AsRef<Path>) -> Self {
        self.object.source = ImageSource::load(path);

        let (width, height) = self.object.source.dimensions();

        self.object.shape.size = Vector2::new(width as f32, height as f32);

        self
    }
}

impl Image2DHandler {
    /// Returns the source pixel at a position in the object's local rectangle.
    ///
    /// Positions outside the rectangle return transparent black.
    pub fn get_pixel_color(&self, point: Vector2) -> Color {
        let world = self.world.borrow();
        let source = world.get::<&ImageSource>(self.entity).unwrap();
        let shape = world.get::<&PanelShape>(self.entity).unwrap();

        source.pixel_color(point, shape.size)
    }
}

fn draw_image_object(
    world: &hecs::World,
    entity: hecs::Entity,
    canvas: &skia_safe::Canvas,
    opacity: f32,
) {
    let source = world.get::<&ImageSource>(entity).unwrap();
    let Some(image) = source.image() else {
        return;
    };
    let shape = world.get::<&PanelShape>(entity).unwrap();
    let style = world.get::<&Style>(entity).unwrap();
    let transform = world.get::<&Transform2D>(entity).unwrap();

    draw_image_2d(image, &shape, &style, transform.scale, opacity, canvas);
}

/// Draws an image inside a styled rectangle in local 2D coordinates.
pub fn draw_image_2d(
    image: &skia_safe::Image,
    shape: &PanelShape,
    style: &Style,
    scale: Vector2,
    opacity: f32,
    canvas: &skia_safe::Canvas,
) {
    let size = shape.size;

    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 {
        return;
    }

    let path = rect_path(shape);
    let bounds = skia_safe::Rect::from_xywh(-size.x * 0.5, -size.y * 0.5, size.x, size.y);
    let mut paint = skia_safe::Paint::default();

    paint.set_alpha_f(opacity);

    let saved = canvas.save();

    canvas.clip_path(&path, None, true);
    canvas.draw_image_rect(image, None, bounds, &paint);
    canvas.restore_to_count(saved);

    draw_styled_path(&path, style, scale, opacity, canvas);
}

#[cfg(test)]
mod tests {
    use crate::{
        core::objects::image::write_test_image,
        test_support::{Color, Object2DHandler, Scene, image_2d, vec2},
    };

    #[test]
    fn source_sets_size_and_handler_samples_local_pixels() {
        let path = write_test_image();
        let mut scene = Scene::new();
        let image = image_2d().source(&path).build(&mut scene);

        std::fs::remove_file(path).unwrap();

        assert_eq!(image.box_size(), vec2(2.0, 1.0));
        assert_eq!(image.get_pixel_color(vec2(-0.5, 0.0)), Color::RED);
        assert_eq!(image.get_pixel_color(vec2(0.5, 0.0)), Color::BLUE);
        assert_eq!(image.get_pixel_color(vec2(2.0, 0.0)), Color::TRANSPARENT);
    }
}
