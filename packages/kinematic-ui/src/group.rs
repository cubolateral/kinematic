//! Collapsible section headers with caller-owned state.

use dear_imgui_rs::{IndentToken, SelectableFlags, StyleColor, Ui};

use crate::{disclosure, widgets::text_size};

/// Draws a group header and returns its expanded state.
pub fn header(ui: &Ui, title: &str, expanded: bool) -> bool {
    let _id = ui.push_id(title);
    ui.spacing();

    let position = ui.cursor_screen_pos();
    let size = [ui.content_region_avail_width().max(1.0), ui.frame_height()];
    let clicked = ui
        .selectable_config("##Group")
        .size(size)
        .flags(SelectableFlags::NO_AUTO_CLOSE_POPUPS)
        .build();
    let expanded = if clicked { !expanded } else { expanded };
    let y = position[1] + (size[1] - text_size(ui, title)[1]) * 0.5;
    let draw = ui.get_window_draw_list();
    let _clip = draw.push_clip_rect(
        position,
        [position[0] + size[0], position[1] + size[1]],
        true,
    );

    disclosure::draw(ui, &draw, position, [disclosure::WIDTH, size[1]], expanded);
    draw.add_text(
        [position[0] + disclosure::LABEL_OFFSET, y],
        ui.get_color_u32(StyleColor::Text),
        title,
    );

    expanded
}

/// Indents group content one level past its heading.
pub fn begin_body(ui: &Ui) -> IndentToken<'_> {
    ui.begin_indent_by(disclosure::LABEL_OFFSET + disclosure::WIDTH)
}

#[cfg(test)]
mod tests {
    use dear_imgui_rs::{Condition, Context, MouseButton};

    #[test]
    fn clicking_the_header_toggles_only_its_group() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = Context::create();
        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([640.0, 480.0]);

        let mut click = [0.0; 2];
        let mut first = true;
        let mut second = true;

        for frame in 0..8 {
            if frame >= 2 {
                context.io_mut().add_mouse_pos_event(click);

                match (frame - 2) % 3 {
                    1 => context
                        .io_mut()
                        .add_mouse_button_event(MouseButton::Left, true),
                    2 => context
                        .io_mut()
                        .add_mouse_button_event(MouseButton::Left, false),
                    _ => {}
                }
            }

            let ui = context.frame();
            ui.window("Group interaction test")
                .position([0.0; 2], Condition::Always)
                .size([360.0, 200.0], Condition::Always)
                .build(|| {
                    first = super::header(ui, "Transform", first);
                    let min = ui.item_rect_min();
                    let max = ui.item_rect_max();
                    click = [max[0] - 20.0, (min[1] + max[1]) * 0.5];

                    second = super::header(ui, "Shader Uniforms", second);
                });
            context.end_frame();

            assert!(second);
            assert_eq!(first, !(4..7).contains(&frame));
        }
    }
}
