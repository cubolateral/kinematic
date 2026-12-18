//! Flat timeline lanes, blocks, handles, and waveform strokes.

use super::metrics::{CLIP_HANDLE, EVENT_HEIGHT, PANEL_TEXT_PADDING};
use dear_imgui_rs::{DrawCornerFlags, DrawListMut, StyleColor, Ui};

pub fn separator(ui: &Ui, draw: &DrawListMut<'_>, left: f32, right: f32, y: f32) {
    draw.add_line_h(left, right, y, ui.get_color_u32(StyleColor::TreeLines), 1.0);
}

pub fn scene(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    label: &str,
    active: bool,
    hovered: bool,
    focused: bool,
) -> Option<[f32; 2]> {
    let [min, max] = bounds;
    let fill = ui.get_color_u32(if hovered {
        StyleColor::ButtonHovered
    } else if active {
        StyleColor::HeaderActive
    } else {
        StyleColor::Header
    });

    draw.add_rect(min, [(max[0] - 1.0).max(min[0]), max[1]], fill)
        .rounding(ui.clone_style().frame_rounding())
        .filled(true)
        .build();

    let y = min[1] + (EVENT_HEIGHT - ui.calc_text_size(label)[1]) * 0.5;
    let arrow_spacing = ui.calc_text_size(crate::icons::ARROW_LEFT)[0] + ui.calc_text_size(" ")[0];
    let _clip = draw.push_clip_rect(min, max, true);

    draw.add_text(
        [
            min[0] + PANEL_TEXT_PADDING + if focused { arrow_spacing } else { 0.0 },
            y,
        ],
        ui.get_color_u32(StyleColor::Text),
        label,
    );

    focused.then_some([min[0] + PANEL_TEXT_PADDING, y])
}

pub fn event_span(ui: &Ui, draw: &DrawListMut<'_>, min: [f32; 2], max: [f32; 2]) {
    if max[0] > min[0] {
        let rounding = ui.clone_style().frame_rounding();
        draw.add_rect(
            min,
            max,
            ui.get_color_u32_with_alpha(StyleColor::CheckMark, 0.5),
        )
        .rounding(rounding)
        .flags(DrawCornerFlags::LEFT)
        .filled(true)
        .build();
    }
}

pub fn event_handle(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    label: &str,
    has_span: bool,
) {
    let [min, max] = bounds;
    let accent = ui.get_color_u32(StyleColor::CheckMark);
    let text = crate::theme::contrast_text(ui.style_color(StyleColor::CheckMark));
    let rounding = ui.clone_style().frame_rounding();
    let draw_min = if has_span {
        [min[0] - rounding, min[1]]
    } else {
        min
    };

    draw.add_rect(draw_min, max, accent)
        .rounding(rounding)
        .flags(DrawCornerFlags::ALL)
        .filled(true)
        .build();

    let _clip = draw.push_clip_rect(min, max, true);

    draw.add_text(
        [
            min[0] + PANEL_TEXT_PADDING,
            min[1] + (EVENT_HEIGHT - ui.calc_text_size(label)[1]) * 0.5,
        ],
        text,
        label,
    );
}

pub fn back(ui: &Ui, draw: &DrawListMut<'_>, position: [f32; 2]) -> (bool, bool) {
    ui.set_cursor_screen_pos(position);

    let clicked = ui.invisible_button(
        "##back_to_all_scenes",
        ui.calc_text_size(crate::icons::ARROW_LEFT),
    );
    let hovered = ui.is_item_hovered();

    draw.add_text(
        position,
        ui.get_color_u32(if hovered {
            StyleColor::TextDisabled
        } else {
            StyleColor::Text
        }),
        crate::icons::ARROW_LEFT,
    );

    (clicked, hovered)
}

pub fn audio_header(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    min: [f32; 2],
    width: f32,
    collapsed: bool,
) -> bool {
    let clicked = ui.invisible_button("##audio_header", [width, 24.0]);

    draw.add_text(
        [min[0] + 10.0, min[1] + 4.0],
        ui.get_color_u32(StyleColor::Text),
        if collapsed {
            crate::icons::CHEVRON_RIGHT
        } else {
            crate::icons::CHEVRON_DOWN
        },
    );
    draw.add_text(
        [min[0] + 30.0, min[1] + 4.0],
        ui.get_color_u32(StyleColor::Text),
        "Audio",
    );

    clicked
}

pub fn audio(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    selected: bool,
    hovered: bool,
) {
    let [min, max] = bounds;

    draw.add_rect(
        min,
        max,
        ui.get_color_u32(if hovered {
            StyleColor::ButtonHovered
        } else if selected {
            StyleColor::HeaderActive
        } else {
            StyleColor::Header
        }),
    )
    .rounding(ui.clone_style().frame_rounding())
    .filled(true)
    .build();
}

pub fn audio_label(ui: &Ui, draw: &DrawListMut<'_>, bounds: [[f32; 2]; 2], label: &str) {
    let [min, max] = bounds;
    let _clip = draw.push_clip_rect(min, max, true);

    draw.add_text(
        [min[0] + CLIP_HANDLE, min[1] + 3.0],
        ui.get_color_u32(StyleColor::Text),
        label,
    );
}

pub fn waveform(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    gain: f32,
    mut peaks: impl FnMut(f32, f32) -> [f32; 2],
) {
    let [min, max] = bounds;
    let center = min[1] + 41.0;
    let scale = 17.0 * gain;
    let accent = ui.get_color_u32(StyleColor::CheckMark);

    for pixel in 0..(max[0] - min[0]).ceil() as usize {
        let x = min[0] + pixel as f32;
        let [low, high] = peaks(x, (x + 1.0).min(max[0]));

        draw.add_line(
            [x, center - high * scale],
            [x, center - low * scale],
            accent,
        )
        .build();
    }
}

/// Paints time-ordered markers, placing overlapping hit areas on separate rows.
pub fn marker_row<'a>(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    bounds: [f32; 2],
    markers: impl IntoIterator<Item = (f32, &'a str, bool)>,
) -> Option<usize> {
    let slot = ui.text_line_height().max(14.0) + 2.0;
    let top = ui.cursor_screen_pos()[1];
    let accent = ui.get_color_u32(StyleColor::CheckMark);
    let mut ends = Vec::new();
    let mut hovered = None;
    let half = (bounds[1] - bounds[0]).min(slot) * 0.5;
    for (index, (x, id, selected)) in markers.into_iter().enumerate() {
        let x = x.clamp(bounds[0] + half, (bounds[1] - half).max(bounds[0] + half));
        let row = ends.iter().position(|end| x >= *end).unwrap_or(ends.len());
        if row == ends.len() {
            ends.push(x + slot);
        } else {
            ends[row] = x + slot;
        }
        let y = top + (row as f32 + 0.5) * slot;
        let over = ui.is_window_hovered()
            && ui.is_mouse_hovering_rect([x - half, y - slot * 0.5], [x + half, y + slot * 0.5]);
        draw.add_circle([x, y], slot * 0.24, accent)
            .filled(true)
            .build();
        if over || selected {
            draw.add_circle([x, y], slot * 0.38, accent).build();
        }
        if over {
            hovered = Some(index);
            ui.tooltip_text(id);
        }
    }
    if !ends.is_empty() {
        ui.dummy([1.0, ends.len() as f32 * slot]);
    }
    hovered
}

#[cfg(test)]
mod tests {
    #[test]
    fn coincident_markers_have_independent_hit_areas() {
        use dear_imgui_rs::{Condition, WindowFlags};
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = dear_imgui_rs::Context::create();
        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([320.0, 240.0]);
        context.io_mut().set_delta_time(1.0 / 60.0);
        let mut top = 0.0;
        let mut slot = 0.0;
        for expected in [None, Some(0), Some(1), Some(2)] {
            if let Some(index) = expected {
                let (x, row) = if index == 2 {
                    (120.0, 0)
                } else {
                    (50.0, index)
                };
                context
                    .io_mut()
                    .add_mouse_pos_event([x, top + (row as f32 + 0.5) * slot]);
            }
            let ui = context.frame();
            ui.window("Timeline")
                .position([0.0, 0.0], Condition::Always)
                .size([320.0, 240.0], Condition::Always)
                .flags(WindowFlags::NO_DECORATION)
                .build(|| {
                    top = ui.cursor_screen_pos()[1];
                    slot = ui.text_line_height().max(14.0) + 2.0;
                    let draw = ui.get_window_draw_list();
                    let hit = super::marker_row(
                        ui,
                        &draw,
                        [0.0, 300.0],
                        [
                            (50.0, "Entrance", false),
                            (50.0, "Exit", false),
                            (120.0, "Arc", false),
                        ],
                    );
                    super::separator(ui, &draw, 0.0, 300.0, ui.cursor_screen_pos()[1]);
                    assert_eq!(hit, expected);
                });
            context.end_frame();
        }
    }

    #[test]
    fn event_span_meets_the_handle_without_a_gap_and_keeps_rounded_outer_corners() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = dear_imgui_rs::Context::create();

        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([640.0, 480.0]);
        context.io_mut().set_delta_time(1.0 / 60.0);
        context
            .style_mut()
            .set_frame_rounding(crate::theme::CORNER_RADIUS);

        let ui = context.frame();

        let draw = ui.get_foreground_draw_list();
        let accent = ui.get_color_u32(super::StyleColor::CheckMark);
        let seam = 50.0;
        let rounding = ui.clone_style().frame_rounding();
        super::event_span(ui, &draw, [10.0, 20.0], [50.0, 70.0]);
        super::event_handle(ui, &draw, [[seam, 20.0], [100.0, 70.0]], "", true);
        drop(draw);

        let frame = context.render_legacy();
        let vertices = frame
            .draw_data()
            .draw_lists()
            .flat_map(|list| list.vtx_buffer())
            .collect::<Vec<_>>();

        assert!(
            vertices.iter().any(|vertex| {
                vertex.col == accent
                    && vertex.pos[0] < seam
                    && vertex.pos[0] > seam - rounding - 1.0
            }),
            "The handle should cover the trail seam."
        );
        for corner in [[10.0, 20.0], [10.0, 70.0], [100.0, 20.0], [100.0, 70.0]] {
            assert!(!vertices.iter().any(|vertex| vertex.pos == corner));
        }
    }
}

pub fn audio_lanes(
    ui: &Ui,
    draw: &DrawListMut<'_>,
    top: [f32; 2],
    width: f32,
    height: f32,
    count: usize,
) {
    let first = (((draw.clip_rect_min()[1] - top[1]) / height)
        .ceil()
        .max(1.0) as usize)
        .min(count);
    let last = (((draw.clip_rect_max()[1] - top[1]) / height)
        .floor()
        .max(0.0) as usize)
        .min(count.saturating_sub(1));

    for lane in first..=last {
        separator(
            ui,
            draw,
            top[0],
            top[0] + width,
            top[1] + lane as f32 * height - 1.0,
        );
    }
}
