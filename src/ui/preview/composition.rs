use kinematic_ui::{canvas, controls, widgets};

use crate::{
    editor::composition::{Composition, Geometry, Kind, Rotation},
    ui::inputs::{self, Action},
};

pub(super) fn overlay(geometry: &Geometry) -> canvas::Guide<'_> {
    canvas::Guide {
        lines: &geometry.lines,
    }
}

pub(super) fn shortcut(ui: &dear_imgui_rs::Ui, keyboard: bool, state: &mut Composition) {
    if keyboard && inputs::active(ui, Action::ToggleComposition) {
        state.visible = !state.visible;
    }
}

pub(super) fn button(ui: &dear_imgui_rs::Ui, state: &mut Composition) {
    let shortcut = &inputs::map().binding(Action::ToggleComposition).display;

    canvas::guide_button(ui, state.visible, shortcut, || {
        controls::checkbox(ui, "Show composition guide", &mut state.visible);
        widgets::separator(ui);

        for (kind, label) in [
            (Kind::Thirds, "Rule of thirds"),
            (Kind::GoldenGrid, "Golden grid"),
            (Kind::Spiral, "Golden spiral"),
            (Kind::Triangles, "Golden triangles"),
            (Kind::Center, "Center"),
            (Kind::Diagonals, "Diagonals"),
        ] {
            if controls::radio_button(ui, label, state.kind == kind) {
                state.kind = kind;
                state.visible = true;
            }
        }

        match state.kind {
            Kind::Spiral => {
                widgets::separator(ui);
                for (index, rotation) in Rotation::ALL.into_iter().enumerate() {
                    if index > 0 {
                        ui.same_line();
                    }
                    let label = format!("{}°", rotation.degrees());
                    if controls::radio_button(ui, &label, state.rotation == rotation) {
                        state.rotation = rotation;
                    }
                }
                controls::checkbox(ui, "Mirror", &mut state.mirrored);
                controls::checkbox(ui, "Show subdivisions", &mut state.subdivisions);
            }
            Kind::Triangles => {
                widgets::separator(ui);
                controls::checkbox(ui, "Reverse diagonal", &mut state.reverse_diagonal);
            }
            _ => {}
        }
    });
}
