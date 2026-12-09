use crate::core::{Easing, TrackAddress, TrackExpression, TrackValue, types::Vector3};

/// A unit of work in a [`Scene`](crate::core::Scene) timeline.
///
/// Tasks are sequenced by the containing scene. [`Self::Chain`] runs its
/// children sequentially, [`Self::All`] starts its children together, and
/// [`Self::Repeat`] loops a finite cycle without advancing the containing timeline.
#[derive(Clone)]
pub enum Task {
    /// Interpolates a scene track.
    #[doc(hidden)]
    TrackTween {
        trajectory: Option<crate::core::trajectory::TrajectoryView>,
        rotation: Option<(Vector3, f32)>,
        address: TrackAddress,
        from: TrackValue,
        to: TrackValue,
        duration: f32,
        easing: Easing,
        mask: u8,
        relative: u8,
        implicit: bool,
    },

    #[doc(hidden)]
    SetTrack {
        address: TrackAddress,
        mask: u8,
        input: TrackInput,
        initialize: bool,
    },

    /// Advances the timeline without changing scene state.
    Wait(f32),

    /// Runs child tasks sequentially from the same group.
    Chain(Vec<Task>),

    /// Runs all child tasks from the same timeline position.
    All(Vec<Task>),

    /// Loops a finite, positive-duration sequence without advancing the timeline.
    /// Nested repeats and concurrent writes to the same property are rejected.
    Repeat(Vec<Task>),
}

#[derive(Clone)]
pub(crate) enum TrackInput {
    Value(TrackValue),
    Expression(TrackExpression),
}

impl Task {
    /// Delays this task by the specified number of timeline seconds.
    pub fn delay(self, duration: f32) -> Self {
        Self::Chain(vec![Self::Wait(duration), self])
    }
}
