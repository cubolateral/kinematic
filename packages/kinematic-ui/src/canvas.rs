//! Image placement, preview navigation, and editor overlays.

pub mod orientation;

#[derive(Clone, Copy)]
pub struct Image {
    pub size: [f32; 2],
    pub texture: dear_imgui_rs::TextureId,
    pub nearest: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Guide<'a> {
    pub lines: &'a [[[f32; 2]; 2]],
}

#[derive(Default)]
pub struct Overlays<'a> {
    pub margin: Option<[f32; 4]>,
    pub guide: Guide<'a>,
}

#[derive(Clone, Copy)]
pub struct View {
    pub pan: [f32; 2],
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            pan: [0.0; 2],
            zoom: 1.0,
        }
    }
}

pub const NAVIGATION_LERP_WEIGHT: f32 = 0.5;

pub fn navigation_lerp_factor(delta: f32) -> f32 {
    1.0 - (1.0 - NAVIGATION_LERP_WEIGHT).powf(delta.max(0.0) * 60.0)
}

pub fn navigation_lerp(current: f32, target: f32, weight: f32) -> f32 {
    let value = current + (target - current) * weight;

    if (value - target).abs() <= 1e-6 {
        target
    } else {
        value
    }
}

impl View {
    pub fn smooth_towards(&mut self, target: Self, delta: f32) {
        let weight = navigation_lerp_factor(delta);

        for axis in 0..2 {
            self.pan[axis] = navigation_lerp(self.pan[axis], target.pan[axis], weight);
        }

        self.zoom = navigation_lerp(self.zoom, target.zoom, weight);
    }

    pub fn zoom_at(&mut self, wheel: f32, anchor: [f32; 2]) {
        if wheel == 0.0 {
            return;
        }

        let zoom = (self.zoom * (wheel * 0.15).exp()).clamp(0.01, 100.0);
        let ratio = zoom / self.zoom;

        for axis in 0..2 {
            self.pan[axis] = anchor[axis] + (self.pan[axis] - anchor[axis]) * ratio;
        }

        self.zoom = zoom;
    }
}

pub fn draw(ui: &dear_imgui_rs::Ui, preview: Image, available: [f32; 2], overlays: Overlays<'_>) {
    let (_, size, min, max) = placement(ui.cursor_screen_pos(), available, preview.size);

    ui.set_cursor_screen_pos(min);

    set_sampler(&ui.get_window_draw_list(), preview.nearest);

    ui.image_config(preview.texture, size)
        .uv0([0.0, 1.0])
        .uv1([1.0, 0.0])
        .build();
    ui.get_window_draw_list().set_sampler_linear();
    draw_outline(ui, &ui.get_window_draw_list(), min, max);

    if let Some(margin) = overlays.margin {
        draw_margin(
            ui,
            &ui.get_window_draw_list(),
            min,
            max,
            preview.size,
            margin,
        );
    }
    guide(ui, [min, max], overlays.guide);
}

pub fn draw_navigable(
    ui: &dear_imgui_rs::Ui,
    preview: Image,
    available: [f32; 2],
    overlays: Overlays<'_>,
    view: &mut View,
    displayed: &mut View,
    delta: [f32; 2],
) -> (bool, bool) {
    let origin = ui.cursor_screen_pos();
    let size = [available[0].max(1.0), available[1].max(1.0)];
    let max = [origin[0] + size[0], origin[1] + size[1]];
    let center = [origin[0] + size[0] * 0.5, origin[1] + size[1] * 0.5];
    let (scale, fitted, _, _) = placement(origin, size, preview.size);

    ui.invisible_button_options(
        "Preview canvas.",
        size,
        dear_imgui_rs::InvisibleButtonOptions::new()
            .flags(dear_imgui_rs::ButtonFlags::ALLOW_OVERLAP)
            .mouse_buttons(dear_imgui_rs::InvisibleButtonMouseButtons::MIDDLE),
    );

    let over_tools = ui.is_mouse_hovering_rect(
        [origin[0] + 8.0, origin[1] + 8.0],
        [
            origin[0]
                + 8.0
                + quality_width(ui)
                + ui.frame_height() * 3.0
                + ui.clone_style().item_spacing()[0] * 3.0,
            origin[1] + 8.0 + ui.frame_height(),
        ],
    );
    let hovered = ui.is_item_hovered() && !over_tools;

    let dragging = !over_tools
        && ui.is_item_active()
        && ui.is_mouse_dragging(dear_imgui_rs::MouseButton::Middle);

    if dragging {
        for axis in 0..2 {
            view.pan[axis] += delta[axis] / scale;
        }

        ui.set_mouse_cursor(Some(dear_imgui_rs::MouseCursor::ResizeAll));
    }

    if hovered {
        let mouse = ui.io().mouse_pos();

        view.zoom_at(
            ui.io().mouse_wheel(),
            [
                (mouse[0] - center[0]) / scale,
                (mouse[1] - center[1]) / scale,
            ],
        );
    }

    displayed.smooth_towards(*view, ui.io().delta_time());

    let view = displayed;
    let min = [
        center[0] + view.pan[0] * scale - fitted[0] * view.zoom * 0.5,
        center[1] + view.pan[1] * scale - fitted[1] * view.zoom * 0.5,
    ];
    let image_max = [
        min[0] + fitted[0] * view.zoom,
        min[1] + fitted[1] * view.zoom,
    ];
    let draw = ui.get_window_draw_list();
    let _clip = draw.push_clip_rect(origin, max, true);

    set_sampler(&draw, preview.nearest);

    draw.add_image(
        preview.texture,
        min,
        image_max,
        [0.0, 1.0],
        [1.0, 0.0],
        [1.0; 4],
    );
    draw.set_sampler_linear();
    draw_outline(ui, &draw, min, image_max);

    if let Some(margin) = overlays.margin {
        draw_margin(ui, &draw, min, image_max, preview.size, margin);
    }
    draw_fitted_guide(&draw, [min, image_max], overlays.guide);

    (
        hovered && ui.is_mouse_clicked(dear_imgui_rs::MouseButton::Left),
        dragging,
    )
}

fn placement(
    origin: [f32; 2],
    available: [f32; 2],
    source: [f32; 2],
) -> (f32, [f32; 2], [f32; 2], [f32; 2]) {
    let available = [available[0].max(1.0), available[1].max(1.0)];
    let scale = (available[0] / source[0]).min(available[1] / source[1]);
    let size = [source[0] * scale, source[1] * scale];
    let min = [
        origin[0] + (available[0] - size[0]) * 0.5,
        origin[1] + (available[1] - size[1]) * 0.5,
    ];

    (scale, size, min, [min[0] + size[0], min[1] + size[1]])
}

pub fn camera_mask(ui: &dear_imgui_rs::Ui, min: [f32; 2], size: [f32; 2], camera_aspect: f32) {
    let size = [size[0].max(1.0), size[1].max(1.0)];
    let max = [min[0] + size[0], min[1] + size[1]];
    let draw = ui.get_window_draw_list();
    let _clip = draw.push_clip_rect(min, max, true);
    let [rect_min, rect_max] = camera_frame(min, size, camera_aspect);

    for [shade_min, shade_max] in [
        [min, [max[0], rect_min[1]]],
        [[min[0], rect_max[1]], max],
        [[min[0], rect_min[1]], [rect_min[0], rect_max[1]]],
        [[rect_max[0], rect_min[1]], [max[0], rect_max[1]]],
    ] {
        draw.add_rect(shade_min, shade_max, [0.0, 0.0, 0.0, 0.25])
            .filled(true)
            .build();
    }

    draw.add_rect(
        rect_min,
        rect_max,
        ui.style_color(dear_imgui_rs::StyleColor::TextDisabled),
    )
    .thickness(1.0)
    .build();
}

pub fn camera_frame(min: [f32; 2], size: [f32; 2], camera_aspect: f32) -> [[f32; 2]; 2] {
    let editor_aspect = size[0].max(1.0) / size[1].max(1.0);
    let (width, height) = if editor_aspect >= camera_aspect {
        (size[0] * camera_aspect / editor_aspect, size[1])
    } else {
        (size[0], size[1] * editor_aspect / camera_aspect)
    };
    let left = min[0] + (size[0] - width) * 0.5;
    let top = min[1] + (size[1] - height) * 0.5;

    [[left, top], [left + width, top + height]]
}

pub fn project_outline(ui: &dear_imgui_rs::Ui, min: [f32; 2], size: [f32; 2], aspect: f32) {
    let [rect_min, rect_max] = camera_frame(min, size, aspect);

    draw_outline(ui, &ui.get_window_draw_list(), rect_min, rect_max);
}

fn draw_outline(
    ui: &dear_imgui_rs::Ui,
    draw: &dear_imgui_rs::DrawListMut<'_>,
    min: [f32; 2],
    max: [f32; 2],
) {
    let min = min.map(f32::round);
    let max = max.map(f32::round);
    if max[0] > min[0] && max[1] > min[1] {
        draw.add_rect(
            min,
            max,
            ui.get_color_u32(dear_imgui_rs::StyleColor::TextDisabled),
        )
        .thickness(1.0)
        .build();
    }
}

fn margin_color(ui: &dear_imgui_rs::Ui) -> [f32; 4] {
    let mut color = ui.style_color(dear_imgui_rs::StyleColor::CheckMark);

    color[3] = 0.7;

    color
}

fn draw_margin(
    ui: &dear_imgui_rs::Ui,
    draw: &dear_imgui_rs::DrawListMut<'_>,
    min: [f32; 2],
    max: [f32; 2],
    source: [f32; 2],
    margin: [f32; 4],
) {
    let scale = [
        (max[0] - min[0]) / source[0].max(1.0),
        (max[1] - min[1]) / source[1].max(1.0),
    ];
    let a = [min[0] + margin[0] * scale[0], min[1] + margin[2] * scale[1]];
    let b = [max[0] - margin[1] * scale[0], max[1] - margin[3] * scale[1]];

    draw.add_rect(a, b, [0.0, 0.0, 0.0, 0.7])
        .thickness(3.0)
        .build();
    draw.add_rect(a, b, margin_color(ui)).thickness(1.0).build();
}

fn set_sampler(draw_list: &dear_imgui_rs::DrawListMut<'_>, nearest: bool) {
    match nearest {
        true => draw_list.set_sampler_nearest(),
        false => draw_list.set_sampler_linear(),
    }
}

#[cfg(test)]
mod tests {
    use super::{View, placement};

    #[test]
    fn navigation_smoothing_preserves_the_zoom_anchor_at_different_frame_rates() {
        let anchor = [180.0, -70.0];
        let mut target = View::default();
        let mut at_30 = target;
        let mut at_120 = target;

        target.zoom_at(3.0, anchor);
        at_30.smooth_towards(target, 1.0 / 30.0);

        for _ in 0..4 {
            at_120.smooth_towards(target, 1.0 / 120.0);
        }

        for axis in 0..2 {
            assert!((at_30.pan[axis] - at_120.pan[axis]).abs() < 1e-4);
            assert!((at_30.pan[axis] + anchor[axis] * at_30.zoom - anchor[axis]).abs() < 1e-4);
        }

        assert!((at_30.zoom - at_120.zoom).abs() < 1e-6);
        assert!(at_30.zoom > 1.0 && at_30.zoom < target.zoom);
    }

    #[test]
    fn fitted_video_preserves_aspect_and_stays_above_the_footer() {
        let origin = [10.0, 20.0];
        let viewport = [800.0, 450.0];

        for source in [[1920.0, 1080.0], [1080.0, 1920.0], [1000.0, 1000.0]] {
            let (_, size, min, max) = placement(origin, viewport, source);

            assert!((size[0] / size[1] - source[0] / source[1]).abs() < 0.001);
            assert!(min[0] >= origin[0] && min[1] >= origin[1]);
            assert!(max[0] <= origin[0] + viewport[0]);
            assert!(max[1] <= origin[1] + viewport[1]);
        }
    }
}

pub type Quad = [[f32; 2]; 4];

pub struct Editor2D<'a> {
    pub image: Image,
    pub bounds: [[f32; 2]; 2],
    pub display_scale: f32,
    pub view: View,
    pub rotation: f32,
    pub background: [f32; 4],
    pub axes: [bool; 2],
    pub project: Quad,
    pub camera: Option<Quad>,
    pub selection: Option<Quad>,
    pub overlays: Overlays<'a>,
}

pub fn draw_editor_2d(ui: &dear_imgui_rs::Ui, props: &Editor2D<'_>) {
    let [min, max] = props.bounds;
    let center = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
    let preview = props.image;
    let display_scale = props.display_scale;
    let View { pan, zoom } = props.view;
    let background = props.background;
    let draw_list = ui.get_window_draw_list();
    let _clip = draw_list.push_clip_rect(min, max, true);

    draw_list
        .add_rect(min, max, background)
        .filled(true)
        .build();

    set_sampler(&draw_list, preview.nearest);

    draw_list.add_image(preview.texture, min, max, [0.0, 1.0], [1.0, 0.0], [1.0; 4]);
    draw_list.set_sampler_linear();

    let origin = [
        center[0] + pan[0] * display_scale,
        center[1] + pan[1] * display_scale,
    ];
    let length = (max[0] - min[0]).hypot(max[1] - min[1])
        + (origin[0] - center[0]).hypot(origin[1] - center[1]);
    let (sin, cos) = props.rotation.sin_cos();

    for (enabled, direction, color) in [
        (props.axes[0], [cos, sin], [1.0, 0.3, 0.3, 1.0]),
        (props.axes[1], [-sin, cos], [0.3, 1.0, 0.3, 1.0]),
    ] {
        if enabled {
            draw_list
                .add_line(
                    [
                        origin[0] - direction[0] * length,
                        origin[1] - direction[1] * length,
                    ],
                    [
                        origin[0] + direction[0] * length,
                        origin[1] + direction[1] * length,
                    ],
                    color,
                )
                .thickness(1.0)
                .build();
        }
    }

    draw_world_outline(
        &draw_list,
        Some(props.project),
        center,
        display_scale,
        pan,
        zoom,
        props.rotation,
        ui.style_color(dear_imgui_rs::StyleColor::TextDisabled),
        1.0,
    );

    if let Some(margin) = props.overlays.margin {
        let mut points = props.project;

        for point in &mut points {
            point[0] += if point[0] < 0.0 {
                margin[0]
            } else {
                -margin[1]
            };

            point[1] += if point[1] < 0.0 {
                margin[2]
            } else {
                -margin[3]
            };
        }

        let accent = margin_color(ui);

        draw_world_outline(
            &draw_list,
            Some(points),
            center,
            display_scale,
            pan,
            zoom,
            props.rotation,
            [0.0, 0.0, 0.0, 0.7],
            3.0,
        );
        draw_world_outline(
            &draw_list,
            Some(points),
            center,
            display_scale,
            pan,
            zoom,
            props.rotation,
            accent,
            1.0,
        );
    }

    let [a, _, b, _] = props.project;
    draw_guide(&draw_list, props.overlays.guide, |[x, y]| {
        let x = a[0] + x * (b[0] - a[0]);
        let y = a[1] + y * (b[1] - a[1]);
        project_world([x, y], origin, zoom * display_scale, (sin, cos))
    });

    if props.camera.is_some() {
        draw_world_outline(
            &draw_list,
            props.camera,
            center,
            display_scale,
            pan,
            zoom,
            props.rotation,
            ui.style_color(dear_imgui_rs::StyleColor::TextDisabled),
            1.0,
        );
    }

    let selection = props.selection;

    draw_world_outline(
        &draw_list,
        selection,
        center,
        display_scale,
        pan,
        zoom,
        props.rotation,
        [0.0, 0.0, 0.0, 1.0],
        3.0,
    );
    draw_world_outline(
        &draw_list,
        selection,
        center,
        display_scale,
        pan,
        zoom,
        props.rotation,
        [1.0, 1.0, 1.0, 1.0],
        1.0,
    );
}

pub fn draw_editor_3d(
    ui: &dear_imgui_rs::Ui,
    preview: Image,
    available: [f32; 2],
) -> (bool, bool, Option<[f32; 2]>) {
    let size = [available[0].max(1.0), available[1].max(1.0)];

    ui.invisible_button_options(
        "Editor 3D canvas.",
        size,
        dear_imgui_rs::InvisibleButtonOptions::new()
            .flags(dear_imgui_rs::ButtonFlags::ALLOW_OVERLAP)
            .mouse_buttons(
                dear_imgui_rs::InvisibleButtonMouseButtons::RIGHT
                    | dear_imgui_rs::InvisibleButtonMouseButtons::MIDDLE,
            ),
    );

    let hovered = ui.is_item_hovered();
    let active = ui.is_item_active();
    let min = ui.item_rect_min();
    let max = ui.item_rect_max();

    set_sampler(&ui.get_window_draw_list(), preview.nearest);

    ui.get_window_draw_list().add_image(
        preview.texture,
        min,
        max,
        [0.0, 1.0],
        [1.0, 0.0],
        [1.0; 4],
    );
    ui.get_window_draw_list().set_sampler_linear();

    let mouse = ui.io().mouse_pos();
    let over_tools = tools_contains(ui, min);
    let [gizmo_min, gizmo_max] = orientation::bounds(min, size);
    let over_gizmo = ui.is_mouse_hovering_rect(gizmo_min, gizmo_max);
    let hovered = hovered && !over_tools && !over_gizmo;
    let clicked = (hovered && ui.is_mouse_clicked(dear_imgui_rs::MouseButton::Left)).then(|| {
        [
            mouse[0] - (min[0] + max[0]) * 0.5,
            mouse[1] - (min[1] + max[1]) * 0.5,
        ]
    });

    (active && !over_tools && !over_gizmo, hovered, clicked)
}

#[allow(clippy::too_many_arguments)]
fn draw_world_outline(
    draw_list: &dear_imgui_rs::DrawListMut<'_>,
    points: Option<Quad>,
    center: [f32; 2],
    display_scale: f32,
    pan: [f32; 2],
    zoom: f32,
    rotation: f32,
    color: [f32; 4],
    thickness: f32,
) {
    let Some(points) = points else {
        return;
    };
    let origin = [
        center[0] + pan[0] * display_scale,
        center[1] + pan[1] * display_scale,
    ];
    let scale = zoom * display_scale;
    let angle = rotation.sin_cos();
    let project = |point| project_world(point, origin, scale, angle);

    for index in 0..4 {
        draw_list
            .add_line(
                project(points[index]),
                project(points[(index + 1) % 4]),
                color,
            )
            .thickness(thickness)
            .build();
    }
}

fn project_world(
    [x, y]: [f32; 2],
    origin: [f32; 2],
    scale: f32,
    (sin, cos): (f32, f32),
) -> [f32; 2] {
    [
        origin[0] + (x * cos - y * sin) * scale,
        origin[1] + (x * sin + y * cos) * scale,
    ]
}

fn axes(ui: &dear_imgui_rs::Ui, enabled: &[bool]) -> Option<usize> {
    crate::widgets::muted(ui, "Axes");

    let mut clicked = None;

    for (axis, (&enabled, (label, color))) in enabled
        .iter()
        .zip([
            ("X", [1.0, 0.3, 0.3, 1.0]),
            ("Y", [0.3, 1.0, 0.3, 1.0]),
            ("Z", [0.35, 0.55, 1.0, 1.0]),
        ])
        .enumerate()
    {
        if axis > 0 {
            ui.same_line();
        }

        ui.set_next_item_allow_overlap();

        let color = if enabled {
            color
        } else {
            ui.style_color(dear_imgui_rs::StyleColor::TextDisabled)
        };
        let _color = ui.push_style_color(dear_imgui_rs::StyleColor::Text, color);

        if crate::controls::button_sized(ui, label, [32.0, ui.frame_height()]) {
            clicked = Some(axis);
        }
    }

    clicked
}

pub fn guide(ui: &dear_imgui_rs::Ui, bounds: [[f32; 2]; 2], guide: Guide<'_>) {
    draw_fitted_guide(&ui.get_window_draw_list(), bounds, guide);
}

fn draw_fitted_guide(
    draw: &dear_imgui_rs::DrawListMut<'_>,
    [min, max]: [[f32; 2]; 2],
    guide: Guide<'_>,
) {
    let _clip = draw.push_clip_rect(min, max, true);
    draw_guide(draw, guide, |[x, y]| {
        [
            min[0] + x * (max[0] - min[0]),
            min[1] + y * (max[1] - min[1]),
        ]
    });
}

fn draw_guide(
    draw: &dear_imgui_rs::DrawListMut<'_>,
    guide: Guide<'_>,
    project: impl Fn([f32; 2]) -> [f32; 2],
) {
    let ink = [1.0, 1.0, 1.0, 0.85];
    let shadow = [0.0, 0.0, 0.0, 0.65];

    for (color, thickness) in [(shadow, 3.0), (ink, 1.0)] {
        for &[a, b] in guide.lines {
            draw.add_line(project(a), project(b), color)
                .thickness(thickness)
                .build();
        }
    }
}

pub fn margin(ui: &dear_imgui_rs::Ui, bounds: [[f32; 2]; 2], source: [f32; 2], margin: [f32; 4]) {
    draw_margin(
        ui,
        &ui.get_window_draw_list(),
        bounds[0],
        bounds[1],
        source,
        margin,
    );
}

pub fn wrap_target(mouse: [f32; 2], min: [f32; 2], max: [f32; 2]) -> Option<[f32; 2]> {
    const EDGE: f32 = 2.0;

    const INSET: f32 = 6.0;

    let mut target = mouse;

    if mouse[0] <= min[0] + EDGE {
        target[0] = max[0] - INSET;
    } else if mouse[0] >= max[0] - EDGE {
        target[0] = min[0] + INSET;
    }

    if mouse[1] <= min[1] + EDGE {
        target[1] = max[1] - INSET;
    } else if mouse[1] >= max[1] - EDGE {
        target[1] = min[1] + INSET;
    }

    (target != mouse).then_some(target)
}

#[derive(Default)]
pub struct Tools {
    pub camera: bool,
    pub reset: bool,
    pub margin: bool,
    pub axis: Option<usize>,
    pub option: Option<usize>,
}

pub fn tools_contains(ui: &dear_imgui_rs::Ui, min: [f32; 2]) -> bool {
    let spacing = ui.clone_style().item_spacing()[0];

    ui.is_mouse_hovering_rect(
        [min[0] + 8.0, min[1] + 8.0],
        [
            min[0] + 8.0 + quality_width(ui) + ui.frame_height() * 5.0 + spacing * 5.0,
            min[1] + 8.0 + ui.frame_height(),
        ],
    )
}

pub fn margin_button(ui: &dear_imgui_rs::Ui, visible: bool, shortcut: &str) -> bool {
    let clicked = crate::controls::icon_toggle(ui, "M", visible);

    crate::shortcut::tooltip(ui, "Toggle margin", shortcut);

    clicked
}

pub fn guide_button(ui: &dear_imgui_rs::Ui, visible: bool, shortcut: &str, menu: impl FnOnce()) {
    let popup = "Composition guides";
    if crate::controls::icon_toggle(ui, "P", visible || ui.is_popup_open(popup)) {
        ui.open_popup(popup);
    }
    crate::shortcut::tooltip(ui, "Composition guides", shortcut);

    if let Some(_popup) = ui.begin_popup(popup) {
        menu();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn tools(
    ui: &dear_imgui_rs::Ui,
    min: [f32; 2],
    camera_view: bool,
    margin: bool,
    enabled_axes: &[bool],
    shortcuts: [&str; 3],
    entries: &[(&str, &str)],
    quality: &mut usize,
    quality_options: &[&str],
    guide_button: impl FnOnce(),
) -> Tools {
    ui.set_cursor_screen_pos([min[0] + 8.0, min[1] + 8.0]);

    quality_button(ui, quality, quality_options);
    ui.same_line();

    let camera = crate::controls::icon_toggle(ui, crate::icons::VIDEO_CAMERA, camera_view);

    crate::shortcut::tooltip(
        ui,
        if camera_view {
            "Use the free editor camera"
        } else {
            "Use the canvas camera"
        },
        shortcuts[0],
    );

    ui.same_line();

    let reset = crate::controls::text_button(ui, crate::icons::RESET, [ui.frame_height(); 2]);

    crate::shortcut::tooltip(ui, "Reset camera transform", shortcuts[1]);

    ui.same_line();

    let margin = margin_button(ui, margin, shortcuts[2]);
    ui.same_line();
    guide_button();

    ui.same_line();

    if crate::controls::icon_toggle(ui, crate::icons::EYE, ui.is_popup_open("View options")) {
        ui.open_popup("View options");
    }

    if ui.is_item_hovered() {
        crate::widgets::tooltip(ui, "View options");
    }

    let mut axis = None;
    let mut option = None;

    if let Some(_popup) = ui.begin_popup("View options") {
        axis = axes(ui, enabled_axes);

        if !entries.is_empty() {
            crate::widgets::separator(ui);

            for (index, (action, shortcut)) in entries.iter().enumerate() {
                if crate::shortcut::menu_item(ui, action, shortcut) {
                    option = Some(index);
                }
            }

            crate::widgets::separator(ui);
            crate::shortcut::hints(
                ui,
                &[
                    ("Orbit", "Middle mouse"),
                    ("Pan", "Shift + Middle mouse"),
                    ("Zoom", "Mouse wheel"),
                    ("Fly", "Right mouse + WASD / QE"),
                    ("Fast", "Shift"),
                    ("Precise", "Alt"),
                ],
            );
        }
    }

    Tools {
        camera,
        reset,
        margin,
        axis,
        option,
    }
}

fn quality_width(ui: &dear_imgui_rs::Ui) -> f32 {
    ui.calc_text_size("1/8x")[0] + ui.clone_style().frame_padding()[0] * 2.0
}

fn quality_button(ui: &dear_imgui_rs::Ui, quality: &mut usize, options: &[&str]) {
    crate::controls::choice_button(
        ui,
        "Viewport quality",
        quality,
        options,
        [quality_width(ui), ui.frame_height()],
    );
}

#[allow(clippy::too_many_arguments)]
pub fn preview_tools(
    ui: &dear_imgui_rs::Ui,
    min: [f32; 2],
    view: &mut View,
    margin: bool,
    shortcuts: [&str; 2],
    quality: &mut usize,
    quality_options: &[&str],
    guide_button: impl FnOnce(),
) -> bool {
    ui.set_cursor_screen_pos([min[0] + 8.0, min[1] + 8.0]);
    ui.set_next_item_allow_overlap();

    quality_button(ui, quality, quality_options);
    ui.same_line();

    if crate::controls::text_button(ui, crate::icons::RESET, [ui.frame_height(); 2]) {
        *view = View::default();
    }

    crate::shortcut::tooltip(ui, "Fit canvas", shortcuts[0]);

    ui.same_line();

    let margin = margin_button(ui, margin, shortcuts[1]);
    ui.same_line();
    guide_button();

    margin
}

#[cfg(test)]
mod frame_tests {
    use super::camera_frame;

    #[test]
    fn camera_frame_keeps_the_canvas_aspect_inside_a_dynamic_view() {
        let wide_camera = camera_frame([10.0, 20.0], [1600.0, 1000.0], 16.0 / 9.0);

        assert_eq!([wide_camera[0][0], wide_camera[1][0]], [10.0, 1610.0]);
        assert!((wide_camera[0][1] - 70.0).abs() < 0.001);
        assert!((wide_camera[1][1] - 970.0).abs() < 0.001);
        assert_eq!(
            camera_frame([0.0, 0.0], [2000.0, 1000.0], 1.0),
            [[500.0, 0.0], [1500.0, 1000.0]]
        );
    }
}

#[cfg(test)]
mod navigation_tests {
    #[test]
    fn preview_zoom_preserves_the_mouse_anchor_and_fit_resets_the_view() {
        let mut view = super::View::default();

        view.pan = [20.0, -10.0];

        let anchor = [80.0, 40.0];
        let point = [anchor[0] - view.pan[0], anchor[1] - view.pan[1]];

        view.zoom_at(3.0, anchor);

        for axis in 0..2 {
            assert!((view.pan[axis] + point[axis] * view.zoom - anchor[axis]).abs() < 0.001);
        }

        view.zoom_at(1000.0, anchor);

        assert_eq!(view.zoom, 100.0);

        view = super::View::default();

        assert_eq!(view.pan, [0.0; 2]);
        assert_eq!(view.zoom, 1.0);

        view.zoom_at(-1.0, anchor);

        assert!(view.zoom < 1.0);
    }

    #[test]
    fn preview_overlay_controls_and_canvas_navigation_work_together() {
        use super::*;

        use dear_imgui_rs::{Condition, Context, MouseButton, TextureId};

        let _lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = Context::create();

        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();

        unsafe extern "C" fn sampler(
            _: *const dear_imgui_rs::sys::ImDrawList,
            _: *const dear_imgui_rs::sys::ImDrawCmd,
        ) {
        }
        // The test records draw commands without rendering; this static callback owns no data.
        unsafe {
            context
                .platform_io_mut()
                .set_draw_callback_set_sampler_linear_raw(Some(sampler));
        }

        context.io_mut().set_display_size([640.0, 360.0]);
        context.io_mut().set_delta_time(1.0 / 60.0);

        fn frame(
            context: &mut Context,
            view: &mut View,
            point: [f32; 2],
            buttons: [bool; 2],
            wheel: f32,
        ) -> ([[f32; 2]; 3], bool, bool) {
            let io = context.io_mut();

            io.add_mouse_pos_event(point);
            io.add_mouse_button_event(MouseButton::Left, buttons[0]);
            io.add_mouse_button_event(MouseButton::Middle, buttons[1]);
            io.add_mouse_wheel_event([0.0, wheel]);

            let ui = context.frame();
            let mut targets = [[0.0; 2]; 3];
            let mut margin = false;
            let mut guide_open = false;

            ui.window("Preview navigation test")
                .position([0.0; 2], Condition::Always)
                .size([640.0, 360.0], Condition::Always)
                .build(|| {
                    let origin = ui.cursor_screen_pos();

                    targets[0] = [
                        origin[0]
                            + 8.0
                            + super::quality_width(ui)
                            + ui.clone_style().item_spacing()[0]
                            + ui.frame_height() * 0.5,
                        origin[1] + 8.0 + ui.frame_height() * 0.5,
                    ];

                    draw_navigable(
                        ui,
                        Image {
                            size: [1920.0, 1080.0],
                            texture: TextureId::new(1),
                            nearest: false,
                        },
                        [624.0, 300.0],
                        super::Overlays::default(),
                        view,
                        &mut View::default(),
                        ui.io().mouse_delta(),
                    );

                    margin =
                        preview_tools(ui, origin, view, false, ["0", "M"], &mut 0, &["1x"], || {
                            let min = ui.item_rect_min();
                            let max = ui.item_rect_max();
                            targets[1] = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
                            let [x, y] = ui.cursor_screen_pos();
                            let half = ui.frame_height() * 0.5;
                            targets[2] = [x + half, y + half];

                            guide_button(ui, false, "P", || {
                                guide_open = true;
                                ui.text("Composition guides.");
                            });
                        });
                });

            context.end_frame();

            (targets, margin, guide_open)
        }

        let mut view = View {
            pan: [20.0, -10.0],
            zoom: 1.5,
        };
        let ([reset, margin, guide], _, _) =
            frame(&mut context, &mut view, [0.0; 2], [false; 2], 0.0);

        frame(&mut context, &mut view, reset, [false; 2], 0.0);
        frame(&mut context, &mut view, reset, [true, false], 0.0);
        frame(&mut context, &mut view, reset, [false; 2], 0.0);

        assert_eq!(view.pan, [0.0; 2]);
        assert_eq!(view.zoom, 1.0);

        frame(&mut context, &mut view, margin, [false; 2], 0.0);
        frame(&mut context, &mut view, margin, [true, false], 0.0);

        assert!(frame(&mut context, &mut view, margin, [false; 2], 0.0).1);

        let point = [300.0, 180.0];

        frame(&mut context, &mut view, point, [false; 2], 0.0);
        frame(&mut context, &mut view, point, [false, true], 0.0);
        frame(
            &mut context,
            &mut view,
            [point[0] + 20.0, point[1]],
            [false, true],
            0.0,
        );

        assert!(view.pan[0] > 0.0);

        frame(&mut context, &mut view, point, [false; 2], 0.0);
        frame(&mut context, &mut view, point, [false; 2], 1.0);
        frame(&mut context, &mut view, point, [false; 2], 0.0);

        assert!(view.zoom > 1.0);

        let zoom = view.zoom;
        frame(&mut context, &mut view, guide, [false; 2], 1.0);
        assert_eq!(view.zoom, zoom);

        frame(&mut context, &mut view, guide, [false; 2], 0.0);
        frame(&mut context, &mut view, guide, [true, false], 0.0);
        frame(&mut context, &mut view, guide, [false; 2], 0.0);
        assert!(frame(&mut context, &mut view, guide, [false; 2], 0.0).2);
    }

    #[test]
    fn pointer_wraps_inside_the_opposite_edge() {
        assert_eq!(super::wrap_target([50.0, 50.0], [0.0; 2], [100.0; 2]), None);
        assert_eq!(
            super::wrap_target([0.0, 50.0], [0.0; 2], [100.0; 2]),
            Some([94.0, 50.0])
        );
        assert_eq!(
            super::wrap_target([100.0, 100.0], [0.0; 2], [100.0; 2]),
            Some([6.0, 6.0])
        );
    }
}
