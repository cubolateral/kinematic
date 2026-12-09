use crate::{
    core::trajectory::{ScheduledTrajectory, Vertex},
    editor::Editor,
};
use dear_imgui_rs::{DrawListMut, Key, MouseButton, MouseCursor, StyleColor, Ui};
use glam::{Mat2, Vec2};

const POINT_HIT: f32 = 9.0;
const CURVE_HIT: f32 = 7.0;

#[derive(Clone, Copy)]
enum Target {
    Vertex(usize),
    Handle(usize, bool),
    Segment(usize, f32),
}

enum Gesture {
    Drag {
        target: Target,
        previous: Vec2,
        moved: bool,
    },
    Place {
        screen: Vec2,
    },
}

pub(super) struct Edit {
    pub scene: usize,
    pub id: String,
    selected: Option<usize>,
    gesture: Option<Gesture>,
    vertices: Vec<Vertex>,
}

impl Edit {
    pub fn new(scene: usize, entry: &ScheduledTrajectory) -> Self {
        Self {
            scene,
            id: entry.id.clone(),
            selected: None,
            gesture: None,
            vertices: entry.curve.vertices.clone(),
        }
    }

    pub fn draw(
        &mut self,
        editor: &mut Editor,
        ui: &Ui,
        min: [f32; 2],
        size: [f32; 2],
        image: [f32; 2],
        keyboard: bool,
    ) -> bool {
        if editor.active_scene_index() != self.scene || (keyboard && ui.is_key_pressed(Key::Escape))
        {
            return false;
        }
        let Some(entry) = editor
            .trajectories(self.scene)
            .iter()
            .find(|entry| entry.id == self.id)
        else {
            return false;
        };
        let fixed = entry.fixed;
        if self.gesture.is_none() {
            let vertices = editor
                .trajectory_draft(self.scene, &self.id)
                .unwrap_or(&entry.curve.vertices);
            if self.vertices != vertices {
                self.vertices.clear();
                self.vertices.extend_from_slice(vertices);
            }
            self.selected = self.selected.filter(|i| *i < self.vertices.len());
        }

        let (pan, zoom, rotation) = editor.editor_2d_view();
        let size = Vec2::from(size).max(Vec2::ONE);
        let display = (size.x / image[0]).min(size.y / image[1]);
        let center = Vec2::from(min) + size * 0.5 + Vec2::from(pan) * display;
        let matrix = Mat2::from_angle(rotation) * (display * zoom);
        let screen = |point: Vec2| center + matrix * point;
        let mouse = Vec2::from(ui.io().mouse_pos());
        let left = MouseButton::Left;
        let max = (Vec2::from(min) + size).to_array();
        let hovered = ui.is_mouse_pos_valid()
            && ui.is_window_hovered()
            && ui.is_mouse_hovering_rect(min, max)
            && !ui.is_mouse_down(MouseButton::Middle)
            && !kinematic_ui::canvas::tools_contains(ui, min);
        let cursor = matrix.inverse() * (mouse - center);
        let hit = if hovered && self.gesture.is_none() {
            self.hit(mouse, &screen)
        } else {
            None
        };

        let mut save = false;
        if !editor.is_exporting() && hovered && self.gesture.is_none() {
            let delete = if ui.is_mouse_clicked(MouseButton::Right) {
                match hit {
                    Some(Target::Vertex(i)) => Some(i),
                    _ => None,
                }
            } else if keyboard && ui.is_key_pressed(Key::Delete) {
                self.selected
            } else {
                None
            };
            if let Some(i) = delete
                && !(fixed && i == 0)
            {
                self.vertices.remove(i);
                self.selected = None;
                save = true;
            } else if ui.is_mouse_clicked(left) {
                match hit {
                    Some(Target::Segment(i, t)) if ui.is_mouse_double_clicked(left) => {
                        split(&mut self.vertices, i, t);
                        self.selected = Some(i + 1);
                        save = true;
                    }
                    Some(target) => {
                        self.selected = match target {
                            Target::Vertex(i) | Target::Handle(i, _) => Some(i),
                            Target::Segment(..) => None,
                        };
                        if !(fixed && matches!(target, Target::Vertex(0))) {
                            self.gesture = Some(Gesture::Drag {
                                target,
                                previous: cursor,
                                moved: false,
                            });
                        }
                    }
                    None => self.gesture = Some(Gesture::Place { screen: mouse }),
                }
            }
        }

        if let Some(gesture) = self.gesture.take() {
            match gesture {
                Gesture::Drag {
                    target,
                    mut previous,
                    mut moved,
                } => {
                    if ui.is_mouse_pos_valid()
                        && !editor.is_exporting()
                        && (ui.is_mouse_down(left) || ui.is_mouse_released(left))
                    {
                        let delta = cursor - previous;
                        if delta.is_finite() && delta != Vec2::ZERO {
                            self.move_target(target, delta, ui.io().key_alt());
                            previous = cursor;
                            moved = true;
                        }
                    }
                    if ui.is_mouse_down(left) && !editor.is_exporting() {
                        self.gesture = Some(Gesture::Drag {
                            target,
                            previous,
                            moved,
                        });
                    } else {
                        save |= moved && !editor.is_exporting();
                    }
                }
                Gesture::Place { screen: pressed } => {
                    if !editor.is_exporting() && hovered && mouse.distance(pressed) <= 4.0 {
                        if ui.is_mouse_released(left) {
                            let (previous, vertex) =
                                extension(self.vertices.last().copied(), cursor);
                            if let Some(last) = self.vertices.last_mut() {
                                *last = previous;
                            }
                            self.vertices.push(vertex);
                            self.selected = Some(self.vertices.len() - 1);
                            save = true;
                        } else if ui.is_mouse_down(left) {
                            self.gesture = Some(Gesture::Place { screen: pressed });
                        }
                    }
                }
            }
        }
        if save {
            editor.set_trajectory(self.scene, &self.id, self.vertices.clone());
        }

        let target = match self.gesture {
            Some(Gesture::Drag { target, .. }) => Some(target),
            _ if !save => hit,
            _ => None,
        };
        let placing = hovered && target.is_none() && !editor.is_exporting() && !save;
        let draw = ui.get_window_draw_list();
        let _clip = draw.push_clip_rect(min, max, true);
        self.paint(ui, &draw, &screen, target, fixed, placing.then_some(cursor));

        if hovered || self.gesture.is_some() {
            match target {
                Some(Target::Vertex(0)) if fixed => {
                    ui.set_mouse_cursor(Some(MouseCursor::NotAllowed));
                    ui.tooltip_text("Start fixed by Lua");
                }
                Some(Target::Segment(..)) => ui.set_mouse_cursor(Some(MouseCursor::Hand)),
                Some(_) => ui.set_mouse_cursor(Some(MouseCursor::ResizeAll)),
                None => (),
            }
        }

        let hint = match (target, self.vertices.len()) {
            (Some(Target::Vertex(0)), _) if fixed => "Start fixed by Lua",
            (Some(Target::Vertex(_)), _) => "Drag to move · Right-click to delete",
            (Some(Target::Handle(..)), _) => "Drag to adjust · Alt to unlink",
            (Some(Target::Segment(..)), _) => "Drag to bend · Double-click to insert",
            (_, 0) => "Click to place the start",
            (_, 1) => "Click to place the destination",
            _ => "Click to extend · Esc to close",
        };
        draw.add_text(
            [min[0] + 8.0, max[1] - ui.text_line_height() - 8.0],
            ui.get_color_u32(StyleColor::Text),
            format!("{}  ·  {hint}", self.id),
        );
        true
    }

    fn handles(
        &self,
        screen: &impl Fn(Vec2) -> Vec2,
    ) -> impl Iterator<Item = (usize, bool, Vec2, Vec2)> {
        self.selected.into_iter().flat_map(move |i| {
            let vertex = self.vertices[i];
            let anchor = screen(vertex.point);
            [false, true].into_iter().filter_map(move |outgoing| {
                let neighbor = if outgoing {
                    self.vertices.get(i + 1)
                } else {
                    i.checked_sub(1).and_then(|j| self.vertices.get(j))
                }?;
                let offset = if outgoing {
                    vertex.outgoing
                } else {
                    vertex.incoming
                };
                let handle = screen(vertex.point + offset);
                let delta = handle - anchor;
                let direction = delta
                    .try_normalize()
                    .or_else(|| (screen(neighbor.point) - anchor).try_normalize())
                    .unwrap_or(if outgoing { Vec2::X } else { -Vec2::X });
                Some((
                    i,
                    outgoing,
                    anchor,
                    anchor + direction * delta.length().max(17.0),
                ))
            })
        })
    }

    fn hit(&self, mouse: Vec2, screen: &impl Fn(Vec2) -> Vec2) -> Option<Target> {
        let points = self
            .vertices
            .iter()
            .enumerate()
            .map(|(i, v)| (Target::Vertex(i), screen(v.point)))
            .chain(
                self.handles(screen)
                    .map(|(i, out, _, point)| (Target::Handle(i, out), point)),
            );
        if let Some((target, _)) = points
            .map(|(target, point)| (target, mouse.distance_squared(point)))
            .filter(|(_, distance)| *distance <= POINT_HIT * POINT_HIT)
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            return Some(target);
        }

        let mut best = CURVE_HIT * CURVE_HIT;
        let mut target = None;
        for (i, pair) in self.vertices.windows(2).enumerate() {
            let [a, b, c, d] = pair[0].controls(pair[1]).map(screen);
            let padding = Vec2::splat(CURVE_HIT);
            if !mouse.cmpge(a.min(b).min(c).min(d) - padding).all()
                || !mouse.cmple(a.max(b).max(c).max(d) + padding).all()
            {
                continue;
            }
            let mut previous = a;
            const STEPS: usize = 48;
            for step in 1..=STEPS {
                let next = screen(pair[0].segment(pair[1], step as f32 / STEPS as f32));
                let delta = next - previous;
                let fraction = ((mouse - previous).dot(delta) / delta.length_squared().max(0.0001))
                    .clamp(0.0, 1.0);
                let distance = mouse.distance_squared(previous + delta * fraction);
                if distance < best {
                    best = distance;
                    target = Some(Target::Segment(
                        i,
                        ((step - 1) as f32 + fraction) / STEPS as f32,
                    ));
                }
                previous = next;
            }
        }
        target
    }

    fn paint(
        &self,
        ui: &Ui,
        draw: &DrawListMut<'_>,
        screen: &impl Fn(Vec2) -> Vec2,
        target: Option<Target>,
        fixed: bool,
        placement: Option<Vec2>,
    ) {
        let accent = ui.style_color(StyleColor::CheckMark);
        let halo = [accent[0], accent[1], accent[2], 0.30];
        let ghost = [accent[0], accent[1], accent[2], 0.55];
        let foreground = ui.get_color_u32(StyleColor::Text);
        let outline = ui.get_color_u32(StyleColor::WindowBg);

        for (i, pair) in self.vertices.windows(2).enumerate() {
            let [a, b, c, d] = pair[0].controls(pair[1]).map(|p| screen(p).to_array());
            let active = matches!(target,Some(Target::Segment(j,_)) if i==j);
            if active {
                draw.add_bezier_curve(a, b, c, d, halo)
                    .thickness(9.0)
                    .build();
            }
            draw.add_bezier_curve(a, b, c, d, outline)
                .thickness(if active { 5.0 } else { 4.0 })
                .build();
            draw.add_bezier_curve(a, b, c, d, accent)
                .thickness(if active { 3.0 } else { 2.0 })
                .build();
        }

        if let Some(point) = placement.filter(|point| point.is_finite()) {
            let last = self.vertices.last().copied();
            if last.is_some() {
                let (last, vertex) = extension(last, point);
                let [a, b, c, d] = last.controls(vertex).map(|p| screen(p).to_array());
                draw.add_bezier_curve(a, b, c, d, ghost)
                    .thickness(1.5)
                    .build();
            }
            let point = screen(point);
            draw.add_circle(point.to_array(), 6.0, ghost).build();
            for axis in [Vec2::X, Vec2::Y] {
                draw.add_line(
                    (point - axis * 2.5).to_array(),
                    (point + axis * 2.5).to_array(),
                    ghost,
                )
                .build();
            }
        }

        for (index, outgoing, anchor, point) in self.handles(screen) {
            let active = matches!(target,Some(Target::Handle(i,out)) if i==index && out==outgoing);
            let point = point.to_array();
            draw.add_line(anchor.to_array(), point, outline)
                .thickness(3.0)
                .build();
            draw.add_line(
                anchor.to_array(),
                point,
                if active {
                    ui.get_color_u32(StyleColor::CheckMark)
                } else {
                    foreground
                },
            )
            .build();
            if active {
                draw.add_circle(point, 9.0, halo).filled(true).build();
            }
            draw.add_circle(point, if active { 6.0 } else { 4.5 }, outline)
                .filled(true)
                .build();
            draw.add_circle(point, if active { 4.5 } else { 3.0 }, foreground)
                .filled(true)
                .build();
        }

        for (i, vertex) in self.vertices.iter().enumerate() {
            let point = screen(vertex.point);
            let active = matches!(target,Some(Target::Vertex(j)) if i==j);
            if active {
                draw.add_circle(point.to_array(), 10.0, halo)
                    .filled(true)
                    .build();
            }
            let radius = if active { 5.5 } else { 4.5 };
            if i == 0 && fixed {
                draw.add_rect(
                    (point - radius - 1.0).to_array(),
                    (point + radius + 1.0).to_array(),
                    outline,
                )
                .filled(true)
                .build();
                draw.add_rect(
                    (point - radius).to_array(),
                    (point + radius).to_array(),
                    accent,
                )
                .filled(true)
                .build();
            } else {
                draw.add_circle(point.to_array(), radius + 1.25, outline)
                    .filled(true)
                    .build();
                draw.add_circle(point.to_array(), radius, accent)
                    .filled(true)
                    .build();
            }
            if self.selected == Some(i) {
                draw.add_circle(point.to_array(), radius + 2.2, foreground)
                    .build();
            }
        }
    }

    fn move_target(&mut self, target: Target, delta: Vec2, independent: bool) {
        match target {
            Target::Vertex(i) => self.vertices[i].point += delta,
            Target::Segment(i, t) => {
                let delta = delta / (3.0 * t * (1.0 - t)).max(0.001);
                self.vertices[i].outgoing += delta;
                self.vertices[i + 1].incoming += delta;
            }
            Target::Handle(i, out) => {
                let vertex = &mut self.vertices[i];
                let (handle, opposite) = if out {
                    (&mut vertex.outgoing, &mut vertex.incoming)
                } else {
                    (&mut vertex.incoming, &mut vertex.outgoing)
                };
                *handle += delta;
                if !independent {
                    *opposite = -handle.normalize_or_zero() * opposite.length();
                }
            }
        }
    }
}

fn extension(last: Option<Vertex>, point: Vec2) -> (Vertex, Vertex) {
    let mut vertex = Vertex::at(point);
    let Some(mut last) = last else {
        return (vertex, vertex);
    };
    let straight = (point - last.point) / 3.0;
    if last.outgoing == Vec2::ZERO {
        last.outgoing = straight;
    }
    vertex.incoming = -straight;
    (last, vertex)
}

fn split(vertices: &mut Vec<Vertex>, i: usize, t: f32) {
    let [a, b, c, d] = vertices[i].controls(vertices[i + 1]);
    let ab = a.lerp(b, t);
    let bc = b.lerp(c, t);
    let cd = c.lerp(d, t);
    let left = ab.lerp(bc, t);
    let right = bc.lerp(cd, t);
    let point = left.lerp(right, t);
    vertices[i].outgoing = ab - a;
    vertices[i + 1].incoming = cd - d;
    vertices.insert(
        i + 1,
        Vertex {
            point,
            incoming: left - point,
            outgoing: right - point,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{Edit, Target, Vertex, extension};
    use glam::Vec2;

    #[test]
    fn short_handles_remain_reachable_without_stealing_the_vertex() {
        let edit = Edit {
            scene: 0,
            id: "test".into(),
            selected: Some(0),
            gesture: None,
            vertices: vec![Vertex::at(Vec2::ZERO), Vertex::at(Vec2::new(100.0, 0.0))],
        };
        let screen = |point| point;
        let handle = edit.handles(&screen).next().unwrap().3;

        assert!(matches!(
            edit.hit(Vec2::ZERO, &screen),
            Some(Target::Vertex(0))
        ));
        assert!(matches!(
            edit.hit(handle, &screen),
            Some(Target::Handle(0, true))
        ));
        assert!(matches!(
            edit.hit(Vec2::new(50.0, 2.0), &screen),
            Some(Target::Segment(0, _))
        ));
    }

    #[test]
    fn previewing_an_extension_preserves_the_existing_handles() {
        let last = Vertex {
            point: Vec2::new(10.0, 5.0),
            incoming: Vec2::new(-4.0, 2.0),
            outgoing: Vec2::new(1.0, -4.0),
        };
        let destination = Vec2::new(16.0, 11.0);
        let (previous, added) = extension(Some(last), destination);

        assert_eq!(previous, last);
        assert_eq!(added.point, destination);
        assert_eq!(added.incoming, Vec2::splat(-2.0));
    }
}
