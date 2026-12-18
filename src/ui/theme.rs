use dear_imgui_rs::{ColorStackToken, Context, FontId, StyleStackToken, Ui};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
#[serde(default)]
pub(super) struct Appearance {
    pub background: [f32; 4],
    pub accent: [f32; 4],
    pub contrast: f32,
    pub scale: f32,
    pub border_radius: f32,
    pub window_spacing: f32,
    #[serde(rename = "external_editor")]
    pub editor: super::code::Settings,
}

impl Default for Appearance {
    fn default() -> Self {
        let visual = kinematic_ui::theme::Theme::default();

        Self {
            background: visual.background,
            accent: visual.accent,
            contrast: visual.contrast,
            scale: visual.scale,
            border_radius: kinematic_ui::theme::CORNER_RADIUS,
            window_spacing: 2.0,
            editor: super::code::Settings::default(),
        }
    }
}

impl Appearance {
    pub fn apply_scale(&self, context: &mut Context) {
        self.visual().apply_scale(context);
    }

    fn visual(&self) -> kinematic_ui::theme::Theme {
        kinematic_ui::theme::Theme {
            background: self.background,
            accent: self.accent,
            contrast: self.contrast,
            scale: self.scale,
        }
    }

    pub fn push<'ui>(&self, ui: &'ui Ui) -> Vec<ColorStackToken<'ui>> {
        self.visual().push(ui)
    }

    pub fn window_style<'ui>(&self, ui: &'ui Ui) -> Vec<StyleStackToken<'ui>> {
        super::windows::style(
            ui,
            self.border_radius.clamp(0.0, 12.0),
            self.window_spacing.clamp(1.0, 16.0),
        )
    }
}

pub(super) fn initialize(context: &mut Context) -> FontId {
    kinematic_ui::theme::initialize(
        context,
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/JetBrainsMonoNerdFont-Regular.ttf"
        )),
    )
}
