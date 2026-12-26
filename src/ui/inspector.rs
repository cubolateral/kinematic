mod audio;

use crate::{
    core::{
        TrackChoices, TrackLimits, TrackStorage, TrackValue,
        components::{Inspection, InspectionField, Name},
        normalized_quaternion,
        objects::{CanvasSettings, ProjectionSource},
        types::Paint,
    },
    editor::Editor,
};
use std::collections::{HashMap, HashSet};

use kinematic_ui::{controls, group, numbers, properties, widgets};

pub(super) const WINDOW_NAME: &str = "Inspector";
#[derive(Default)]
pub(super) struct State {
    audio: audio::State,
    numeric: numbers::State,
    rotations: HashMap<dear_imgui_rs::Id, RotationEdit>,
    collapsed_groups: HashSet<String>,
}

struct RotationEdit {
    quaternion: glam::Quat,
    euler: [f32; 3],
    raw: [f32; 4],
    mode: usize,
}

impl RotationEdit {
    fn new(quaternion: glam::Quat) -> Self {
        Self {
            quaternion,
            euler: euler_degrees(quaternion),
            raw: quaternion.to_array(),
            mode: 0,
        }
    }

    fn sync(&mut self, quaternion: glam::Quat) {
        if self.quaternion != quaternion {
            self.quaternion = quaternion;
            self.euler = euler_degrees(quaternion);
            self.raw = quaternion.to_array();
        }
    }
}

pub(super) fn draw(
    editor: &mut Editor,
    ui: &dear_imgui_rs::Ui,
    state: &mut State,
    workspace: &mut super::workspace::State,
) {
    let selected = editor.selected_object();
    let is_exporting = editor.is_exporting();
    let is_playing = editor.timeline_mut().is_playing();

    workspace.sidebar_panel(ui, 2, || {
        super::timeline::audio_shortcuts(editor, ui, true);

        if let Some(clip) = editor.selected_audio() {
            audio::draw(editor, ui, &mut state.audio, clip);

            return;
        }

        state.audio = audio::State::default();

        let Some((scene_index, entity)) = selected else {
            widgets::muted(ui, "Nothing to inspect.");

            return;
        };
        let _object_id = ui.push_id(&format!("{scene_index}:{}", entity.to_bits()));
        let (scene, inspector_edits) = editor.inspector_scene_mut(scene_index);
        let world = scene.world();
        let Ok(inspection) = world.get::<&Inspection>(entity) else {
            widgets::muted(ui, "The selected object is unavailable.");

            return;
        };
        let name = world
            .get::<&Name>(entity)
            .expect("Inspected object must contain a Name component.");

        header(ui, name.get(), &format!("Type: {}", inspection.object_name));

        if let Ok(settings) = world.get::<&CanvasSettings>(entity) {
            properties::read_only(
                ui,
                "Resolution",
                &format!("{} x {}.", settings.resolution.0, settings.resolution.1),
            );
        }

        if let Ok(source) = world.get::<&ProjectionSource>(entity) {
            properties::read_only(
                ui,
                "Source canvas",
                &source.0.map_or_else(
                    || "Unassigned.".into(),
                    |texture| format!("{}.", texture.entity.to_bits()),
                ),
            );
        }

        for (group_index, (name, targets)) in inspection
            .track_groups(&world, entity)
            .into_iter()
            .enumerate()
        {
            let targets = targets
                .into_iter()
                .filter(|target| {
                    inspection.object_name != "Code"
                        || !matches!(target.name(), "selection" | "highlights")
                })
                .collect::<Vec<_>>();

            if targets.is_empty() {
                continue;
            }

            let _group_id = ui.push_id(group_index);

            let was_expanded = !state.collapsed_groups.contains(&name);
            let expanded = group::header(ui, &name, was_expanded);

            if expanded != was_expanded {
                if expanded {
                    state.collapsed_groups.remove(&name);
                } else {
                    state.collapsed_groups.insert(name);
                }
            }

            if !expanded {
                continue;
            }

            let _body = group::begin_body(ui);

            for target in targets {
                let _id = ui.push_id(target.name());
                let target = match target {
                    InspectionField::Track(track) => track,
                    InspectionField::ReadOnlyUniform(name) => {
                        properties::read_only(ui, &name, "Active");
                        continue;
                    }
                };
                let _disabled = ui.begin_disabled_with_cond(is_exporting || is_playing);
                let mut value = target.get(&world, entity);
                let before = value.clone();
                let edit = edit_value(
                    ui,
                    state,
                    target.name(),
                    &mut value,
                    Some(&target),
                    inspector_edits.original(entity, &target),
                );

                if edit.changed {
                    value = target.clamp(value);

                    if target.validate(&value).is_ok() && value != before {
                        inspector_edits.record(entity, target.clone(), before);

                        target.set(&world, entity, value);

                        scene.invalidate();
                    }
                }

                if edit.reset {
                    inspector_edits.reset(scene, entity, &target);
                }
            }
        }
    });
}

fn header(ui: &dear_imgui_rs::Ui, name: &str, details: &str) {
    widgets::text(ui, name);

    ui.same_line();

    widgets::muted(ui, details);
    widgets::separator(ui);

    ui.spacing();
}

fn edit_value(
    ui: &dear_imgui_rs::Ui,
    state: &mut State,
    name: &str,
    value: &mut TrackValue,
    track: Option<&TrackStorage>,
    original: Option<&TrackValue>,
) -> properties::Edit {
    let changed = match value {
        TrackValue::Vector2(v) => edit_float_components(
            ui,
            &mut state.numeric,
            name,
            v.to_array(),
            channels(original),
            ["x", "y"],
            "",
        )
        .is_some_and(|values| {
            *v = values.into();
            true
        }),
        TrackValue::Vector3(v) => edit_float_components(
            ui,
            &mut state.numeric,
            name,
            v.to_array(),
            channels(original),
            ["x", "y", "z"],
            "",
        )
        .is_some_and(|values| {
            *v = values.into();
            true
        }),
        TrackValue::Quad(v) => edit_float_components(
            ui,
            &mut state.numeric,
            name,
            v.to_array(),
            channels(original),
            ["a", "b", "c", "d"],
            "",
        )
        .is_some_and(|values| {
            *v = values.into();
            true
        }),
        TrackValue::Quaternion(v) => ui.group(|| edit_rotation(ui, state, name, v, original)),
        _ => {
            return properties::row(ui, name, original.is_some(), || {
                edit_value_input(ui, state, "##value", value, track)
            });
        }
    };

    properties::Edit {
        changed,
        ..Default::default()
    }
}

fn channels<const N: usize>(original: Option<&TrackValue>) -> Option<[f32; N]> {
    original.map(|value| std::array::from_fn(|i| value.channel(i as u8)))
}

fn edit_rotation(
    ui: &dear_imgui_rs::Ui,
    state: &mut State,
    name: &str,
    value: &mut glam::Quat,
    original: Option<&TrackValue>,
) -> bool {
    let _id = ui.push_id(name);
    let id = ui.get_id("rotation_mode");
    let rotation = state
        .rotations
        .entry(id)
        .or_insert_with(|| RotationEdit::new(*value));
    rotation.sync(*value);

    let mut mode = rotation.mode;
    let original = match original {
        Some(TrackValue::Quaternion(value)) => Some(*value),
        _ => None,
    };
    let changed = if mode == 0 {
        let baseline = original.map(euler_degrees);
        edit_float_components(
            ui,
            &mut state.numeric,
            name,
            rotation.euler,
            baseline,
            ["x", "y", "z"],
            "°",
        )
        .is_some_and(|angles| {
            *value = if Some(angles) == baseline {
                original.unwrap()
            } else {
                quaternion_from_degrees(angles)
            };
            let rotation = state.rotations.get_mut(&id).unwrap();
            rotation.quaternion = *value;
            rotation.euler = angles;
            rotation.raw = value.to_array();
            true
        })
    } else {
        let baseline = original.map(|value| value.to_array());
        edit_float_components(
            ui,
            &mut state.numeric,
            name,
            rotation.raw,
            baseline,
            ["x", "y", "z", "w"],
            "",
        )
        .is_some_and(|raw| {
            *value = if Some(raw) == baseline {
                original.unwrap()
            } else {
                normalized_quaternion(glam::Quat::from_array(raw))
            };
            let rotation = state.rotations.get_mut(&id).unwrap();
            rotation.quaternion = *value;
            rotation.raw = raw;
            rotation.euler = euler_degrees(*value);
            true
        })
    };

    let mode_edit = properties::row(ui, "", false, || {
        let changed = controls::choice(ui, "##rotation_mode", &mut mode, &["Euler", "Quaternion"]);

        if ui.is_item_hovered() {
            widgets::tooltip(ui, "Euler angles use degrees and XYZ rotation order");
        }

        changed
    });
    if mode_edit.changed {
        state.rotations.get_mut(&id).unwrap().mode = mode;
    }

    changed
}

fn edit_value_input(
    ui: &dear_imgui_rs::Ui,
    state: &mut State,
    name: &str,
    value: &mut TrackValue,
    track: Option<&TrackStorage>,
) -> bool {
    match value {
        TrackValue::Bool(v) => {
            controls::checkbox(ui, if *v { "On###value" } else { "Off###value" }, v)
        }
        TrackValue::Enum(v) => {
            let Some(track) = track else {
                return false;
            };
            let TrackChoices::Enum(variants) = track.choices() else {
                return false;
            };
            let Some(mut current) = variants.iter().position(|variant| variant == v) else {
                return false;
            };

            if controls::choice(ui, name, &mut current, variants) {
                *v = variants[current];

                true
            } else {
                false
            }
        }
        TrackValue::F32(v) => {
            let format = numbers::float_format(*v);
            let (min, max) = match track.map(TrackStorage::limits) {
                Some(TrackLimits::F32 { min, max }) => (*min, *max),
                _ => (None, None),
            };

            numbers::drag(
                ui,
                &mut state.numeric,
                name,
                v,
                0.01,
                &format,
                min.as_ref(),
                max.as_ref(),
            )
        }
        TrackValue::U32(v) => numbers::drag(
            ui,
            &mut state.numeric,
            name,
            v,
            1.0,
            "%u",
            match track.map(TrackStorage::limits) {
                Some(TrackLimits::U32 { min, .. }) => min.as_ref(),
                _ => None,
            },
            match track.map(TrackStorage::limits) {
                Some(TrackLimits::U32 { max, .. }) => max.as_ref(),
                _ => None,
            },
        ),
        TrackValue::I32(v) => numbers::drag(
            ui,
            &mut state.numeric,
            name,
            v,
            1.0,
            "%d",
            match track.map(TrackStorage::limits) {
                Some(TrackLimits::I32 { min, .. }) => min.as_ref(),
                _ => None,
            },
            match track.map(TrackStorage::limits) {
                Some(TrackLimits::I32 { max, .. }) => max.as_ref(),
                _ => None,
            },
        ),
        TrackValue::Vector2(_)
        | TrackValue::Vector3(_)
        | TrackValue::Quad(_)
        | TrackValue::Quaternion(_) => {
            unreachable!("Compound values are edited as a group.")
        }
        TrackValue::Color(v)
        | TrackValue::Paint(Paint {
            color: v,
            gradient: None,
        }) => {
            let mut values = v.rgba();

            if controls::color(ui, name, &mut values) {
                *v = crate::core::types::Color::new(values[0], values[1], values[2], values[3]);

                true
            } else {
                false
            }
        }
        TrackValue::Paint(Paint {
            gradient: Some(gradient),
            ..
        }) => {
            widgets::text(ui, gradient.to_string());

            false
        }
        TrackValue::CodeRanges(v) => {
            widgets::text(ui, format!("{name}: {v}"));

            false
        }
        TrackValue::LatexSelection(v) => {
            properties::read_only(ui, name, &v.to_string());

            false
        }
        TrackValue::String(v) => {
            if let Some(TrackStorage::Custom(schema)) = track
                && let Some(mut current) = schema.choices.iter().position(|choice| choice == v)
            {
                if controls::choice(ui, name, &mut current, &schema.choices) {
                    *v = schema.choices[current].clone();
                    return true;
                }

                false
            } else {
                controls::text_area(ui, name, v)
            }
        }
    }
}

fn edit_float_components<const N: usize>(
    ui: &dear_imgui_rs::Ui,
    numeric: &mut numbers::State,
    name: &str,
    mut values: [f32; N],
    original: Option<[f32; N]>,
    prefixes: [&str; N],
    unit: &str,
) -> Option<[f32; N]> {
    properties::compound(ui, name, &mut values, prefixes, original, |_, value| {
        let format = format!("{}{unit}", numbers::float_format(*value));

        numbers::drag(
            ui,
            numeric,
            "##value",
            value,
            if unit.is_empty() { 0.01 } else { 0.1 },
            &format,
            None,
            None,
        )
    })
    .then_some(values)
}

fn euler_degrees(quaternion: glam::Quat) -> [f32; 3] {
    let (x, y, z) = normalized_quaternion(quaternion).to_euler(glam::EulerRot::XYZ);

    [x, y, z].map(f32::to_degrees)
}

fn quaternion_from_degrees(angles: [f32; 3]) -> glam::Quat {
    let [x, y, z] = angles.map(f32::to_radians);

    normalized_quaternion(glam::Quat::from_euler(glam::EulerRot::XYZ, x, y, z))
}

#[cfg(test)]
mod tests {
    use super::{RotationEdit, State, edit_value, euler_degrees, quaternion_from_degrees};
    use crate::core::TrackValue;

    #[test]
    fn compound_fields_fit_a_narrow_inspector_and_keep_rotation_on_mode_change() {
        let _context_lock = crate::ui::IMGUI_TEST_LOCK.lock().unwrap();
        let mut context = dear_imgui_rs::Context::create();

        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([320.0, 480.0]);
        context.io_mut().set_delta_time(1.0 / 60.0);

        let mut state = State::default();
        let mut vector = TrackValue::Vector2(glam::Vec2::new(10.0, 20.0));
        let rotation = quaternion_from_degrees([30.0, 40.0, 50.0]);
        let mut quaternion = TrackValue::Quaternion(rotation);

        for frame in 0..2 {
            let ui = context.frame();

            ui.window("Inspector layout test")
                .position([0.0, 0.0], dear_imgui_rs::Condition::Always)
                .size([220.0, 400.0], dear_imgui_rs::Condition::Always)
                .build(|| {
                    let width = ui.content_region_avail_width();

                    {
                        let _id = ui.push_id("vector");

                        assert!(
                            !edit_value(
                                ui,
                                &mut state,
                                "Position with a name too long for this narrow inspector",
                                &mut vector,
                                None,
                                Some(&TrackValue::Vector2(glam::Vec2::ZERO))
                            )
                            .changed
                        );

                        if frame == 1 {
                            let size = ui.item_rect_size();

                            assert!(size[1] >= ui.frame_height() * 2.0);
                            assert!(size[1] < ui.frame_height() * 3.0);
                            assert!(size[0] <= width);

                            let _id = ui.push_id("without_reset");

                            assert!(
                                !edit_value(ui, &mut state, "Position", &mut vector, None, None)
                                    .changed
                            );
                            assert_eq!(ui.item_rect_size(), size);
                        }
                    }

                    let _id = ui.push_id("rotation");

                    assert!(
                        !edit_value(ui, &mut state, "Rotation", &mut quaternion, None, None)
                            .changed
                    );

                    if frame == 1 {
                        assert!(ui.item_rect_size()[1] >= ui.frame_height() * 4.0);
                    }
                });

            context.end_frame();

            for rotation in state.rotations.values_mut() {
                rotation.mode = 1;
            }
        }

        assert_eq!(vector, TrackValue::Vector2(glam::Vec2::new(10.0, 20.0)));
        assert_eq!(quaternion, TrackValue::Quaternion(rotation));
    }

    #[test]
    fn euler_edits_preserve_rotation_and_sync_external_changes() {
        let original = quaternion_from_degrees([25.0, -40.0, 110.0]);
        let restored = quaternion_from_degrees(euler_degrees(original));

        assert!(original.dot(restored).abs() > 1.0 - 1e-6);
        assert!((original.length() - 1.0).abs() < 1e-6);
        assert!(quaternion_from_degrees([0.0, 90.0, 0.0]).abs_diff_eq(
            glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            1e-6
        ));

        let mut edit = RotationEdit::new(original);

        edit.euler = [385.0, -40.0, 110.0];

        edit.sync(original);

        assert_eq!(edit.euler[0], 385.0);

        edit.mode = 1;

        let external = glam::Quat::from_rotation_x(0.5);

        edit.sync(external);

        assert_eq!(edit.mode, 1);
        assert!(external.dot(quaternion_from_degrees(edit.euler)).abs() > 1.0 - 1e-6);
    }
}
