//! Shared editor style and font setup.

use dear_imgui_rs::{ColorStackToken, Context, FontId, StyleColor, Ui};

pub const CORNER_RADIUS: f32 = 12.0;
pub const WINDOW_PADDING: [f32; 2] = [8.0, 8.0];
pub const FRAME_PADDING: [f32; 2] = [6.0, 4.0];
pub const ITEM_SPACING: [f32; 2] = [8.0, 5.0];
pub const ERROR: [f32; 4] = [0.95, 0.33, 0.33, 1.0];
pub const WARNING: [f32; 4] = [0.89, 0.80, 0.33, 1.0];

pub fn contrast_text(background: [f32; 4]) -> [f32; 4] {
    let linear = |value: f32| {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    let luminance = linear(background[0]) * 0.2126
        + linear(background[1]) * 0.7152
        + linear(background[2]) * 0.0722;

    if luminance > 0.179 {
        [0.0, 0.0, 0.0, 1.0]
    } else {
        [1.0; 4]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub background: [f32; 4],
    pub accent: [f32; 4],
    pub contrast: f32,
    pub scale: f32,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: [0.0, 0.0, 0.0, 1.0],
            accent: [0.0, 0.549, 1.0, 1.0],
            contrast: 0.25,
            scale: 1.0,
        }
    }
}

impl Theme {
    fn dock_background(&self) -> [f32; 4] {
        let [r, g, b, alpha] = self.background;
        let contrast = self.contrast.clamp(0.0, 1.0);
        let darken = 0.2 + 0.4 * contrast;
        let brightness = r * 0.2126 + g * 0.7152 + b * 0.0722;

        if brightness * darken >= 8.0 / 255.0 {
            let factor = 1.0 - darken;

            [r * factor, g * factor, b * factor, alpha]
        } else {
            let lighten = 0.04 + 0.05 * contrast;
            let mix = |channel| channel + (1.0 - channel) * lighten;

            [mix(r), mix(g), mix(b), alpha]
        }
    }

    pub fn apply_scale(&self, context: &mut Context) {
        context
            .style_mut()
            .set_font_scale_main(self.scale.clamp(0.75, 1.25));
    }

    pub fn push<'ui>(&self, ui: &'ui Ui) -> Vec<ColorStackToken<'ui>> {
        let background = self.background;
        let contrast = self.contrast.clamp(0.0, 1.0);
        let foreground = contrast_text(background);
        let mix = |amount: f32| {
            [
                background[0] + (foreground[0] - background[0]) * amount * contrast,
                background[1] + (foreground[1] - background[1]) * amount * contrast,
                background[2] + (foreground[2] - background[2]) * amount * contrast,
                background[3],
            ]
        };
        let surface = mix(0.08);
        let hover = mix(0.14);
        let active = mix(0.22);
        let divider = self.dock_background();
        let guide = mix(0.12);
        let disabled = mix(0.50);
        let accent = self.accent;
        let colors = [
            (StyleColor::Text, foreground),
            (StyleColor::TextDisabled, disabled),
            (StyleColor::TextLink, accent),
            (StyleColor::TextSelectedBg, accent),
            (StyleColor::WindowBg, background),
            (StyleColor::ChildBg, background),
            (StyleColor::PopupBg, background),
            (StyleColor::DockingEmptyBg, divider),
            (StyleColor::Border, surface),
            (StyleColor::BorderShadow, [0.0; 4]),
            (StyleColor::FrameBg, surface),
            (StyleColor::FrameBgHovered, hover),
            (StyleColor::FrameBgActive, active),
            (StyleColor::TitleBg, surface),
            (StyleColor::TitleBgActive, surface),
            (StyleColor::TitleBgCollapsed, surface),
            (StyleColor::MenuBarBg, divider),
            (StyleColor::Button, surface),
            (StyleColor::ButtonHovered, hover),
            (StyleColor::ButtonActive, active),
            (StyleColor::Header, surface),
            (StyleColor::HeaderHovered, hover),
            (StyleColor::HeaderActive, active),
            (StyleColor::CheckMark, accent),
            (StyleColor::CheckboxSelectedBg, background),
            (StyleColor::SliderGrab, hover),
            (StyleColor::SliderGrabActive, accent),
            (StyleColor::ScrollbarBg, background),
            (StyleColor::ScrollbarGrab, surface),
            (StyleColor::ScrollbarGrabHovered, hover),
            (StyleColor::ScrollbarGrabActive, active),
            (StyleColor::Separator, divider),
            (StyleColor::SeparatorHovered, hover),
            (StyleColor::SeparatorActive, active),
            (StyleColor::ResizeGrip, surface),
            (StyleColor::ResizeGripHovered, hover),
            (StyleColor::ResizeGripActive, active),
            (StyleColor::Tab, surface),
            (StyleColor::TabHovered, hover),
            (StyleColor::TabSelected, background),
            (StyleColor::TabSelectedOverline, [0.0; 4]),
            (StyleColor::TabDimmed, background),
            (StyleColor::TabDimmedSelected, active),
            (StyleColor::TabDimmedSelectedOverline, [0.0; 4]),
            (StyleColor::DockingPreview, active),
            (StyleColor::TableHeaderBg, surface),
            (StyleColor::TableBorderStrong, [0.0; 4]),
            (StyleColor::TableBorderLight, [0.0; 4]),
            (StyleColor::TableRowBg, background),
            (StyleColor::TableRowBgAlt, surface),
            (StyleColor::InputTextCursor, foreground),
            (StyleColor::TreeLines, guide),
            (StyleColor::DragDropTarget, accent),
            (StyleColor::DragDropTargetBg, surface),
            (StyleColor::NavCursor, accent),
            (StyleColor::NavWindowingHighlight, accent),
            (StyleColor::NavWindowingDimBg, disabled),
            (StyleColor::UnsavedMarker, accent),
            (StyleColor::PlotLines, foreground),
            (StyleColor::PlotLinesHovered, accent),
            (StyleColor::PlotHistogram, foreground),
            (StyleColor::PlotHistogramHovered, accent),
        ];
        let mut tokens = colors
            .into_iter()
            .map(|(style_color, color)| ui.push_style_color(style_color, color))
            .collect::<Vec<_>>();

        // Stack guards must be released in reverse push order.
        tokens.reverse();

        tokens
    }
}

pub fn initialize(context: &mut Context, font: &'static [u8]) -> FontId {
    apply_geometry(context);

    context
        .style_mut()
        .set_color(StyleColor::ModalWindowDimBg, [0.0; 4]);

    load_font(context, font)
}

pub fn load_font(context: &mut Context, bytes: &'static [u8]) -> FontId {
    context
        .font_atlas()
        .add_font(&[dear_imgui_rs::FontSource::stb_truetype_with_size(
            dear_imgui_rs::StbTrueTypeFontData::from_slice(bytes)
                .expect("Embedded font must be valid."),
            16.0,
        )])
}

fn apply_geometry(context: &mut Context) {
    let style = context.style_mut();

    style.set_window_rounding(CORNER_RADIUS);
    style.set_child_rounding(CORNER_RADIUS);
    style.set_popup_rounding(CORNER_RADIUS);
    style.set_frame_rounding(CORNER_RADIUS);
    style.set_menu_item_rounding(CORNER_RADIUS);
    style.set_selectable_rounding(CORNER_RADIUS);
    style.set_grab_rounding(CORNER_RADIUS);
    style.set_tab_rounding(CORNER_RADIUS);
    style.set_scrollbar_rounding(CORNER_RADIUS);
    style.set_image_rounding(CORNER_RADIUS);
    style.set_drag_drop_target_rounding(CORNER_RADIUS);
    style.set_window_border_size(0.0);
    style.set_child_border_size(0.0);
    style.set_popup_border_size(0.0);
    style.set_frame_border_size(0.0);
    style.set_tab_border_size(0.0);
    style.set_tab_bar_border_size(0.0);
    style.set_tab_bar_overline_size(0.0);
    style.set_separator_size(1.0);
    style.set_window_padding(WINDOW_PADDING);
    style.set_frame_padding(FRAME_PADDING);
    style.set_item_spacing(ITEM_SPACING);
    style.set_item_inner_spacing([6.0, 4.0]);
    style.set_scrollbar_size(12.0);
    style.set_grab_min_size(10.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accent_text_contrasts_with_bright_and_dark_colors() {
        assert_eq!(super::contrast_text([1.0; 4]), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(super::contrast_text([0.0, 0.0, 0.0, 1.0]), [1.0; 4]);
        assert_eq!(
            super::contrast_text([1.0, 1.0, 0.0, 1.0]),
            [0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(super::contrast_text([0.0, 0.0, 1.0, 1.0]), [1.0; 4]);
    }

    #[test]
    fn dock_background_preserves_background_tint_and_follows_contrast() {
        let background = [0.2, 0.3, 0.4, 1.0];
        let mut theme = Theme {
            background,
            contrast: 0.25,
            ..Theme::default()
        };
        let subtle = theme.dock_background();

        theme.contrast = 1.0;

        let strong = theme.dock_background();

        for channel in 0..3 {
            assert!(strong[channel] > 0.0);
            assert!(strong[channel] < subtle[channel]);
            assert!(subtle[channel] < background[channel]);
            assert!((strong[channel] / background[channel] - 0.4).abs() < 0.0001);
        }
        assert_eq!(strong[3], background[3]);
    }

    #[test]
    fn window_borders_match_title_bars_and_dividers_lighten_near_black() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = Context::create();

        apply_geometry(&mut context);

        assert_eq!(context.style().frame_border_size(), 0.0);
        assert_eq!(context.style().window_border_size(), 0.0);
        assert_eq!(context.style().popup_border_size(), 0.0);
        assert_eq!(context.style().frame_rounding(), CORNER_RADIUS);
        assert_eq!(context.style().menu_item_rounding(), CORNER_RADIUS);
        assert_eq!(context.style().selectable_rounding(), CORNER_RADIUS);

        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([640.0, 480.0]);
        context.io_mut().set_delta_time(1.0 / 60.0);

        for background in [[0.0, 0.0, 0.0, 1.0], Theme::default().background, [1.0; 4]] {
            let theme = Theme {
                background,
                ..Theme::default()
            };
            let ui = context.frame();

            {
                let _colors = theme.push(ui);
                let border = ui.style_color(StyleColor::Border);

                assert_eq!(ui.style_color(StyleColor::TitleBg), border);
                assert_eq!(ui.style_color(StyleColor::TitleBgActive), border);
                assert_eq!(ui.style_color(StyleColor::TitleBgCollapsed), border);

                let divider = ui.style_color(StyleColor::DockingEmptyBg);
                assert_eq!(ui.style_color(StyleColor::MenuBarBg), divider);
                assert_eq!(ui.style_color(StyleColor::Separator), divider);
                if background[0] < 0.05 {
                    assert!(divider[0] - background[0] >= 8.0 / 255.0);
                } else {
                    assert!(divider[0] < background[0]);
                }
            }

            context.end_frame();
        }
    }
}
