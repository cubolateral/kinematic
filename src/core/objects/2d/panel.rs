use kinematic_macros::{Object, Trackable};

use crate::core::{
    components::{Draw2D, Filter, Style, Transform2D, draw_styled_path, styled_bounds},
    types::{Quad, Vector2, vec2},
};

#[derive(Clone, Trackable, PartialEq)]
#[trackable(name = "Panel Shape")]
/// Geometry of a rectangular object.
pub struct PanelShape {
    /// Geometry dimensions in local coordinates.
    #[track]
    pub size: Vector2,
    /// Corner radii in local coordinates, ordered top-left, top-right, bottom-right, bottom-left.
    #[track]
    pub round: Quad,
}

impl Default for PanelShape {
    fn default() -> Self {
        Self {
            size: vec2(256.0, 256.0),
            round: Quad::default(),
        }
    }
}

pub(crate) fn rect_path(shape: &PanelShape) -> skia_safe::Path {
    let rect = skia_safe::Rect::from_xywh(
        -shape.size.x * 0.5,
        -shape.size.y * 0.5,
        shape.size.x,
        shape.size.y,
    );
    let radii = shape.round.to_array().map(|radius| {
        let radius = if radius.is_finite() {
            radius.max(0.0)
        } else {
            0.0
        };

        skia_safe::Vector::new(radius, radius)
    });

    skia_safe::Path::rrect(skia_safe::RRect::new_rect_radii(rect, &radii), None)
}

#[derive(Object)]
#[object(spatial = "2d", builder = "panel")]
/// Built-in rectangular scene object.
pub struct Panel {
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
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            shape: Default::default(),
            style: Default::default(),
            transform: Default::default(),
            draw: Draw2D {
                on_draw: draw_panel,
                box_size: |world, entity| world.get::<&PanelShape>(entity).unwrap().size,
                visual_bounds: |world, entity| {
                    let shape = world.get::<&PanelShape>(entity).unwrap();
                    let style = world.get::<&Style>(entity).unwrap();
                    let transform = world.get::<&Transform2D>(entity).unwrap();

                    styled_bounds(*rect_path(&shape).bounds(), &style, transform.scale)
                },
                ..Default::default()
            },
            filter: Default::default(),
        }
    }
}

fn draw_panel(world: &hecs::World, entity: hecs::Entity, canvas: &skia_safe::Canvas, opacity: f32) {
    let shape = world.get::<&PanelShape>(entity).unwrap();
    let style = world.get::<&Style>(entity).unwrap();
    let transform = world.get::<&Transform2D>(entity).unwrap();
    let path = rect_path(&shape);

    draw_styled_path(&path, &style, transform.scale, opacity, canvas);
}

#[derive(PartialEq)]
pub(crate) struct PanelShaderSource {
    shape: PanelShape,
    style: Style,
    filter: Filter,
    transform: crate::core::objects::GlobalTransform,
    opacity: f32,
}

impl PanelShaderSource {
    pub(crate) fn describe(
        world: &hecs::World,
        entity: hecs::Entity,
        draw: &Draw2D,
    ) -> Option<Self> {
        use crate::core::{
            components::Simulation,
            objects::{ProjectionSource, child_iter, local_transform},
        };

        if !std::ptr::fn_addr_eq(draw.on_draw, draw_panel as fn(_, _, _, _))
            || child_iter(world, entity).next().is_some()
            || world.get::<&ProjectionSource>(entity).is_ok()
            || world.get::<&Simulation>(entity).is_ok()
        {
            return None;
        }

        Some(Self {
            shape: (*world.get::<&PanelShape>(entity).ok()?).clone(),
            style: (*world.get::<&Style>(entity).ok()?).clone(),
            filter: (*world.get::<&Filter>(entity).ok()?).clone(),
            transform: local_transform(world, entity),
            opacity: draw.opacity,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::*;

    #[test]
    fn builder_accepts_corner_shorthand() {
        let mut scene = Scene::new();
        let values = [
            panel().round(10).build(&mut scene),
            panel().round([10, 30]).build(&mut scene),
            panel().round([10, 20, 30]).build(&mut scene),
            panel().round([10, 20, 30, 40]).build(&mut scene),
        ];
        let expected = [
            Quad::new(10.0, 10.0, 10.0, 10.0),
            Quad::new(10.0, 30.0, 10.0, 30.0),
            Quad::new(10.0, 20.0, 30.0, 20.0),
            Quad::new(10.0, 20.0, 30.0, 40.0),
        ];

        {
            let world = scene.world();

            for (rect, expected) in values.iter().zip(expected) {
                assert_eq!(
                    world.get::<&PanelShape>(rect.entity()).unwrap().round,
                    expected
                );
            }
        }

        values[0]
            .round(20.0)
            .round_from([10.0, 30.0], [10.0, 20.0, 30.0, 40.0])
            .round_a(5.0)
            .immediate();
    }

    #[test]
    fn rounded_rect_clears_its_corner() {
        let mut scene = Scene::new_with_resolution((64, 64));
        let rect = panel()
            .size(vec2(40.0, 40.0))
            .round(12)
            .position(vec2(32.0, 32.0))
            .fill(Color::RED)
            .build(&mut scene);

        scene.world_2d().add(&rect);
        scene.update(0.0);

        let mut surface = skia_safe::surfaces::raster_n32_premul((64, 64)).unwrap();

        scene.draw(surface.canvas());

        let pixels = surface.peek_pixels().unwrap();

        assert_eq!(pixels.get_color((12, 12)).a(), 0);
        assert_eq!(pixels.get_color((32, 32)).r(), 255);
    }
}
