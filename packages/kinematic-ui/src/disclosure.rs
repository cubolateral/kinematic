//! Disclosure chevrons shared by collapsible rows.

use dear_imgui_rs::{DrawListMut, StyleColor, Ui};

use crate::{icons, widgets::text_size};

pub(crate) const WIDTH: f32 = 16.0;
pub(crate) const LABEL_OFFSET: f32 = WIDTH + 4.0;

/// Draws a chevron centered in the space reserved by the row.
pub fn draw(ui: &Ui, draw: &DrawListMut<'_>, position: [f32; 2], size: [f32; 2], expanded: bool) {
    let icon = if expanded {
        icons::CHEVRON_DOWN
    } else {
        icons::CHEVRON_RIGHT
    };
    let icon_size = text_size(ui, icon);

    draw.add_text(
        [
            position[0] + (size[0] - icon_size[0]) * 0.5,
            position[1] + (size[1] - icon_size[1]) * 0.5,
        ],
        ui.get_color_u32(StyleColor::TextDisabled),
        icon,
    );
}
