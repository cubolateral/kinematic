use crate::core::{
    AnimatorHandle, SceneWorld, TrackInfo, TrackTarget, TrackValue, components::TreeNode, frame_dt,
    frame_index,
};

type SignalCallback = std::rc::Rc<std::cell::RefCell<Box<dyn FnMut(SignalFrame)>>>;

/// Timing information supplied to a signal callback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignalFrame {
    /// Current scene time in seconds.
    pub time: f32,
    /// Current project frame index.
    pub index: u64,
    /// Duration of one project frame in seconds.
    pub dt: f32,
}

struct ScheduledSignal {
    id: u64,
    target: hecs::Entity,
    start: f32,
    end: std::cell::Cell<f32>,
    callback: SignalCallback,
}

#[derive(Clone)]
pub(crate) struct SignalOverride {
    entity: hecs::Entity,
    target: TrackTarget,
    value: TrackValue,
}

#[derive(Hash, PartialEq, Eq)]
enum SignalField {
    Property(std::any::TypeId, crate::core::track::TrackId),
    Uniform(String),
    Dynamic(String),
    Component(Box<Self>, u8),
}

impl From<&TrackTarget> for SignalField {
    fn from(target: &TrackTarget) -> Self {
        match target {
            TrackTarget::Property { type_id, info } => Self::Property(*type_id, info.id),
            TrackTarget::Uniform(name) => Self::Uniform(name.clone()),
            TrackTarget::Dynamic(schema) => Self::Dynamic(schema.name.clone()),
            TrackTarget::Component { target, channel } => {
                Self::Component(Box::new(Self::from(target.as_ref())), *channel)
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct SignalContext {
    next_id: std::cell::Cell<u64>,
    signals: std::cell::RefCell<Vec<ScheduledSignal>>,
    overrides: std::cell::RefCell<Vec<SignalOverride>>,
    written: std::cell::RefCell<std::collections::HashSet<(hecs::Entity, SignalField)>>,
    evaluating: std::cell::Cell<bool>,
}

impl SignalContext {
    pub(crate) fn checkpoint(&self) -> Vec<SignalOverride> {
        self.overrides.borrow().clone()
    }

    pub(crate) fn snapshot_values(
        &self,
        world: &hecs::World,
    ) -> Vec<(hecs::Entity, TrackTarget, TrackValue)> {
        self.overrides
            .borrow()
            .iter()
            .map(|saved| {
                (
                    saved.entity,
                    saved.target.clone(),
                    saved.target.get(world, saved.entity),
                )
            })
            .collect()
    }

    pub(crate) fn restore_checkpoint(&self, checkpoint: Vec<SignalOverride>) {
        *self.overrides.borrow_mut() = checkpoint;
    }

    pub(crate) fn add(
        self: &std::rc::Rc<Self>,
        target: hecs::Entity,
        start: f32,
        callback: impl FnMut(SignalFrame) + 'static,
        animator: AnimatorHandle,
    ) -> SignalHandle {
        let id = self.next_id.get();

        self.next_id
            .set(id.checked_add(1).expect("Too many signals."));
        self.signals.borrow_mut().push(ScheduledSignal {
            id,
            target,
            start,
            end: std::cell::Cell::new(f32::INFINITY),
            callback: std::rc::Rc::new(std::cell::RefCell::new(Box::new(callback))),
        });

        SignalHandle {
            id,
            context: std::rc::Rc::clone(self),
            animator,
        }
    }

    pub(crate) fn stop(&self, id: u64, end: f32) {
        let signals = self.signals.borrow();
        let signal = signals
            .iter()
            .find(|signal| signal.id == id)
            .expect("Signal handle must refer to an existing signal.");

        signal.end.set(signal.end.get().min(end));
    }

    pub(crate) fn has_signals(&self) -> bool {
        !self.signals.borrow().is_empty()
    }

    pub(crate) fn is_evaluating(&self) -> bool {
        self.evaluating.get()
    }

    pub(crate) fn record_override(
        &self,
        entity: hecs::Entity,
        type_id: std::any::TypeId,
        track_info: &'static TrackInfo,
        value: TrackValue,
    ) {
        self.record_target_override(entity, TrackTarget::property(type_id, track_info), value);
    }

    pub(crate) fn record_uniform_override(
        &self,
        entity: hecs::Entity,
        name: impl Into<String>,
        value: TrackValue,
    ) {
        self.record_target_override(entity, TrackTarget::uniform(name), value);
    }

    pub(crate) fn record_target_override(
        &self,
        entity: hecs::Entity,
        target: TrackTarget,
        value: TrackValue,
    ) {
        if !self.evaluating.get() {
            return;
        }

        if !self
            .written
            .borrow_mut()
            .insert((entity, SignalField::from(&target)))
        {
            return;
        }

        self.overrides.borrow_mut().push(SignalOverride {
            entity,
            target,
            value,
        });
    }

    pub(crate) fn restore_overrides(&self, world: &hecs::World) {
        for saved in self.overrides.take() {
            if world.contains(saved.entity) {
                saved.target.set(world, saved.entity, saved.value);
            }
        }
    }

    pub(crate) fn evaluate(&self, world: &SceneWorld, time: f32, fps: u32) {
        self.written.borrow_mut().clear();
        let callbacks = {
            let world = world.borrow();

            self.signals
                .borrow()
                .iter()
                .filter(|signal| {
                    signal.start <= time
                        && time < signal.end.get()
                        && world
                            .get::<&TreeNode>(signal.target)
                            .is_ok_and(|node| node.is_activated)
                })
                .map(|signal| std::rc::Rc::clone(&signal.callback))
                .collect::<Vec<_>>()
        };
        let frame = SignalFrame {
            time,
            index: frame_index(time, fps),
            dt: frame_dt(fps),
        };

        for callback in callbacks {
            assert!(
                !self.evaluating.replace(true),
                "Signals cannot be evaluated recursively."
            );

            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                callback.borrow_mut()(frame);
            }));

            self.evaluating.set(false);

            if let Err(error) = result {
                std::panic::resume_unwind(error);
            }
        }
    }
}

/// Controls the lifetime of a signal registered on a scene object.
pub struct SignalHandle {
    id: u64,
    context: std::rc::Rc<SignalContext>,
    animator: AnimatorHandle,
}

impl SignalHandle {
    /// Ends this signal at the current animator time.
    pub fn stop(&self) {
        self.animator.assert_timeline_mutation();
        self.context.stop(self.id, self.animator.time());
    }
}
