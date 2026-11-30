use crate::ui::inputs::{self, Action as InputAction};
use crate::{editor::Editor, ui::preview::playback};

use super::image;

const CONTROLS_HEIGHT: f32 = 72.0;

pub(super) fn draw(
    editor: &mut Editor,
    ui: &dear_imgui_rs::Ui,
    volume: &mut i32,
    draw_error: impl FnOnce(&Editor, &dear_imgui_rs::Ui, [f32; 2], [f32; 2]),
) -> bool {
    let viewport = ui.main_viewport();
    let viewport_pos = viewport.pos();
    let viewport_size = viewport.size();
    let is_exporting = editor.is_exporting();
    let plain_keyboard_input =
        !is_exporting && !ui.io().want_text_input() && !ui.is_any_item_active();

    if plain_keyboard_input && inputs::active(ui, InputAction::ToggleMargin) {
        editor.toggle_margin();
    }

    let margin = editor.margin_visible().then(|| editor.margin_size());
    let preview = image::preview(editor);

    kinematic_ui::windows::fullscreen(
        ui,
        "Fullscreen preview.",
        viewport_pos,
        viewport_size,
        false,
        || {
            image::draw(ui, preview, viewport_size, margin);
            draw_error(editor, ui, viewport_pos, viewport_size);
        },
    );

    playback::shortcuts(editor.timeline_mut(), ui, !is_exporting);

    let is_controlling = editor.timeline_mut().is_controlling;

    if !controls_visible(
        ui.io().mouse_pos(),
        viewport_pos,
        viewport_size,
        is_controlling,
    ) && !ui.is_popup_open_with_flags("", dear_imgui_rs::PopupQueryFlags::ANY_POPUP)
    {
        editor.timeline_mut().is_controlling = false;

        return false;
    }

    let controls_pos = [
        viewport_pos[0],
        viewport_pos[1] + (viewport_size[1] - CONTROLS_HEIGHT).max(0.0),
    ];
    let controls_size = [viewport_size[0], CONTROLS_HEIGHT.min(viewport_size[1])];
    let mut toggle_fullscreen = false;

    kinematic_ui::windows::fullscreen(
        ui,
        "Fullscreen controls.",
        controls_pos,
        controls_size,
        true,
        || {
            toggle_fullscreen = playback::fullscreen_controls(editor, ui, !is_exporting, volume);
        },
    );

    toggle_fullscreen
}

fn controls_visible(
    mouse: [f32; 2],
    viewport_pos: [f32; 2],
    viewport_size: [f32; 2],
    is_controlling: bool,
) -> bool {
    if is_controlling {
        return true;
    }

    let right = viewport_pos[0] + viewport_size[0];
    let bottom = viewport_pos[1] + viewport_size[1];
    let reveal_height = CONTROLS_HEIGHT.min(viewport_size[1]);

    (viewport_pos[0]..=right).contains(&mouse[0])
        && (bottom - reveal_height..=bottom).contains(&mouse[1])
}

#[cfg(test)]
mod tests {
    use super::controls_visible;

    #[test]
    fn controls_are_revealed_only_at_the_viewport_bottom() {
        let position = [100.0, 50.0];
        let size = [800.0, 600.0];

        assert!(!controls_visible([500.0, 500.0], position, size, false));
        assert!(controls_visible([500.0, 640.0], position, size, false));
        assert!(!controls_visible([50.0, 640.0], position, size, false));
    }

    #[test]
    fn active_controls_remain_visible() {
        assert!(controls_visible(
            [0.0, 0.0],
            [100.0, 50.0],
            [800.0, 600.0],
            true,
        ));
    }
}
