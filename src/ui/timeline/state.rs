use super::metrics::DRAG_DIRECTION_THRESHOLD;

const SCRUBBER_PAN_VIEWS_PER_SECOND: f32 = 0.75;
const SCRUBBER_PAN_MAX_FRAME_TIME: f32 = 0.05;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Interaction {
    #[default]
    None,

    Scrubber,
    Pending,
    Zoom,
    Pan,
    Event,
    Audio,
}

#[derive(Clone, Copy)]
pub(super) struct EventDrag {
    pub scene: usize,
    pub event: usize,
    pub file_event: usize,
    pub duration: f32,
    grab_offset: f32,
}

#[derive(Default)]
pub(in crate::ui) struct State {
    duration: f32,
    view_start: f32,
    view_end: f32,
    view_focus: Option<usize>,
    saved_views: std::collections::HashMap<Option<usize>, (f32, f32)>,
    pub(super) interaction: Interaction,
    pub(super) last_marker_click: Option<usize>,
    pressed_scene: Option<usize>,
    event_drag: Option<EventDrag>,
    pub(super) waveforms: std::collections::HashMap<usize, super::waveform::Waveform>,
    pub(super) audio_collapsed: bool,
    pub(super) right_dragged: bool,
    pub(super) audio_hovered: bool,
    #[cfg(test)]
    pub(super) audio_clip_rect: Option<[[f32; 2]; 2]>,
    pub(super) audio_drag: Option<super::audio::ClipDrag>,
}

impl State {
    pub fn sync_focus(&mut self, focus: Option<usize>, duration: f32) {
        if self.view_focus != focus {
            if self.duration > 0.0 {
                self.saved_views
                    .insert(self.view_focus, (self.view_start, self.view_end));
            }

            self.view_focus = focus;
            self.duration = 0.0;
            self.last_marker_click = None;

            self.sync_duration(duration);

            if let Some(&(start, end)) = self.saved_views.get(&focus) {
                self.set_view(start, end);
            }
        } else {
            self.sync_duration(duration);
        }
    }

    pub fn sync_duration(&mut self, duration: f32) {
        if self.duration == duration {
            return;
        }

        let old_duration = self.duration;
        let old_span = self.view_end - self.view_start;

        self.duration = duration.max(0.0);

        if old_span <= 0.0 || old_span >= old_duration {
            self.view_start = 0.0;
            self.view_end = self.duration;

            return;
        }

        // Keep the absolute timeline range so changing an event does not unexpectedly
        // change the ruler scale or the user's current pan.
        let span = old_span.min(self.duration);

        self.view_start = self.view_start.clamp(0.0, self.duration - span);
        self.view_end = self.view_start + span;
    }

    pub fn view_range(&self) -> (f32, f32) {
        (self.view_start, self.view_end)
    }

    pub fn press(&mut self, timeline_hovered: bool, right_pressed: bool) {
        self.interaction = if timeline_hovered {
            if right_pressed {
                Interaction::Scrubber
            } else {
                Interaction::Pending
            }
        } else {
            Interaction::None
        };
    }

    pub fn resolve_drag(&mut self, delta: [f32; 2]) {
        if self.interaction != Interaction::Pending {
            return;
        }

        let horizontal = delta[0].abs();
        let vertical = delta[1].abs();

        if horizontal.max(vertical) >= DRAG_DIRECTION_THRESHOLD {
            self.interaction = if vertical > horizontal {
                Interaction::Zoom
            } else {
                Interaction::Pan
            };
        }
    }

    pub fn zoom(&mut self, delta_y: f32, anchor: f32) {
        if self.duration <= 0.0 || delta_y == 0.0 {
            return;
        }

        let old_span = (self.view_end - self.view_start).max(f32::EPSILON);
        let min_span = (self.duration * 0.01).max(0.05).min(self.duration);
        let new_span = (old_span * (delta_y * 0.01).exp()).clamp(min_span, self.duration);
        let anchor = anchor.clamp(0.0, 1.0);
        let anchor_time = self.view_start + old_span * anchor;
        let new_start = anchor_time - new_span * anchor;

        self.set_view(new_start, new_start + new_span);
    }

    pub fn pan(&mut self, delta_x: f32, width: f32) {
        if self.duration <= 0.0 || width <= 0.0 {
            return;
        }

        let span = self.view_end - self.view_start;

        self.set_view(
            self.view_start - delta_x / width * span,
            self.view_end - delta_x / width * span,
        );
    }

    pub(super) fn pan_at_scrubber_edge(&mut self, x: f32, width: f32, dt: f32) {
        let direction = if x <= 0.0 {
            1.0
        } else if x >= width {
            -1.0
        } else {
            return;
        };
        let step = width * SCRUBBER_PAN_VIEWS_PER_SECOND * dt.min(SCRUBBER_PAN_MAX_FRAME_TIME);

        self.pan(direction * step, width);
    }

    pub(super) fn press_scene(&mut self, scene: usize) {
        self.pressed_scene = (self.view_focus != Some(scene)).then_some(scene);
    }

    pub(super) fn release_scene(
        &mut self,
        scene: Option<usize>,
        drag_delta: [f32; 2],
    ) -> Option<usize> {
        let pressed = self.pressed_scene.take()?;
        let moved = drag_delta[0].abs().max(drag_delta[1].abs()) >= DRAG_DIRECTION_THRESHOLD;

        (!moved
            && matches!(self.interaction, Interaction::None | Interaction::Pending)
            && scene == Some(pressed))
        .then_some(pressed)
    }

    pub(super) fn begin_event_drag(
        &mut self,
        scene: usize,
        event: usize,
        file_event: usize,
        duration: f32,
        mouse_duration: f32,
    ) {
        self.event_drag = Some(EventDrag {
            scene,
            event,
            file_event,
            duration,
            grab_offset: mouse_duration - duration,
        });
        self.interaction = Interaction::Event;
    }

    pub(super) fn drag_event(&mut self, mouse_duration: f32) {
        if let Some(drag) = &mut self.event_drag {
            drag.duration = (mouse_duration - drag.grab_offset).max(0.0);
        }
    }

    pub(super) fn event_drag(&self) -> Option<EventDrag> {
        self.event_drag
    }

    pub(super) fn finish_event_drag(&mut self) -> Option<EventDrag> {
        self.interaction = Interaction::None;

        self.event_drag.take()
    }

    pub(super) fn cancel_interactions(&mut self) {
        self.interaction = Interaction::None;
        self.last_marker_click = None;
        self.pressed_scene = None;
        self.event_drag = None;
        self.audio_drag = None;
    }

    fn set_view(&mut self, start: f32, end: f32) {
        let span = (end - start).clamp(0.0, self.duration);

        self.view_start = start.clamp(0.0, self.duration - span);
        self.view_end = self.view_start + span;
    }
}

#[cfg(test)]
mod tests {
    use super::State;

    #[test]
    fn duration_change_resets_the_visible_range() {
        let mut state = State::default();

        state.sync_duration(12.0);

        assert_eq!(state.view_range(), (0.0, 12.0));

        state.sync_duration(15.0);

        assert_eq!(state.view_range(), (0.0, 15.0));
    }

    #[test]
    fn duration_changes_preserve_the_visible_absolute_range() {
        let mut state = State::default();

        state.sync_duration(20.0);
        state.zoom(-100.0, 0.5);
        state.pan(-20.0, 100.0);

        let range = state.view_range();

        state.sync_duration(30.0);

        assert_eq!(state.view_range(), range);
    }

    #[test]
    fn zoom_and_pan_keep_the_view_inside_the_duration() {
        let mut state = State::default();

        state.sync_duration(10.0);
        state.zoom(-100.0, 0.5);

        let (zoomed_start, zoomed_end) = state.view_range();

        assert!(zoomed_start > 0.0);
        assert!(zoomed_end < 10.0);

        state.pan(-1_000.0, 100.0);

        let (panned_start, panned_end) = state.view_range();

        assert!(panned_start >= 0.0);
        assert!(panned_end <= 10.0);
    }

    #[test]
    fn scrubbing_at_the_edges_pans_at_a_bounded_speed_and_stops_at_the_ends() {
        let mut state = State::default();

        state.sync_focus(Some(1), 10.0);
        state.set_view(3.0, 7.0);
        state.pan_at_scrubber_edge(1.0, 200.0, 1.0);
        state.pan_at_scrubber_edge(199.0, 200.0, 1.0);

        assert_eq!(state.view_range(), (3.0, 7.0));

        state.pan_at_scrubber_edge(200.0, 200.0, 1.0);

        assert!((state.view_range().0 - 3.15).abs() < 0.00001);

        state.pan_at_scrubber_edge(0.0, 200.0, 1.0);

        assert!((state.view_range().0 - 3.0).abs() < 0.00001);

        for _ in 0..100 {
            state.pan_at_scrubber_edge(250.0, 200.0, 0.05);
        }

        assert!((state.view_range().0 - 6.0).abs() < 0.0001);
        assert_eq!(state.view_range().1, 10.0);

        for _ in 0..100 {
            state.pan_at_scrubber_edge(-50.0, 200.0, 0.05);
        }

        assert_eq!(state.view_range().0, 0.0);
        assert!((state.view_range().1 - 4.0).abs() < 0.0001);
    }

    #[test]
    fn switching_focus_restores_each_view_and_clamps_after_event_changes() {
        let mut state = State::default();

        state.sync_focus(None, 20.0);
        state.zoom(-100.0, 0.5);
        state.pan(-20.0, 100.0);

        let project_view = state.view_range();

        state.sync_focus(Some(1), 5.0);

        assert_eq!(state.view_range(), (0.0, 5.0));

        state.zoom(-100.0, 0.5);

        let scene_view = state.view_range();

        state.sync_focus(Some(2), 3.0);

        assert_eq!(state.view_range(), (0.0, 3.0));

        state.sync_focus(None, 25.0);

        assert_eq!(state.view_range(), project_view);

        state.sync_focus(Some(1), 8.0);

        assert_eq!(state.view_range(), scene_view);

        state.sync_focus(None, 1.0);

        assert_eq!(state.view_range(), (0.0, 1.0));
    }

    #[test]
    fn event_drag_changes_only_duration_and_clamps_it_to_zero() {
        let mut state = State::default();

        state.begin_event_drag(2, 3, 4, 5.0, 7.0);
        state.drag_event(8.0);

        assert_eq!(state.event_drag().unwrap().duration, 6.0);

        state.drag_event(-2.0);

        let drag = state.finish_event_drag().unwrap();

        assert_eq!(drag.scene, 2);
        assert_eq!(drag.event, 3);
        assert_eq!(drag.file_event, 4);
        assert_eq!(drag.duration, 0.0);
    }

    #[test]
    fn scene_focus_requires_a_stationary_click_on_the_same_scene() {
        let mut state = State::default();

        state.press_scene(2);

        assert_eq!(state.release_scene(Some(2), [0.0, 0.0]), Some(2));

        state.sync_focus(Some(2), 5.0);
        state.press_scene(2);

        assert_eq!(state.release_scene(Some(2), [0.0, 0.0]), None);

        state.sync_focus(None, 10.0);
        state.press_scene(2);

        assert_eq!(state.release_scene(Some(2), [10.0, 0.0]), None);

        state.press_scene(2);

        state.interaction = super::Interaction::Event;

        assert_eq!(state.release_scene(Some(2), [0.0, 0.0]), None);
    }
}
