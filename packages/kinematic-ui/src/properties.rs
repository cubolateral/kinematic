use crate::{controls, icons, widgets::text_size};

#[derive(Default)]
pub struct Edit {
    pub changed: bool,
    pub reset: bool,
    pub committed: bool,
}

pub fn row(
    ui: &dear_imgui_rs::Ui,
    name: &str,
    show_reset: bool,
    input: impl FnOnce() -> bool,
) -> Edit {
    layout(
        ui,
        name,
        || {
            label(ui, name, show_reset);
            show_reset && reset_button(ui)
        },
        || {
            let _width = ui.push_item_width(-1.0);
            let (changed, committed) = ui.group(|| (input(), ui.is_item_deactivated_after_edit()));

            (changed, committed)
        },
    )
    .map_or_else(Edit::default, |(reset, (changed, committed))| Edit {
        changed,
        reset,
        committed: committed || reset,
    })
}

fn layout<L, R>(
    ui: &dear_imgui_rs::Ui,
    name: &str,
    left: impl FnOnce() -> L,
    right: impl FnOnce() -> R,
) -> Option<(L, R)> {
    let _id = ui.push_id(name);
    let width = ui.content_region_avail_width().max(1.0);

    ui.group(|| {
        let Some(_table) = ui.begin_table_with_sizing(
            "##property",
            2,
            dear_imgui_rs::TableOptions::new()
                .flags(dear_imgui_rs::TableFlags::NO_SAVED_SETTINGS)
                .sizing_policy(dear_imgui_rs::TableSizingPolicy::StretchProp),
            [width, 0.0],
            0.0,
        ) else {
            return None;
        };

        ui.table_setup_column_stretch_weight("Name", dear_imgui_rs::TableColumnFlags::empty(), 0.4);
        ui.table_setup_column_stretch_weight(
            "Value",
            dear_imgui_rs::TableColumnFlags::empty(),
            0.6,
        );
        ui.table_next_column();

        let left = left();
        ui.table_next_column();

        Some((left, right()))
    })
}

fn label(ui: &dear_imgui_rs::Ui, name: &str, reserve_reset: bool) {
    let position = ui.cursor_screen_pos();
    let name_width = ui.content_region_avail_width();
    let reset_width = if reserve_reset {
        ui.frame_height() + 4.0
    } else {
        0.0
    };
    let text_width = (name_width - reset_width).max(0.0);

    {
        let draw = ui.get_window_draw_list();
        let _clip = draw.push_clip_rect(
            position,
            [position[0] + text_width, position[1] + ui.frame_height()],
            true,
        );

        draw.add_text(
            [
                position[0],
                position[1] + (ui.frame_height() - text_size(ui, name)[1]) * 0.5,
            ],
            ui.get_color_u32(dear_imgui_rs::StyleColor::Text),
            name,
        );
    }

    ui.dummy([text_width, ui.frame_height()]);
}

fn reset_button(ui: &dear_imgui_rs::Ui) -> bool {
    let y = ui.item_rect_min()[1];
    ui.same_line_with_spacing(0.0, 0.0);
    let x = ui.cursor_screen_pos()[0];
    ui.set_cursor_screen_pos([
        x + (ui.content_region_avail_width() - ui.frame_height()).max(0.0),
        y,
    ]);
    let reset = controls::text_button(ui, icons::RESET, [ui.frame_height(); 2]);

    if ui.is_item_hovered() {
        crate::widgets::tooltip(ui, "Reset to the default value");
    }

    reset
}

pub fn field<T: PartialEq>(
    ui: &dear_imgui_rs::Ui,
    name: &str,
    value: &mut T,
    default: T,
    input: impl FnOnce(&mut T) -> bool,
) -> bool {
    let edit = row(ui, name, *value != default, || input(value));

    if edit.reset {
        *value = default;
    }

    edit.changed || edit.reset
}

pub fn components<T, const N: usize>(
    ui: &dear_imgui_rs::Ui,
    values: &mut [T; N],
    names: [&str; N],
    mut input: impl FnMut(&str, &mut T) -> bool,
) -> bool {
    let mut changed = false;

    for (value, name) in values.iter_mut().zip(names) {
        let _id = ui.push_id(name);

        ui.align_text_to_frame_padding();

        let color = component_color(ui, name);

        ui.text_colored(color, name);
        ui.same_line_with_spacing(0.0, 6.0);
        ui.set_next_item_width(ui.content_region_avail_width().max(1.0));

        changed |= input(name, value);
    }

    changed
}

fn component_color(ui: &dear_imgui_rs::Ui, name: &str) -> [f32; 4] {
    match name {
        "x" | "a" => [0.9, 0.45, 0.3, 1.0],
        "y" | "b" => [0.45, 0.8, 0.4, 1.0],
        "z" | "c" => [0.4, 0.65, 0.95, 1.0],
        "w" | "d" => [0.8, 0.65, 0.9, 1.0],
        _ => ui.style_color(dear_imgui_rs::StyleColor::Text),
    }
}

pub fn compound<const N: usize>(
    ui: &dear_imgui_rs::Ui,
    name: &str,
    values: &mut [f32; N],
    names: [&str; N],
    original: Option<[f32; N]>,
    mut input: impl FnMut(&str, &mut f32) -> bool,
) -> bool {
    use dear_imgui_rs::{StyleColor, StyleVar};

    let edited = std::array::from_fn::<_, N, _>(|i| {
        original.is_some_and(|original| values[i] != original[i])
    });
    let style = ui.clone_style();
    let channel_spacing = [style.item_spacing()[0], 0.0];
    let Some((resets, changed)) = layout(
        ui,
        name,
        || {
            let _spacing = ui.push_style_var(StyleVar::ItemSpacing(channel_spacing));

            std::array::from_fn::<_, N, _>(|i| {
                let _id = ui.push_id(names[i]);
                label(ui, if i == 0 { name } else { "" }, edited[i]);

                edited[i] && reset_button(ui)
            })
        },
        || {
            let _spacing = ui.push_style_var(StyleVar::ItemSpacing(channel_spacing));
            let origin = ui.cursor_screen_pos();
            let width = ui.content_region_avail_width().max(1.0);
            let height = ui.frame_height();

            ui.get_window_draw_list()
                .add_rect(
                    origin,
                    [origin[0] + width, origin[1] + height * N as f32],
                    ui.get_color_u32(StyleColor::FrameBg),
                )
                .rounding(style.frame_rounding())
                .filled(true)
                .build();

            let _background = ui.push_style_color(StyleColor::FrameBg, [0.0; 4]);
            let padding = style.frame_padding();
            let label_width = names
                .iter()
                .map(|name| text_size(ui, name)[0])
                .fold(0.0, f32::max);
            let label_inset = padding[0] + style.item_inner_spacing()[0];
            let offset = (label_inset + label_width + padding[0]).min(width * 0.25);
            let mut changed = false;

            for (value, name) in values.iter_mut().zip(names) {
                let _id = ui.push_id(name);
                let position = ui.cursor_screen_pos();
                ui.set_cursor_pos_x(ui.cursor_pos_x() + offset);
                ui.set_next_item_width((width - 2.0 * offset).max(1.0));
                changed |= input(name, value);

                let draw = ui.get_window_draw_list();
                let _clip = draw.push_clip_rect(
                    position,
                    [position[0] + offset, position[1] + height],
                    true,
                );
                draw.add_text(
                    [position[0] + label_inset, position[1] + padding[1]],
                    ui.get_color_u32_from_rgba(component_color(ui, name)),
                    name,
                );
            }

            changed
        },
    ) else {
        return false;
    };

    if let Some(original) = original {
        for (i, reset) in resets.into_iter().enumerate() {
            if reset {
                values[i] = original[i];
            }
        }
    }

    changed || resets.into_iter().any(|reset| reset)
}

pub fn read_only(ui: &dear_imgui_rs::Ui, name: &str, value: &str) {
    row(ui, name, false, || {
        ui.text_disabled(value);

        false
    });
}

pub fn section(ui: &dear_imgui_rs::Ui, title: &str) {
    ui.spacing();
    crate::widgets::muted(ui, title);
    ui.spacing();
}

pub fn slider(
    ui: &dear_imgui_rs::Ui,
    name: &str,
    value: &mut f32,
    default: f32,
    range: std::ops::RangeInclusive<f32>,
) -> Edit {
    let mut edit = row(ui, name, *value != default, || {
        controls::slider(ui, "##value", value, range, "%.3f")
    });

    if edit.reset {
        *value = default;

        edit.changed = true;
    }

    edit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compound_reset_restores_only_the_clicked_channel() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = dear_imgui_rs::Context::create();
        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([640.0, 480.0]);

        let mut values = [10.0, 20.0];
        let mut reset = [0.0; 2];

        for frame in 0..5 {
            if frame >= 2 {
                context.io_mut().add_mouse_pos_event(reset);
            }
            if frame >= 3 {
                context
                    .io_mut()
                    .add_mouse_button_event(dear_imgui_rs::MouseButton::Left, frame == 3);
            }

            let ui = context.frame();
            ui.window("Compound reset test")
                .position([0.0, 0.0], dear_imgui_rs::Condition::Always)
                .size([360.0, 200.0], dear_imgui_rs::Condition::Always)
                .build(|| {
                    compound(
                        ui,
                        "Position",
                        &mut values,
                        ["x", "y"],
                        Some([1.0, 2.0]),
                        |name, _| {
                            let height = ui.frame_height();
                            if name == "y" {
                                let position = ui.cursor_screen_pos();
                                let style = ui.clone_style();
                                let label_width = text_size(ui, "x")[0].max(text_size(ui, "y")[0]);
                                reset = [
                                    position[0]
                                        - label_width
                                        - 2.0
                                            * (style.frame_padding()[0] + style.cell_padding()[0])
                                        - style.item_inner_spacing()[0]
                                        - height * 0.5,
                                    position[1] + height * 0.5,
                                ];
                            }
                            ui.dummy([1.0, height]);
                            false
                        },
                    );
                });
            context.end_frame();
        }

        assert_eq!(values, [10.0, 2.0]);
    }

    #[test]
    fn property_sliders_commit_on_release() {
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

        let mut value = 0.2;
        let mut rect = [[0.0; 2]; 2];
        let mut changed_while_dragging = false;
        let mut committed = false;

        for frame in 0..7 {
            if frame >= 2 {
                let [min, max] = rect;
                let ratio = if frame >= 4 { 0.7 } else { 0.4 };

                context.io_mut().add_mouse_pos_event([
                    min[0] + (max[0] - min[0]) * ratio,
                    (min[1] + max[1]) * 0.5,
                ]);
            }

            if frame == 3 || frame == 5 {
                context
                    .io_mut()
                    .add_mouse_button_event(dear_imgui_rs::MouseButton::Left, frame == 3);
            }

            let ui = context.frame();

            ui.window("Slider commit test")
                .position([0.0; 2], dear_imgui_rs::Condition::Always)
                .size([520.0, 300.0], dear_imgui_rs::Condition::Always)
                .build(|| {
                    let edit = row(ui, "Volume", false, || {
                        let changed = ui.slider("##value", 0.0, 1.0, &mut value);

                        rect = [ui.item_rect_min(), ui.item_rect_max()];

                        changed
                    });

                    if frame == 3 || frame == 4 {
                        changed_while_dragging |= edit.changed;

                        assert!(!edit.committed);
                    }

                    if frame == 5 {
                        committed = edit.committed;
                    }
                });

            context.end_frame();
        }

        assert!(changed_while_dragging);
        assert!(committed);
    }

    #[test]
    fn reset_restores_the_default_and_disappears() {
        let _context_lock = crate::TEST_LOCK.lock().unwrap();
        let mut context = dear_imgui_rs::Context::create();

        context.set_ini_filename(None::<&str>).unwrap();
        context
            .font_atlas()
            .try_claim_legacy_renderer()
            .unwrap()
            .build();
        context.io_mut().set_display_size([640.0, 480.0]);
        context.io_mut().set_delta_time(1.0 / 60.0);

        let default = [1280, 720];
        let mut value = [1920, 1080];
        let mut reset_position = [0.0; 2];

        for frame in 0..6 {
            if frame >= 2 {
                context.io_mut().add_mouse_pos_event(reset_position);
            }

            if frame == 3 || frame == 4 {
                context
                    .io_mut()
                    .add_mouse_button_event(dear_imgui_rs::MouseButton::Left, frame == 3);
            }

            let ui = context.frame();

            ui.window("Property reset test")
                .position([0.0, 0.0], dear_imgui_rs::Condition::Always)
                .size([520.0, 300.0], dear_imgui_rs::Condition::Always)
                .build(|| {
                    let changed = field(ui, "Resolution", &mut value, default, |value| {
                        let has_reset = ui.item_id() == ui.get_id(icons::RESET);

                        assert_eq!(has_reset, frame < 5);

                        if has_reset {
                            let (min, max) = ui.item_rect();

                            reset_position = [(min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5];
                        }

                        components(ui, value, ["Width", "Height"], |_, value| {
                            ui.input_scalar("##value", value).build()
                        })
                    });

                    assert_eq!(changed, frame == 4);

                    let mut enabled = true;

                    assert!(!field(ui, "Enabled", &mut enabled, true, |value| {
                        assert_ne!(ui.item_id(), ui.get_id(icons::RESET));

                        ui.checkbox("##value", value)
                    }));
                });

            context.end_frame();
        }

        assert_eq!(value, default);
    }
}
