use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
};

use crate::core::{
    Easing, Scene, SceneRuntime, SignalContext, SignalFrame, SignalHandle, Task, TrackAddress,
    TrackInfo, TrackInput, TrackValue,
    components::{BeforeTrackRead, TrackHistories, TrackSampler, Tracks},
    track::TrackRepeat,
    types::Vector3,
};

#[doc(hidden)]
#[derive(Clone)]
pub struct AnimatorHandle {
    state: std::rc::Rc<std::cell::RefCell<AnimatorState>>,
    context: std::rc::Rc<AnimatorContext>,
}

struct AnimatorContext {
    time: std::rc::Rc<std::cell::Cell<f32>>,
    active: std::cell::RefCell<std::rc::Weak<std::cell::RefCell<AnimatorState>>>,
    signals: std::rc::Rc<SignalContext>,
}

struct AnimatorState {
    schedule: Schedule,
    start_time: f32,
    scheduling: Scheduling,
    repeating: bool,
    parent: Option<std::rc::Weak<std::cell::RefCell<AnimatorState>>>,
}

impl AnimatorState {
    fn time(&self) -> f32 {
        self.start_time + self.scheduling.offset(self.schedule.duration)
    }
}

pub(crate) struct Animator {
    handle: AnimatorHandle,
}

#[derive(Clone, Copy)]
pub(crate) enum Scheduling {
    Sequential,
    Parallel,
}

impl Scheduling {
    fn offset(self, duration: f32) -> f32 {
        match self {
            Self::Sequential => duration,
            Self::Parallel => 0.0,
        }
    }
}

/// A normalized timeline with no sequential or parallel task nodes.
#[derive(Default)]
pub(crate) struct Schedule {
    pub(crate) duration: f32,
    pub(crate) parallel: bool,
    changes: Vec<ScheduledChange>,
    repeats: Vec<ScheduledRepeat>,
}

#[derive(Clone)]
struct ScheduledRepeat {
    start: f32,
    duration: f32,
    changes: Vec<ScheduledChange>,
}

impl ScheduledRepeat {
    fn append_changes(&self, output: &mut Vec<ScheduledChange>, finite_count: usize) {
        let mut changes = self.changes.clone();
        changes.sort_by(|a, b| a.start.total_cmp(&b.start));
        let mut initialized = HashMap::<TrackAddress, u8>::new();

        for mut change in changes {
            let address = &change.address;
            let initialized = initialized.entry(address.clone()).or_default();
            let new_channels = change.mask & !*initialized;
            if new_channels != 0 {
                assert!(
                    !output[..finite_count].iter().any(|other| {
                        other.start > self.start
                            && other.address == *address
                            && other.mask & new_channels != 0
                    }),
                    "Repeat overlaps another animation on track '{}'.",
                    address.storage.name()
                );
                let fallback = match &change.action {
                    TrackAction::Tween { from, .. } => Some(from.clone()),
                    _ => None,
                };
                output.push(ScheduledChange {
                    start: self.start,
                    address: address.clone(),
                    mask: new_channels,
                    action: TrackAction::BeginRepeat {
                        repeat: TrackRepeat {
                            start: self.start,
                            duration: self.duration,
                        },
                        fallback,
                    },
                });
                *initialized |= new_channels;
            }

            change.start += self.start;
            output.push(change);
        }
    }
}

#[derive(Clone)]
struct ScheduledChange {
    start: f32,
    address: TrackAddress,
    mask: u8,
    action: TrackAction,
}

#[derive(Clone)]
enum TrackAction {
    Set(TrackInput, bool),
    BeginRepeat {
        repeat: TrackRepeat,
        fallback: Option<TrackValue>,
    },
    Tween {
        from: TrackValue,
        to: TrackValue,
        duration: f32,
        easing: Easing,
        trajectory: Option<crate::core::trajectory::TrajectoryView>,
        rotation: Option<(Vector3, f32)>,
        relative: u8,
        implicit: bool,
    },
}

impl ScheduledChange {
    fn redundant(
        &self,
        tracks: &Tracks,
        world: &hecs::World,
        later: &[Self],
        repeats: &[ScheduledRepeat],
    ) -> bool {
        if self.mask == 0 {
            return true;
        }

        let TrackAction::Tween {
            from,
            to,
            duration,
            rotation,
            ..
        } = &self.action
        else {
            return false;
        };

        if rotation.is_some() || from != to || self.mask.count_ones() != 1 {
            return false;
        }

        let channel = self.mask.trailing_zeros() as u8;
        let same_value = |left: &TrackValue, right: &TrackValue| left.same_channel(right, channel);
        let overlaps =
            |change: &&Self| change.address == self.address && change.mask & self.mask != 0;
        let next = later.iter().find(overlaps);

        if next.is_some_and(|next| next.start < self.start + duration)
            || repeats
                .iter()
                .any(|repeat| repeat.changes.iter().any(|change| overlaps(&change)))
        {
            return false;
        }

        if let Some(curve) = tracks
            .find(&self.address.storage)
            .and_then(|track| track.curve(channel))
        {
            return curve.binding(self.start).is_none()
                && curve.repeat.is_none()
                && curve
                    .keyframes
                    .last()
                    .is_some_and(|last| last.time <= self.start && same_value(&last.value, from));
        }

        match next {
            Some(Self {
                action: TrackAction::Tween { from: next, .. },
                ..
            }) => same_value(next, from),
            _ => same_value(&self.address.storage.get(world, self.address.entity), from),
        }
    }

    fn apply(
        &self,
        world: &hecs::World,
        pending: &TrackHistories,
        runtime: Option<&dyn SceneRuntime>,
        before_read: Option<&BeforeTrackRead<'_>>,
    ) -> Result<(), String> {
        let TrackAddress { entity, storage } = &self.address;
        let (base, recorded) = {
            let pending = pending.borrow();
            let current = pending[entity].find(storage);
            if let Some(track) = current {
                let mask = track
                    .curves
                    .iter()
                    .fold(0, |mask, (channel, _)| mask | (1 << channel));
                (track.base.clone(), mask)
            } else {
                (storage.get(world, *entity), 0)
            }
        };
        let mut starts = Vec::new();
        let implicit_start = match &self.action {
            TrackAction::Tween {
                from,
                implicit: true,
                ..
            } => Some(from),
            TrackAction::BeginRepeat { fallback, .. } => Some(fallback.as_ref().unwrap_or(&base)),
            _ => None,
        };

        if let Some(from) = implicit_start {
            let mut sampler = TrackSampler::new(world, runtime);
            sampler.pending = Some(pending);
            sampler.before_read = before_read;

            for channel in 0..base.channels() {
                if self.mask & (1 << channel) != 0 {
                    let value = if recorded & (1 << channel) != 0 {
                        sampler.sample(&self.address, Some(channel), self.start)?
                    } else {
                        from.clone()
                    };

                    starts.push((channel, value));
                }
            }
        }

        let mut pending = pending.borrow_mut();
        let track = pending
            .get_mut(entity)
            .unwrap()
            .get_or_insert(storage.clone(), base.clone());

        for channel in 0..base.channels() {
            let bit = 1 << channel;

            if self.mask & bit == 0 {
                continue;
            }

            let curve = track.curve_mut(channel);
            match &self.action {
                TrackAction::Set(TrackInput::Expression(expression), initialize) => {
                    curve.bind(self.start, *expression, &base, *initialize);
                }
                TrackAction::Set(TrackInput::Value(value), _) => {
                    let previous = curve.sample(self.start).unwrap_or_else(|| base.clone());
                    curve.add_tween(self.start, previous, value.clone(), 0.0, Easing::Linear);
                }
                TrackAction::BeginRepeat { repeat, .. } => {
                    assert!(
                        curve.repeat.is_none()
                            && curve
                                .keyframes
                                .last()
                                .is_none_or(|frame| frame.time <= self.start),
                        "Repeat overlaps another animation on track '{}'.",
                        storage.name()
                    );
                    let value = starts
                        .iter()
                        .find(|(index, _)| *index == channel)
                        .unwrap()
                        .1
                        .clone();
                    curve.add_tween(self.start, value.clone(), value, 0.0, Easing::Linear);
                    curve.repeat = Some(*repeat);
                }
                TrackAction::Tween {
                    from,
                    to,
                    duration,
                    easing,
                    rotation,
                    trajectory,
                    relative,
                    implicit,
                } => {
                    let start = if *implicit {
                        starts
                            .iter()
                            .find(|(index, _)| *index == channel)
                            .unwrap()
                            .1
                            .clone()
                    } else {
                        from.clone()
                    };
                    let mut finish = if relative & bit != 0 {
                        let value = start.add_difference(from, to);
                        if let Some(runtime) = runtime {
                            runtime.validate_track(&self.address, &value)?;
                        }
                        value
                    } else {
                        to.clone()
                    };

                    if self.mask & (1 << TrackValue::PAINT_GRADIENT_CHANNEL) != 0
                        && let (TrackValue::Paint(from), TrackValue::Paint(to)) =
                            (&start, &mut finish)
                        && to.gradient.is_some()
                    {
                        to.color = from.color;
                    }

                    if let Some(path) = trajectory {
                        if curve.keyframes.is_empty() && self.start > 0.0 {
                            curve.add_tween(0.0, base.clone(), base.clone(), 0.0, Easing::Linear);
                        }
                        curve.add_trajectory(
                            self.start,
                            start,
                            finish,
                            *duration,
                            *easing,
                            path.clone(),
                        );
                    } else if let Some((axis, angle)) = rotation {
                        let TrackValue::Quaternion(start) = start else {
                            unreachable!("Rotation must have a quaternion starting value.");
                        };
                        curve.add_rotation_tween(
                            self.start, start, *axis, *angle, *duration, *easing,
                        );
                    } else {
                        curve.add_tween(self.start, start, finish, *duration, *easing);
                    }
                }
            }
        }

        Ok(())
    }
}

struct ScheduledBatch<'a> {
    changes: &'a [ScheduledChange],
    following: &'a [ScheduledChange],
    repeats: &'a [ScheduledRepeat],
    by_track: HashMap<&'a TrackAddress, Vec<usize>>,
    state: Vec<Cell<BatchState>>,
    pending: &'a TrackHistories,
    world: &'a hecs::World,
    runtime: Option<&'a dyn SceneRuntime>,
    compact: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum BatchState {
    Pending,
    Applying,
    Applied,
}

impl ScheduledBatch<'_> {
    fn apply(&self, index: usize) -> Result<(), String> {
        if self.state[index].get() != BatchState::Pending {
            return Ok(());
        }

        self.state[index].set(BatchState::Applying);
        let change = &self.changes[index];
        let writes = &self.by_track[&change.address];
        let previous = writes.partition_point(|&other| other < index);
        if previous > 0 {
            self.apply(writes[previous - 1])?;
        }

        {
            let mut pending = self.pending.borrow_mut();
            let tracks = pending.entry(change.address.entity).or_insert_with(|| {
                self.world
                    .get::<&Tracks>(change.address.entity)
                    .map_or_else(|_| Tracks::default(), |tracks| (*tracks).clone())
            });
            if self.compact
                && change.redundant(
                    tracks,
                    self.world,
                    &self.following[index + 1..],
                    self.repeats,
                )
            {
                self.state[index].set(BatchState::Applied);
                return Ok(());
            }
        }

        change.apply(
            self.world,
            self.pending,
            self.runtime,
            Some(&|dependency, channel| {
                if *dependency != change.address
                    && let Some(indices) = self.by_track.get(dependency)
                    && indices
                        .iter()
                        .all(|&index| self.state[index].get() != BatchState::Applying)
                {
                    for &index in indices {
                        if channel
                            .is_none_or(|channel| self.changes[index].mask & (1 << channel) != 0)
                        {
                            self.apply(index)?;
                        }
                    }
                }

                Ok(())
            }),
        )?;
        self.state[index].set(BatchState::Applied);

        Ok(())
    }
}

impl Schedule {
    fn from_task(task: Task) -> Self {
        match task {
            Task::TrackTween {
                trajectory,
                rotation,
                address,
                from,
                to,
                duration,
                easing,
                mask,
                relative,
                implicit,
            } => {
                validate_duration(duration);

                Self {
                    duration,
                    changes: vec![ScheduledChange {
                        start: 0.0,
                        address,
                        mask,
                        action: TrackAction::Tween {
                            from,
                            to,
                            duration,
                            easing,
                            trajectory,
                            rotation,
                            relative,
                            implicit,
                        },
                    }],
                    ..Self::default()
                }
            }
            Task::SetTrack {
                address,
                mask,
                input,
                initialize,
            } => Self {
                changes: vec![ScheduledChange {
                    start: 0.0,
                    address,
                    mask,
                    action: TrackAction::Set(input, initialize),
                }],
                ..Self::default()
            },
            Task::Wait(duration) => {
                validate_duration(duration);

                Self {
                    duration,
                    ..Self::default()
                }
            }
            Task::Chain(tasks) => Self::group(tasks, Scheduling::Sequential),
            Task::All(tasks) => Self::group(tasks, Scheduling::Parallel),
            Task::Repeat(tasks) => Self::group(tasks, Scheduling::Sequential).repeated(),
        }
    }

    fn group(tasks: Vec<Task>, scheduling: Scheduling) -> Self {
        let mut result = Self::default();

        for task in tasks {
            result.append(Self::from_task(task), scheduling);
        }

        result
    }

    fn append(&mut self, mut child: Self, scheduling: Scheduling) {
        let offset = scheduling.offset(self.duration);

        if !child.parallel {
            self.duration = self.duration.max(offset + child.duration);
        }

        validate_duration(self.duration);

        for change in &mut child.changes {
            change.start += offset;
        }

        for repeat in &mut child.repeats {
            repeat.start += offset;
        }

        self.changes.extend(child.changes);
        self.repeats.extend(child.repeats);
    }

    pub(crate) fn repeated(self) -> Self {
        assert!(
            self.repeats.is_empty(),
            "Repeat cycles cannot contain another repeat."
        );
        assert!(
            self.duration.is_finite() && self.duration > 0.0,
            "Repeat cycles must have a finite, positive duration."
        );
        assert!(
            !self.changes.is_empty(),
            "Repeat cycles must contain an animation."
        );

        Self {
            duration: 0.0,
            parallel: false,
            changes: vec![],
            repeats: vec![ScheduledRepeat {
                start: 0.0,
                duration: self.duration,
                changes: self
                    .changes
                    .into_iter()
                    .map(|mut change| {
                        if change.mask == 0
                            && let TrackAction::Tween { from, .. } = &change.action
                        {
                            change.mask = (1 << from.channels()) - 1;
                        }

                        change
                    })
                    .collect(),
            }],
        }
    }

    pub(crate) fn compile(self, scene: &Scene) -> f32 {
        let world = scene.world();
        let duration = self.duration;
        let histories = self
            .materialize(&world, scene.track_runtime(), true)
            .unwrap_or_else(|error| panic!("{error}"));

        for (entity, tracks) in histories {
            *world.get::<&mut Tracks>(entity).unwrap() = tracks;
        }

        drop(world);
        scene.compile_runtime();

        duration
    }

    fn materialize(
        mut self,
        world: &hecs::World,
        runtime: Option<&dyn SceneRuntime>,
        compact: bool,
    ) -> Result<HashMap<hecs::Entity, Tracks>, String> {
        let finite_count = self.changes.len();
        for repeat in &self.repeats {
            repeat.append_changes(&mut self.changes, finite_count);
        }

        // Stable ordering preserves successive writes to the same track.
        self.changes.sort_by(|a, b| a.start.total_cmp(&b.start));

        let pending = RefCell::new(HashMap::new());
        let mut rest = self.changes.as_slice();
        while let Some(first) = rest.first() {
            let end = rest.partition_point(|change| change.start == first.start);
            let changes = &rest[..end];
            let mut by_track = HashMap::<_, Vec<_>>::new();
            for (index, change) in changes.iter().enumerate() {
                by_track.entry(&change.address).or_default().push(index);
            }

            let batch = ScheduledBatch {
                changes,
                following: rest,
                repeats: &self.repeats,
                by_track,
                state: vec![Cell::new(BatchState::Pending); end],
                pending: &pending,
                world,
                runtime,
                compact,
            };
            for index in 0..end {
                batch.apply(index)?;
            }

            rest = &rest[end..];
        }

        Ok(pending.into_inner())
    }
}

fn validate_duration(duration: f32) {
    assert!(
        duration.is_finite() && duration >= 0.0,
        "Animation durations must be finite and non-negative."
    );
}

impl Animator {
    pub(crate) fn with_scene_time(scene_time: std::rc::Rc<std::cell::Cell<f32>>) -> Self {
        scene_time.set(0.0);

        let state = std::rc::Rc::new(std::cell::RefCell::new(AnimatorState {
            schedule: Schedule::default(),
            start_time: 0.0,
            scheduling: Scheduling::Sequential,
            repeating: false,
            parent: None,
        }));
        let context = std::rc::Rc::new(AnimatorContext {
            time: scene_time,
            active: std::cell::RefCell::new(std::rc::Rc::downgrade(&state)),
            signals: std::rc::Rc::new(SignalContext::default()),
        });

        Self {
            handle: AnimatorHandle { state, context },
        }
    }

    pub(crate) fn handle(&self) -> AnimatorHandle {
        self.handle.clone()
    }

    pub(crate) fn group(&self, scheduling: Scheduling, repeating: bool) -> Self {
        let state = self.handle.state.borrow();

        assert!(
            !repeating || !state.repeating,
            "Repeat cycles cannot contain another repeat."
        );

        Self {
            handle: AnimatorHandle {
                state: std::rc::Rc::new(std::cell::RefCell::new(AnimatorState {
                    schedule: Schedule::default(),
                    start_time: state.time(),
                    parent: Some(std::rc::Rc::downgrade(&self.handle.state)),
                    scheduling,
                    repeating: state.repeating || repeating,
                })),
                context: std::rc::Rc::clone(&self.handle.context),
            },
        }
    }

    pub(crate) fn take_schedule(&self) -> Schedule {
        let mut state = self.handle.state.borrow_mut();
        let duration = state.schedule.duration;

        std::mem::replace(
            &mut state.schedule,
            Schedule {
                duration,
                ..Schedule::default()
            },
        )
    }

    pub(crate) fn duration(&self) -> f32 {
        self.handle.state.borrow().schedule.duration
    }
}

impl AnimatorHandle {
    pub(crate) fn activate(&self) -> Self {
        let previous = self.active();

        self.context
            .active
            .replace(std::rc::Rc::downgrade(&self.state));
        self.sync_scene_time();

        previous
    }

    pub(crate) fn restore(&self, previous: Self) {
        previous.activate();
    }

    pub(crate) fn active(&self) -> Self {
        Self {
            state: self
                .context
                .active
                .borrow()
                .upgrade()
                .unwrap_or_else(|| self.state.clone()),
            context: self.context.clone(),
        }
    }

    #[doc(hidden)]
    pub fn time(&self) -> f32 {
        self.context.time.get()
    }

    /// Rejects scene mutations that cannot be replayed as a periodic animation.
    #[doc(hidden)]
    pub fn assert_finite_scope(&self) {
        self.assert_timeline_mutation();

        assert!(
            !self.active().state.borrow().repeating,
            "Repeat cycles can only schedule animations and waits; create, attach, or remove objects outside repeat."
        );
    }

    /// Rejects timeline and scene-structure changes while a signal is running.
    #[doc(hidden)]
    pub fn assert_timeline_mutation(&self) {
        assert!(
            !self.context.signals.is_evaluating(),
            "Signals cannot alter the scene structure or timeline while they are evaluated."
        );
    }

    pub(crate) fn assert_event_scope(&self) {
        self.assert_timeline_mutation();

        assert!(
            !self.active().state.borrow().repeating,
            "Events cannot be used inside repeat cycles."
        );
    }

    pub(crate) fn signal(
        &self,
        target: hecs::Entity,
        callback: impl FnMut(SignalFrame) + 'static,
    ) -> SignalHandle {
        let active = self.active();

        active.assert_finite_scope();

        let start = active.state.borrow().time();

        self.context.signals.add(target, start, callback, active)
    }

    pub(crate) fn signals(&self) -> std::rc::Rc<SignalContext> {
        std::rc::Rc::clone(&self.context.signals)
    }

    pub(crate) fn record_signal_override(
        &self,
        entity: hecs::Entity,
        type_id: std::any::TypeId,
        track_info: &'static TrackInfo,
        value: TrackValue,
    ) {
        self.context
            .signals
            .record_override(entity, type_id, track_info, value);
    }

    pub(crate) fn record_signal_uniform_override(
        &self,
        entity: hecs::Entity,
        name: impl Into<String>,
        value: TrackValue,
    ) {
        self.context
            .signals
            .record_uniform_override(entity, name, value);
    }

    fn sync_scene_time(&self) {
        self.context.time.set(self.state.borrow().time());
    }

    pub(crate) fn sample_scheduled(
        &self,
        world: &hecs::World,
        address: &TrackAddress,
        channel: Option<u8>,
        runtime: &dyn SceneRuntime,
    ) -> Result<TrackValue, String> {
        self.with_scheduled_sampler(world, runtime, |sampler, time| {
            sampler.sample(address, channel, time)
        })
    }

    pub(crate) fn with_scheduled_sampler<T>(
        &self,
        world: &hecs::World,
        runtime: &dyn SceneRuntime,
        sample: impl FnOnce(&TrackSampler<'_>, f32) -> Result<T, String>,
    ) -> Result<T, String> {
        fn collect(state: &AnimatorState, pending: &mut Schedule) {
            if let Some(parent) = state.parent.as_ref().and_then(|parent| parent.upgrade()) {
                collect(&parent.borrow(), pending);
            }

            pending
                .changes
                .extend(state.schedule.changes.iter().cloned().map(|mut change| {
                    change.start += state.start_time;
                    change
                }));
            pending
                .repeats
                .extend(state.schedule.repeats.iter().cloned().map(|mut repeat| {
                    repeat.start += state.start_time;
                    repeat
                }));
        }

        let mut schedule = Schedule::default();
        let active = self.active();
        let state = active.state.borrow();
        collect(&state, &mut schedule);
        let time = state.time();

        let pending = RefCell::new(schedule.materialize(world, Some(runtime), false)?);
        let mut sampler = TrackSampler::new(world, Some(runtime));
        sampler.pending = Some(&pending);
        sample(&sampler, time)
    }

    pub(crate) fn play(&self, task: Task) {
        self.schedule(Schedule::from_task(task));
    }

    pub(crate) fn schedule(&self, schedule: Schedule) {
        self.assert_timeline_mutation();

        let active = self.active();
        let mut state = active.state.borrow_mut();

        assert!(
            !state.repeating || schedule.repeats.is_empty(),
            "Repeat cycles cannot contain another repeat."
        );

        let scheduling = state.scheduling;

        state.schedule.append(schedule, scheduling);

        self.context.time.set(state.time());
    }
}
