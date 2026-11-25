use crate::core::{
    AnimatorHandle, Easing, SceneWorld, SignalFrame, SignalHandle, Tween,
    components::{Animation, Inspection, TreeNode},
    objects::HandlerContext,
    types::{CodeRanges, Color, LatexSelection, Paint, Quad, Quaternion, Vector2, Vector3},
};

/// Getter function used by a track to read its current value from the ECS world.
pub type TrackGetter = fn(&hecs::World, hecs::Entity) -> TrackValue;
/// Setter function used by a track to write the interpolated value back to the ECS world.
pub type TrackSetter = fn(&hecs::World, hecs::Entity, TrackValue);
/// Numeric identifier for a component field track.
pub type TrackId = u32;

#[derive(Clone, Debug)]
#[doc(hidden)]
pub enum TrackTarget {
    Property {
        type_id: std::any::TypeId,
        info: &'static TrackInfo,
    },

    Uniform(String),
    Dynamic(std::sync::Arc<crate::core::PropertySchema>),
    Component {
        target: Box<TrackTarget>,
        channel: u8,
    },
}

impl TrackTarget {
    pub(crate) fn property(type_id: std::any::TypeId, info: &'static TrackInfo) -> Self {
        Self::Property { type_id, info }
    }

    pub(crate) fn uniform(name: impl Into<String>) -> Self {
        Self::Uniform(name.into())
    }

    pub(crate) fn component(self, channel: u8) -> Self {
        Self::Component {
            target: Box::new(self),
            channel,
        }
    }

    pub(crate) fn same_field(&self, other: &Self) -> bool {
        match self {
            Self::Component { target, .. } => target.same_field(other),
            _ => match other {
                Self::Component { target, .. } => self.same_field(target),
                _ => self.same(other),
            },
        }
    }

    pub(crate) fn channel(&self) -> Option<u8> {
        match self {
            Self::Component { channel, .. } => Some(*channel),
            _ => None,
        }
    }

    pub(crate) fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (
                Self::Property {
                    type_id: left_type,
                    info: left_info,
                },
                Self::Property {
                    type_id: right_type,
                    info: right_info,
                },
            ) => left_type == right_type && left_info.id == right_info.id,
            (Self::Uniform(left), Self::Uniform(right)) => left == right,
            (Self::Dynamic(left), Self::Dynamic(right)) => left == right,
            (
                Self::Component {
                    target: left,
                    channel: left_channel,
                },
                Self::Component {
                    target: right,
                    channel: right_channel,
                },
            ) => left_channel == right_channel && left.same(right),
            _ => false,
        }
    }

    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Property { info, .. } => info.name,
            Self::Uniform(name) => name,
            Self::Dynamic(schema) => &schema.name,
            Self::Component { target, .. } => target.name(),
        }
    }

    pub(crate) fn get(&self, world: &hecs::World, entity: hecs::Entity) -> TrackValue {
        match self {
            Self::Property { info, .. } => (info.get)(world, entity),
            Self::Dynamic(schema) => world
                .get::<&crate::core::Properties>(entity)
                .unwrap()
                .fields[&schema.name]
                .1
                .clone(),
            Self::Uniform(name) => crate::core::objects::shader_uniform(world, entity, name)
                .unwrap_or_else(|error| panic!("{error}")),
            Self::Component { target, .. } => target.get(world, entity),
        }
    }

    pub(crate) fn set(&self, world: &hecs::World, entity: hecs::Entity, value: TrackValue) {
        match self {
            Self::Property { info, .. } => (info.set)(world, entity, value),
            Self::Dynamic(schema) => {
                world
                    .get::<&mut crate::core::Properties>(entity)
                    .unwrap()
                    .fields
                    .get_mut(&schema.name)
                    .unwrap()
                    .1 = schema.clamp(value)
            }
            Self::Uniform(name) => {
                crate::core::objects::set_shader_uniform(world, entity, name, value)
                    .unwrap_or_else(|error| panic!("{error}"));
            }
            Self::Component { target, channel } => {
                let current = target.get(world, entity);

                target.set(world, entity, current.with_channel(&value, *channel));
            }
        }
    }

    pub(crate) fn clamp(&self, value: TrackValue) -> TrackValue {
        match self {
            Self::Property { info, .. } => info.clamp(value),
            Self::Uniform(_) => value,
            Self::Dynamic(schema) => schema.clamp(value),
            Self::Component { target, .. } => target.clamp(value),
        }
    }

    pub(crate) fn uniform_name(&self) -> Option<&str> {
        match self {
            Self::Uniform(name) => Some(name),
            Self::Property { .. } | Self::Dynamic(_) => None,
            Self::Component { target, .. } => target.uniform_name(),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Keyframe {
    pub time: f32,
    pub value: TrackValue,
    pub easing: Option<Easing>,
    interpolation: TrackInterpolation,
    pub(crate) original_end: Option<(f32, TrackValue)>,
}

#[derive(Debug, Clone, Copy)]
enum TrackInterpolation {
    Value,
    QuaternionAxisAngle { axis: Vector3, angle: f32 },
}

/// A finite cycle evaluated periodically from its scene start.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TrackRepeat {
    pub start: f32,
    pub duration: f32,
}

impl TrackRepeat {
    pub(crate) fn local_time(self, time: f32) -> f32 {
        if time < self.start {
            time
        } else {
            self.start + (time - self.start).rem_euclid(self.duration)
        }
    }
}

#[derive(Debug)]
pub(crate) struct Track {
    pub(crate) target: TrackTarget,
    pub keyframes: Vec<Keyframe>,
    pub repeat: Option<TrackRepeat>,
    current_tween_range: (f32, f32),
    current_tween_start: usize,
}

impl Track {
    /// Creates an empty track for a single component field.
    #[cfg(test)]
    pub fn new(info: &'static TrackInfo) -> Self {
        Self::property(std::any::TypeId::of::<()>(), info)
    }

    #[cfg(test)]
    pub(crate) fn property(type_id: std::any::TypeId, info: &'static TrackInfo) -> Self {
        Self::for_target(TrackTarget::property(type_id, info))
    }

    pub(crate) fn for_target(target: TrackTarget) -> Self {
        Self {
            target,
            keyframes: vec![],
            repeat: None,
            current_tween_range: (0.0, 0.0),
            current_tween_start: 0,
        }
    }

    pub(crate) fn name(&self) -> String {
        let Some(channel) = self.target.channel() else {
            return self.target.name().to_owned();
        };
        let suffix = match self.keyframes.first().map(|frame| &frame.value) {
            Some(TrackValue::Color(_)) => ["r", "g", "b", "a"][channel as usize],
            Some(TrackValue::Paint(_)) => ["r", "g", "b", "a", "gradient"][channel as usize],
            Some(TrackValue::Quad(_)) => ["a", "b", "c", "d"][channel as usize],
            _ => ["x", "y", "z", "w"][channel as usize],
        };

        format!("{}.{}", self.target.name(), suffix)
    }

    pub(crate) fn display_value(&self, value: &TrackValue) -> String {
        match self.target.channel() {
            Some(TrackValue::PAINT_GRADIENT_CHANNEL) => value.to_string(),
            Some(channel) => format!("{:.2}", value.channel(channel)),
            None => value.to_string(),
        }
    }

    pub fn update(&mut self, world: &hecs::World, entity: hecs::Entity, time: f32) {
        let time = self.repeat.map_or(time, |repeat| repeat.local_time(time));
        let (left, right) = self.find_keyframes(time);

        if let Some(value) =
            Self::sample_keyframes(left, right, time).map(|value| self.target.clamp(value))
        {
            self.target.set(world, entity, value);
        }
    }

    /// Evaluates this track at `time` without writing the result to the ECS world.
    pub fn sample(&self, time: f32) -> Option<TrackValue> {
        let time = self.repeat.map_or(time, |repeat| repeat.local_time(time));
        let right = self
            .keyframes
            .partition_point(|keyframe| keyframe.time <= time);
        let left = right.checked_sub(1).map(|index| &self.keyframes[index]);
        let right = self.keyframes.get(right);

        Self::sample_keyframes(left, right, time).map(|value| self.target.clamp(value))
    }

    fn sample_keyframes(
        left: Option<&Keyframe>,
        right: Option<&Keyframe>,
        time: f32,
    ) -> Option<TrackValue> {
        match (left, right) {
            (Some(left), Some(right)) => {
                // Prevents division by zero.
                if left.time == right.time {
                    return Some(left.value.clone());
                }

                // Discrete tracks hold their starting value until the segment ends.
                if matches!(
                    (&left.value, &right.value),
                    (TrackValue::Bool(_), TrackValue::Bool(_))
                        | (TrackValue::Enum(_), TrackValue::Enum(_))
                        | (TrackValue::String(_), TrackValue::String(_))
                ) {
                    let value = if time < right.time {
                        left.value.clone()
                    } else {
                        right.value.clone()
                    };

                    return Some(value);
                }

                let (end_time, end_value) = left
                    .original_end
                    .as_ref()
                    .map_or((right.time, &right.value), |(time, value)| (*time, value));
                let t = match left.easing {
                    Some(easing) => easing.evaluate((time - left.time) / (end_time - left.time)),
                    None => return Some(left.value.clone()),
                };
                let mut value = match left.interpolation {
                    TrackInterpolation::Value => left.value.lerp(end_value, t),
                    TrackInterpolation::QuaternionAxisAngle { axis, angle } => {
                        let TrackValue::Quaternion(start) = &left.value else {
                            panic!("Axis-angle interpolation requires a quaternion track.");
                        };

                        TrackValue::Quaternion(normalized_quaternion(
                            normalized_quaternion(*start)
                                * Quaternion::from_axis_angle(axis, angle * t),
                        ))
                    }
                };

                if let (TrackValue::Paint(value), TrackValue::Paint(start)) =
                    (&mut value, &left.value)
                {
                    value.gradient = start.gradient.clone();
                }

                Some(value)
            }
            (Some(left), None) => Some(left.value.clone()),
            (None, Some(right)) => Some(right.value.clone()),
            (None, None) => None,
        }
    }

    /// Appends a tween while preserving discontinuities created by instant changes.
    pub fn add_tween(
        &mut self,
        start_time: f32,
        from: TrackValue,
        to: TrackValue,
        duration: f32,
        easing: Easing,
    ) {
        self.truncate_at(start_time);

        if duration == 0.0 {
            // Preserve the value before a standalone instant change. If another
            // tween ends now, its final keyframe already provides that value.
            if self
                .keyframes
                .last()
                .is_none_or(|keyframe| keyframe.time < start_time)
            {
                self.set_keyframe(start_time, from, None);
            }

            self.set_keyframe(start_time, to, None);

            return;
        }

        // The starting keyframe owns the easing for the following segment.
        self.set_keyframe(start_time, from, Some(easing));
        self.set_keyframe(start_time + duration, to, None);
    }

    /// Appends a quaternion tween that preserves its axis, direction and winding.
    pub fn add_rotation_tween(
        &mut self,
        start_time: f32,
        from: Quaternion,
        axis: Vector3,
        angle: f32,
        duration: f32,
        easing: Easing,
    ) {
        self.truncate_at(start_time);

        let from = normalized_quaternion(from);
        let to = normalized_quaternion(from * Quaternion::from_axis_angle(axis, angle));

        if duration == 0.0 {
            self.add_tween(
                start_time,
                TrackValue::Quaternion(from),
                TrackValue::Quaternion(to),
                duration,
                easing,
            );

            return;
        }

        self.set_keyframe_with_interpolation(
            start_time,
            TrackValue::Quaternion(from),
            Some(easing),
            TrackInterpolation::QuaternionAxisAngle { axis, angle },
        );
        self.set_keyframe(start_time + duration, TrackValue::Quaternion(to), None);
    }

    /// Returns all keyframes at `time` in insertion order.
    pub fn keyframes_at(&self, time: f32) -> &[Keyframe] {
        let start = self
            .keyframes
            .partition_point(|keyframe| keyframe.time < time);
        let end = self
            .keyframes
            .partition_point(|keyframe| keyframe.time <= time);

        &self.keyframes[start..end]
    }

    fn truncate_at(&mut self, time: f32) {
        let end = self
            .keyframes
            .partition_point(|keyframe| keyframe.time <= time);

        if end == self.keyframes.len() {
            return;
        }

        let value = self
            .sample(time)
            .expect("A truncated track must have a value.");

        if end > 0 {
            let original_end = self.keyframes[end - 1]
                .original_end
                .clone()
                .unwrap_or_else(|| {
                    let next = &self.keyframes[end];

                    (next.time, next.value.clone())
                });

            self.keyframes[end - 1].original_end = Some(original_end);
        }

        self.keyframes.truncate(end);
        self.set_keyframe(time, value, None);
    }

    fn set_keyframe(&mut self, time: f32, value: TrackValue, easing: Option<Easing>) {
        self.set_keyframe_with_interpolation(time, value, easing, TrackInterpolation::Value);
    }

    fn set_keyframe_with_interpolation(
        &mut self,
        time: f32,
        value: TrackValue,
        easing: Option<Easing>,
        interpolation: TrackInterpolation,
    ) {
        self.clear_current_tween_range();

        let value = self.target.clamp(value);

        if let Some(last) = self.keyframes.last_mut() {
            // Keyframes are appended in time order because runtime lookup assumes
            // the list is monotonic and can be searched with a simple binary walk.
            assert!(
                time >= last.time,
                "Keyframes must be appended in non-decreasing time order."
            );

            if time == last.time && easing.is_some() && last.value == value {
                // Share continuous endpoints; preserve both values for a jump.
                last.easing = easing;
                last.interpolation = interpolation;
                last.original_end = None;

                return;
            }
        }

        // Append a new keyframe. This is the common path for the first write and
        // for any later keyframe that advances time.
        self.keyframes.push(Keyframe {
            time,
            value,
            easing,
            interpolation,
            original_end: None,
        });
    }

    fn find_keyframes(&mut self, time: f32) -> (Option<&Keyframe>, Option<&Keyframe>) {
        if self.keyframes.is_empty() {
            return (None, None);
        }

        let (start, end) = self.current_tween_range;

        if start < end && start <= time && time < end {
            if start == 0.0 && end == self.keyframes[0].time {
                return (None, self.keyframes.first());
            }

            if start == self.keyframes.last().unwrap().time && end == f32::INFINITY {
                return (self.keyframes.last(), None);
            }

            let left = &self.keyframes[self.current_tween_start];
            let right = &self.keyframes[self.current_tween_start + 1];

            return (Some(left), Some(right));
        }

        self.clear_current_tween_range();

        let left = self
            .keyframes
            .partition_point(|keyframe| keyframe.time <= time);
        let left_index = left.checked_sub(1);
        let right_index = (left < self.keyframes.len()).then_some(left);

        match (left_index, right_index) {
            (None, Some(right)) if time >= 0.0 && self.keyframes[right].time > 0.0 => {
                self.current_tween_range = (0.0, self.keyframes[right].time);
            }
            (Some(left), None) if self.keyframes[left].time < f32::INFINITY => {
                self.current_tween_range = (self.keyframes[left].time, f32::INFINITY);
            }
            (Some(left), Some(right))
                if self.keyframes[left].easing.is_some()
                    && self.keyframes[left].time < self.keyframes[right].time =>
            {
                self.current_tween_range = (self.keyframes[left].time, self.keyframes[right].time);
                self.current_tween_start = left;
            }
            _ => {}
        }

        (
            left_index.map(|index| &self.keyframes[index]),
            right_index.map(|index| &self.keyframes[index]),
        )
    }

    fn clear_current_tween_range(&mut self) {
        self.current_tween_range = (0.0, 0.0);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TrackValue {
    Bool(bool),
    Enum(&'static str),
    U32(u32),
    I32(i32),
    F32(f32),
    Quad(Quad),
    Vector2(Vector2),
    Vector3(Vector3),
    Quaternion(Quaternion),
    Color(Color),
    Paint(Paint),
    String(String),
    CodeRanges(CodeRanges),
    LatexSelection(LatexSelection),
}

impl TrackValue {
    // Paint keeps independent color tracks and a discrete gradient track.
    pub(crate) const PAINT_GRADIENT_CHANNEL: u8 = 4;

    pub(crate) fn channels(&self) -> u8 {
        match self {
            Self::Vector2(_) => 2,
            Self::Vector3(_) => 3,
            Self::Quad(_) | Self::Color(_) => 4,
            Self::Paint(_) => Self::PAINT_GRADIENT_CHANNEL + 1,
            _ => 1,
        }
    }

    pub(crate) fn channel(&self, index: u8) -> f32 {
        match self {
            Self::Vector2(value) => [value.x, value.y][index as usize],
            Self::Vector3(value) => [value.x, value.y, value.z][index as usize],
            Self::Quad(value) => [value.a, value.b, value.c, value.d][index as usize],
            Self::Color(value) => value.rgba()[index as usize],
            Self::Paint(value) => value.color.rgba()[index as usize],
            _ => panic!("Only composite track values have channels."),
        }
    }

    pub(crate) fn with_channel(&self, value: &Self, index: u8) -> Self {
        match (self, value) {
            (Self::Vector2(current), Self::Vector2(next)) => {
                let mut result = *current;

                match index {
                    0 => result.x = next.x,
                    1 => result.y = next.y,
                    _ => unreachable!(),
                }

                Self::Vector2(result)
            }
            (Self::Vector3(current), Self::Vector3(next)) => {
                let mut result = *current;

                match index {
                    0 => result.x = next.x,
                    1 => result.y = next.y,
                    2 => result.z = next.z,
                    _ => unreachable!(),
                }

                Self::Vector3(result)
            }
            (Self::Quad(current), Self::Quad(next)) => {
                let mut result = *current;

                match index {
                    0 => result.a = next.a,
                    1 => result.b = next.b,
                    2 => result.c = next.c,
                    3 => result.d = next.d,
                    _ => unreachable!(),
                }

                Self::Quad(result)
            }
            (Self::Color(current), Self::Color(next)) => {
                let mut channels = current.rgba();

                channels[index as usize] = next.rgba()[index as usize];

                Self::Color(Color::from(channels))
            }
            (Self::Paint(current), Self::Paint(next)) => {
                let mut result = current.clone();

                if index == Self::PAINT_GRADIENT_CHANNEL {
                    result.gradient = next.gradient.clone();
                } else {
                    let mut rgba = result.color.rgba();

                    rgba[index as usize] = next.color.rgba()[index as usize];
                    result.color = rgba.into();
                }

                Self::Paint(result)
            }
            _ => panic!("Track values must have the same composite type."),
        }
    }

    pub(crate) fn changed_channels(&self, to: &Self) -> u8 {
        if self.channels() == 1 {
            return u8::from(self != to);
        }

        (0..self.channels()).fold(0, |mask, index| {
            mask | (u8::from(!self.same_channel(to, index)) << index)
        })
    }

    pub(crate) fn same_channel(&self, to: &Self, index: u8) -> bool {
        if let (Self::Paint(a), Self::Paint(b), Self::PAINT_GRADIENT_CHANNEL) = (self, to, index) {
            a.gradient == b.gradient
        } else {
            self.channel(index) == to.channel(index)
        }
    }

    pub(crate) fn add_difference(&self, from: &Self, to: &Self) -> Self {
        match (self, from, to) {
            (Self::F32(current), Self::F32(from), Self::F32(to)) => {
                Self::F32(current + (to - from))
            }
            (Self::Vector2(current), Self::Vector2(from), Self::Vector2(to)) => {
                Self::Vector2(*current + (*to - *from))
            }
            (Self::Vector3(current), Self::Vector3(from), Self::Vector3(to)) => {
                Self::Vector3(*current + (*to - *from))
            }
            (Self::I32(current), Self::I32(from), Self::I32(to)) => Self::I32(
                (*current as i64 + *to as i64 - *from as i64)
                    .try_into()
                    .expect("Integer increment overflow."),
            ),
            (Self::U32(current), Self::U32(from), Self::U32(to)) => Self::U32(
                (*current as i64 + *to as i64 - *from as i64)
                    .try_into()
                    .expect("Integer increment overflow."),
            ),
            (Self::Color(current), Self::Color(from), Self::Color(to)) => Self::Color(
                std::array::from_fn::<_, 4, _>(|i| {
                    current.rgba()[i] + to.rgba()[i] - from.rgba()[i]
                })
                .into(),
            ),
            (Self::Paint(current), Self::Paint(from), Self::Paint(to)) => {
                let Self::Color(color) = Self::Color(current.color)
                    .add_difference(&Self::Color(from.color), &Self::Color(to.color))
                else {
                    unreachable!()
                };

                Self::Paint(Paint {
                    color,
                    gradient: current.gradient.clone(),
                })
            }
            (Self::Quad(current), Self::Quad(from), Self::Quad(to)) => Self::Quad(Quad::new(
                current.a + to.a - from.a,
                current.b + to.b - from.b,
                current.c + to.c - from.c,
                current.d + to.d - from.d,
            )),
            _ => panic!("Relative tweens require scalar or vector values."),
        }
    }

    pub fn lerp(&self, to: &Self, t: f32) -> Self {
        match (self, to) {
            (Self::Bool(a), Self::Bool(b)) => {
                if t < 1.0 {
                    Self::Bool(*a)
                } else {
                    Self::Bool(*b)
                }
            }
            (Self::Enum(a), Self::Enum(b)) => {
                if t < 1.0 {
                    Self::Enum(a)
                } else {
                    Self::Enum(b)
                }
            }
            (Self::U32(a), Self::U32(b)) => Self::U32(
                (f64::from(*a) + (f64::from(*b) - f64::from(*a)) * f64::from(t)).round() as u32,
            ),
            (Self::I32(a), Self::I32(b)) => Self::I32(
                (f64::from(*a) + (f64::from(*b) - f64::from(*a)) * f64::from(t)).round() as i32,
            ),
            (Self::F32(a), Self::F32(b)) => Self::F32(a + (b - a) * t),
            (Self::Quad(a), Self::Quad(b)) => Self::Quad(a.lerp(*b, t)),
            (Self::Vector2(a), Self::Vector2(b)) => Self::Vector2(a + (b - a) * t),
            (Self::Vector3(a), Self::Vector3(b)) => Self::Vector3(a.lerp(*b, t)),
            (Self::Quaternion(a), Self::Quaternion(b)) => {
                let a = normalized_quaternion(*a);
                let b = normalized_quaternion(*b);

                Self::Quaternion(a.slerp(b, t).normalize())
            }
            (Self::Color(a), Self::Color(b)) => {
                let [ar, ag, ab, aa] = a.rgba();
                let [br, bg, bb, ba] = b.rgba();

                Self::Color(Color::new(
                    ar + (br - ar) * t,
                    ag + (bg - ag) * t,
                    ab + (bb - ab) * t,
                    aa + (ba - aa) * t,
                ))
            }
            (Self::Paint(a), Self::Paint(b)) => {
                let Self::Color(color) = Self::Color(a.color).lerp(&Self::Color(b.color), t) else {
                    unreachable!()
                };

                Self::Paint(Paint {
                    color,
                    gradient: if t < 1.0 { &a.gradient } else { &b.gradient }.clone(),
                })
            }
            (Self::CodeRanges(a), Self::CodeRanges(b)) => Self::CodeRanges(a.lerp(b, t)),
            (Self::LatexSelection(a), Self::LatexSelection(b)) => {
                Self::LatexSelection(a.lerp(b, t))
            }
            (Self::String(a), Self::String(b)) => {
                if t < 1.0 {
                    Self::String(a.clone())
                } else {
                    Self::String(b.clone())
                }
            }
            _ => panic!("Track values must have the same type."),
        }
    }
}

impl std::fmt::Display for TrackValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Bool(value) => write!(f, "{value}"),
            Self::Enum(value) => f.write_str(value),
            Self::U32(value) => write!(f, "{value}"),
            Self::I32(value) => write!(f, "{value}"),
            Self::F32(value) => write!(f, "{value:.2}"),
            Self::Quad(value) => write!(
                f,
                "[{:.2}, {:.2}, {:.2}, {:.2}]",
                value.a, value.b, value.c, value.d
            ),
            Self::Vector2(value) => write!(f, "[{:.2}, {:.2}]", value.x, value.y),
            Self::Vector3(v) => write!(f, "[{:.2}, {:.2}, {:.2}]", v.x, v.y, v.z),
            Self::Quaternion(v) => write!(f, "[{:.2}, {:.2}, {:.2}, {:.2}]", v.x, v.y, v.z, v.w),
            Self::Color(value) => {
                let [r, g, b, a] = value.rgba();

                write!(f, "[{r:.2}, {g:.2}, {b:.2}, {a:.2}]")
            }
            Self::Paint(value) => match &value.gradient {
                Some(gradient) => write!(f, "{gradient}"),
                None => write!(f, "{}", Self::Color(value.color)),
            },
            Self::String(value) => f.write_str(value),
            Self::CodeRanges(value) => write!(f, "{value}"),
            Self::LatexSelection(value) => write!(f, "{value}"),
        }
    }
}

/// Converts a component field value to and from its runtime track representation.
///
/// Every field marked with `#[track]` must implement this trait.
pub trait TrackValueType: Clone {
    /// Input accepted by the generated track tween method.
    type Input: Into<Self>;

    /// Editor choices exposed by this value type.
    const CHOICES: TrackChoices = TrackChoices::None;

    /// Converts this typed value into the value stored by an animation track.
    fn into_track_value(self) -> TrackValue;

    /// Converts an animation track value back into this typed value.
    fn from_track_value(value: TrackValue) -> Option<Self>;
}

/// Metadata supplied by an enum that can be used as a track value.
pub trait TrackEnum: TrackValueType {
    const VARIANTS: &'static [&'static str];
}

macro_rules! impl_track_value_type {
    ($type:ty, $variant:ident) => {
        impl TrackValueType for $type {
            type Input = $type;

            fn into_track_value(self) -> TrackValue {
                TrackValue::$variant(self)
            }

            fn from_track_value(value: TrackValue) -> Option<Self> {
                match value {
                    TrackValue::$variant(value) => Some(value),
                    _ => None,
                }
            }
        }
    };
}

impl_track_value_type!(bool, Bool);
impl_track_value_type!(u32, U32);
impl_track_value_type!(i32, I32);
impl_track_value_type!(f32, F32);
impl_track_value_type!(Quad, Quad);
impl_track_value_type!(Vector2, Vector2);
impl_track_value_type!(Color, Color);
impl_track_value_type!(Paint, Paint);
impl_track_value_type!(Vector3, Vector3);
impl_track_value_type!(Quaternion, Quaternion);
impl_track_value_type!(String, String);
impl_track_value_type!(CodeRanges, CodeRanges);
impl_track_value_type!(LatexSelection, LatexSelection);

/// Typed interface for updating a single tracked component field.
#[derive(Clone)]
pub struct TrackHandle<T: TrackValueType> {
    world: SceneWorld,
    entity: hecs::Entity,
    type_id: std::any::TypeId,
    info: &'static TrackInfo,
    get: fn(&hecs::World, hecs::Entity) -> T,
    replace: fn(&mut hecs::World, hecs::Entity, T) -> T,
    animator: AnimatorHandle,
}

struct StandaloneTrackValue(TrackValue);

static STANDALONE_TRACK_INFO: TrackInfo = TrackInfo {
    id: 0,
    name: "value",
    documentation: "Tracked value.",
    limits: TrackLimits::None,
    choices: TrackChoices::None,
    get: |world, entity| {
        world
            .get::<&StandaloneTrackValue>(entity)
            .expect("Standalone track must contain its value.")
            .0
            .clone()
    },
    set: |world, entity, value| {
        world
            .get::<&mut StandaloneTrackValue>(entity)
            .expect("Standalone track must contain its value.")
            .0 = value;
    },
};

static STANDALONE_TRACKABLE_INFO: TrackableInfo = TrackableInfo {
    name: "Standalone Track",
    type_id: || std::any::TypeId::of::<StandaloneTrackValue>(),
    get: || std::slice::from_ref(&STANDALONE_TRACK_INFO),
};

fn standalone_trackables(_: &hecs::World, _: hecs::Entity) -> &'static [TrackableInfo] {
    std::slice::from_ref(&STANDALONE_TRACKABLE_INFO)
}

pub(crate) fn standalone_value(
    world: &SceneWorld,
    animator: &AnimatorHandle,
    initial: TrackValue,
    entity: Option<hecs::Entity>,
) -> (hecs::Entity, TrackTarget) {
    animator.assert_finite_scope();

    let mut node = TreeNode::default();

    node.activate(0.0);

    let bundle = (
        StandaloneTrackValue(initial),
        Animation::default(),
        Inspection::new("StandaloneTrack", standalone_trackables),
        node,
    );
    let entity = if let Some(entity) = entity {
        world.borrow_mut().spawn_at(entity, bundle);

        entity
    } else {
        world.borrow_mut().spawn(bundle)
    };

    (
        entity,
        TrackTarget::property(
            std::any::TypeId::of::<StandaloneTrackValue>(),
            &STANDALONE_TRACK_INFO,
        ),
    )
}

pub(crate) fn standalone_track<T: TrackValueType>(
    world: SceneWorld,
    animator: AnimatorHandle,
    initial: T,
) -> TrackHandle<T> {
    let (entity, _) = standalone_value(&world, &animator, initial.into_track_value(), None);

    TrackHandle::new(
        world,
        entity,
        std::any::TypeId::of::<StandaloneTrackValue>(),
        &STANDALONE_TRACK_INFO,
        |world, entity| {
            T::from_track_value((STANDALONE_TRACK_INFO.get)(world, entity))
                .expect("Standalone track value type must remain consistent.")
        },
        |world, entity, value| {
            let old = (STANDALONE_TRACK_INFO.get)(world, entity);

            (STANDALONE_TRACK_INFO.set)(world, entity, value.into_track_value());

            T::from_track_value(old).expect("Standalone track value type must remain consistent.")
        },
        animator,
    )
}

impl<T: TrackValueType> TrackHandle<T> {
    /// Creates a typed handle using generated component accessors.
    pub fn new(
        world: SceneWorld,
        entity: hecs::Entity,
        type_id: std::any::TypeId,
        info: &'static TrackInfo,
        get: fn(&hecs::World, hecs::Entity) -> T,
        replace: fn(&mut hecs::World, hecs::Entity, T) -> T,
        animator: AnimatorHandle,
    ) -> Self {
        Self {
            world,
            entity,
            type_id,
            info,
            get,
            replace,
            animator,
        }
    }

    /// Returns the current component field value without creating a tween.
    pub fn get(&self) -> T {
        let world = self.world.borrow();

        self.clamp((self.get)(&world, self.entity))
    }

    /// Runs a callback after animation tracks on every scene evaluation.
    pub fn signal(&self, callback: impl FnMut(Self, SignalFrame) + 'static) -> SignalHandle
    where
        T: 'static,
    {
        let track = self.clone();
        let mut callback = callback;

        self.animator
            .signal(self.entity, move |frame| callback(track.clone(), frame))
    }

    /// Writes the current value without creating a tween.
    pub fn set(&self, value: T) {
        let value = self.clamp(value);
        let old_value = {
            let mut world = self.world.borrow_mut();

            (self.replace)(&mut world, self.entity, value)
        };

        self.animator.record_signal_override(
            self.entity,
            self.type_id,
            self.info,
            old_value.into_track_value(),
        );
    }

    /// Creates a tween from the current value to a target value.
    pub fn to(&self, value: T) -> Tween {
        self.set_for(value)
    }

    /// Sets the field target for a generated object-specific tween.
    #[doc(hidden)]
    pub fn set_for<Object>(&self, value: T) -> Tween<Object> {
        self.animator.assert_timeline_mutation();

        let value = self.clamp(value);
        let old_value = {
            let mut world = self.world.borrow_mut();

            (self.replace)(&mut world, self.entity, value.clone())
        };

        self.tween(old_value, value).implicit()
    }

    #[doc(hidden)]
    pub fn update(&self, update: impl FnOnce(T) -> T) -> Tween {
        self.update_for(update)
    }

    /// Updates the field target for a generated object-specific tween.
    #[doc(hidden)]
    pub fn update_for<Object>(&self, update: impl FnOnce(T) -> T) -> Tween<Object> {
        self.animator.assert_timeline_mutation();

        let (old_value, new_value) = {
            let world = self.world.borrow();
            let old_value = (self.get)(&world, self.entity);
            let new_value = self.clamp(update(old_value.clone()));

            drop(world);

            let mut world = self.world.borrow_mut();

            (self.replace)(&mut world, self.entity, new_value.clone());

            (old_value, new_value)
        };

        self.tween(old_value, new_value).implicit()
    }

    /// Creates a tween from an explicit starting value to a target value.
    pub fn from(&self, from: T, to: T) -> Tween {
        self.from_for(from, to)
    }

    /// Creates an object-specific tween from explicit values.
    #[doc(hidden)]
    pub fn from_for<Object>(&self, from: T, to: T) -> Tween<Object> {
        self.animator.assert_timeline_mutation();

        let from = self.clamp(from);
        let to = self.clamp(to);
        let mut world = self.world.borrow_mut();

        (self.replace)(&mut world, self.entity, to.clone());

        drop(world);

        self.tween(from, to)
    }

    fn tween<Object>(&self, from: T, to: T) -> Tween<Object> {
        Tween::new(
            std::rc::Rc::clone(&self.world),
            self.entity,
            self.type_id,
            self.info,
            from.into_track_value(),
            to.into_track_value(),
            self.animator.clone(),
        )
    }

    fn clamp(&self, value: T) -> T {
        T::from_track_value(self.info.clamp(value.into_track_value()))
            .expect("Track limits must preserve the field value type.")
    }
}

macro_rules! impl_track_by {
    ($($type:ty),+ $(,)?) => {
        $(
            impl TrackHandle<$type> {
                /// Creates a tween relative to the current target value.
                pub fn by(&self, delta: $type) -> Tween {
                    self.update(|value| value + delta).relative(u8::MAX)
                }
            }
        )+
    };
}

impl_track_by!(f32, Vector2, Vector3);

impl TrackHandle<Quaternion> {
    /// Sets an absolute local axis-angle rotation.
    #[doc(hidden)]
    pub fn rotate_to_axis_for<Object>(&self, axis: Vector3, angle: f32) -> Tween<Object> {
        self.animator.assert_timeline_mutation();

        assert!(
            axis.is_finite() && axis.length_squared() > f32::EPSILON,
            "Rotation axis must be finite and non-zero."
        );
        assert!(angle.is_finite(), "Rotation angle must be finite.");

        let from = normalized_quaternion(self.get());
        let to = normalized_quaternion(Quaternion::from_axis_angle(axis.normalize(), angle));
        let mut world = self.world.borrow_mut();

        (self.replace)(&mut world, self.entity, to);
        self.tween(from, to)
    }

    /// Sets one local XYZ Euler angle while preserving the other two.
    #[doc(hidden)]
    pub fn rotate_to_for<Object>(&self, axis: Vector3, angle: f32) -> Tween<Object> {
        self.update_for(|rotation| quaternion_with_euler_axis(rotation, axis, angle))
    }

    /// Creates a local axis-angle rotation that preserves direction and winding.
    #[doc(hidden)]
    pub fn rotate_for<Object>(&self, axis: Vector3, angle: f32) -> Tween<Object> {
        self.animator.assert_timeline_mutation();

        let from = normalized_quaternion(self.get());

        assert!(
            axis.is_finite() && axis.length_squared() > f32::EPSILON,
            "Rotation axis must be finite and non-zero."
        );
        assert!(angle.is_finite(), "Rotation angle must be finite.");

        let axis = axis.normalize();
        let to = normalized_quaternion(from * Quaternion::from_axis_angle(axis, angle));

        {
            let mut world = self.world.borrow_mut();

            (self.replace)(&mut world, self.entity, to);
        }

        Tween::new_rotation(
            std::rc::Rc::clone(&self.world),
            self.entity,
            self.type_id,
            self.info,
            from,
            axis,
            angle,
            self.animator.clone(),
        )
    }
}

/// Describes a typed trackable property that can be animated on a compatible object.
#[derive(Clone, Copy)]
pub struct TrackProperty<T: TrackValueType> {
    type_id: std::any::TypeId,
    info: &'static TrackInfo,
    get: fn(&hecs::World, hecs::Entity) -> T,
    replace: fn(&mut hecs::World, hecs::Entity, T) -> T,
}

impl<T: TrackValueType> TrackProperty<T> {
    /// Creates metadata for a typed trackable property.
    pub const fn new(
        type_id: std::any::TypeId,
        info: &'static TrackInfo,
        get: fn(&hecs::World, hecs::Entity) -> T,
        replace: fn(&mut hecs::World, hecs::Entity, T) -> T,
    ) -> Self {
        Self {
            type_id,
            info,
            get,
            replace,
        }
    }

    pub(crate) const fn type_id(&self) -> std::any::TypeId {
        self.type_id
    }

    pub(crate) const fn info(&self) -> &'static TrackInfo {
        self.info
    }

    /// Creates a typed field handle for an object entity.
    pub fn handle(
        self,
        world: SceneWorld,
        entity: hecs::Entity,
        animator: AnimatorHandle,
    ) -> TrackHandle<T> {
        TrackHandle::new(
            world,
            entity,
            self.type_id,
            self.info,
            self.get,
            self.replace,
            animator,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, kinematic_macros::Trackable)]
    #[trackable(name = "Bounded Values")]
    struct BoundedValues {
        #[track(min = 0.0, max = 1.0)]
        float: f32,
        #[track(min = -10)]
        signed: i32,
        #[track(max = 100)]
        unsigned: u32,
    }

    static TEST_TRACK_INFO: TrackInfo = TrackInfo {
        id: 0,
        name: "value",
        documentation: "Tracked value.",
        limits: TrackLimits::None,
        choices: TrackChoices::None,
        get: |_, _| TrackValue::F32(0.0),
        set: |_, _, _| {},
    };

    static BOUNDED_TRACK_INFO: TrackInfo = TrackInfo {
        id: 0,
        name: "value",
        documentation: "Tracked value.",
        limits: TrackLimits::F32 {
            min: Some(0.0),
            max: Some(1.0),
        },
        choices: TrackChoices::None,
        get: |world, entity| TrackValue::F32(*world.get::<&f32>(entity).unwrap()),
        set: |world, entity, value| {
            if let TrackValue::F32(value) = value {
                *world.get::<&mut f32>(entity).unwrap() = value;
            }
        },
    };

    #[test]
    fn generated_track_limits_clamp_every_numeric_type() {
        let mut world = hecs::World::new();
        let entity = world.spawn((BoundedValues {
            float: 0.5,
            signed: 0,
            unsigned: 50,
        },));

        (BoundedValues::track(0).set)(&world, entity, TrackValue::F32(2.0));
        (BoundedValues::track(1).set)(&world, entity, TrackValue::I32(-20));
        (BoundedValues::track(2).set)(&world, entity, TrackValue::U32(200));

        let values = world.get::<&BoundedValues>(entity).unwrap();

        assert_eq!(values.float, 1.0);
        assert_eq!(values.signed, -10);
        assert_eq!(values.unsigned, 100);
    }

    #[test]
    fn bounded_track_clamps_endpoints_and_interpolation_overshoot() {
        let mut track = Track::new(&BOUNDED_TRACK_INFO);

        track.add_tween(
            0.0,
            TrackValue::F32(-1.0),
            TrackValue::F32(2.0),
            1.0,
            Easing::OutBack,
        );

        assert_eq!(track.sample(0.0), Some(TrackValue::F32(0.0)));
        assert_eq!(track.sample(0.8), Some(TrackValue::F32(1.0)));
        assert_eq!(track.sample(1.0), Some(TrackValue::F32(1.0)));
    }

    #[test]
    fn caches_the_current_tween_range() {
        let mut track = tween_track();
        let _ = track.find_keyframes(5.0);

        assert_eq!(track.current_tween_range, (0.0, 10.0));

        let _ = track.find_keyframes(8.0);

        assert_eq!(track.current_tween_range, (0.0, 10.0));

        let _ = track.find_keyframes(15.0);

        assert_eq!(track.current_tween_range, (10.0, 20.0));

        let _ = track.find_keyframes(5.0);

        assert_eq!(track.current_tween_range, (0.0, 10.0));
    }

    #[test]
    fn caches_the_range_before_the_first_keyframe() {
        let mut track = offset_tween_track();
        let (left, right) = track.find_keyframes(1.0);

        assert!(left.is_none());
        assert_eq!(right.unwrap().time, 3.0);
        assert_eq!(track.current_tween_range, (0.0, 3.0));

        let (left, right) = track.find_keyframes(2.0);

        assert!(left.is_none());
        assert_eq!(right.unwrap().time, 3.0);
        assert_eq!(track.current_tween_range, (0.0, 3.0));
    }

    #[test]
    fn caches_the_range_after_the_last_keyframe() {
        let mut track = tween_track();
        let (left, right) = track.find_keyframes(25.0);

        assert_eq!(left.unwrap().time, 20.0);
        assert!(right.is_none());
        assert_eq!(track.current_tween_range, (20.0, f32::INFINITY));

        let (left, right) = track.find_keyframes(30.0);

        assert_eq!(left.unwrap().time, 20.0);
        assert!(right.is_none());
        assert_eq!(track.current_tween_range, (20.0, f32::INFINITY));
    }

    #[test]
    fn invalidates_the_cached_tween_range_when_adding_a_keyframe() {
        let mut track = tween_track();
        let _ = track.find_keyframes(5.0);

        assert_eq!(track.current_tween_range, (0.0, 10.0));

        track.set_keyframe(30.0, TrackValue::F32(30.0), None);

        assert_eq!(track.current_tween_range, (0.0, 0.0));
    }

    #[test]
    fn instant_keyframe_preserves_the_tween_ending_at_the_same_time() {
        let mut track = Track::new(&TEST_TRACK_INFO);

        track.add_tween(
            0.0,
            TrackValue::F32(0.0),
            TrackValue::F32(1.0),
            1.0,
            Easing::Linear,
        );
        track.add_tween(
            1.0,
            TrackValue::F32(1.0),
            TrackValue::F32(0.0),
            0.0,
            Easing::Linear,
        );

        let (left, right) = track.find_keyframes(0.5);

        assert_eq!(left.unwrap().value, TrackValue::F32(0.0));
        assert_eq!(right.unwrap().value, TrackValue::F32(1.0));

        let coincident = track.keyframes_at(1.0);

        assert_eq!(coincident.len(), 2);
        assert_eq!(coincident[0].value, TrackValue::F32(1.0));
        assert_eq!(coincident[1].value, TrackValue::F32(0.0));

        let (left, right) = track.find_keyframes(1.0);

        assert_eq!(left.unwrap().value, TrackValue::F32(0.0));
        assert!(right.is_none());
    }

    #[test]
    fn vector3_tracks_lerp_and_convert() {
        let a = Vector3::new(2.0, 4.0, -2.0).into_track_value();
        let b = Vector3::new(10.0, -4.0, 6.0).into_track_value();

        assert_eq!(
            Vector3::from_track_value(a.lerp(&b, 0.25)),
            Some(Vector3::new(4.0, 2.0, 0.0))
        );
    }

    #[test]
    fn quaternion_tracks_slerp_normalize_and_take_the_short_path() {
        let a = Quaternion::IDENTITY;
        let b = Quaternion::from_rotation_y(std::f32::consts::FRAC_PI_2);

        for target in [b, -b, b * 2.0] {
            let value = a.into_track_value().lerp(&target.into_track_value(), 0.5);
            let q = Quaternion::from_track_value(value).unwrap();

            assert!((q.length() - 1.0).abs() < 1e-6);
            assert!(q.abs_diff_eq(
                Quaternion::from_rotation_y(std::f32::consts::FRAC_PI_4),
                1e-6
            ));
        }

        let same = b.into_track_value().lerp(&(-b).into_track_value(), 0.5);

        assert!(
            Quaternion::from_track_value(same)
                .unwrap()
                .abs_diff_eq(b, 1e-6)
        );
    }

    #[test]
    fn interpolates_vector_values() {
        let value = TrackValue::Vector2(Vector2::ZERO)
            .lerp(&TrackValue::Vector2(Vector2::new(10.0, 20.0)), 0.5);

        assert!(matches!(value, TrackValue::Vector2(vector) if vector == Vector2::new(5.0, 10.0)));
    }

    #[test]
    fn interpolates_quad_values() {
        let value = TrackValue::Quad(Quad::new(0.0, 10.0, 20.0, 30.0))
            .lerp(&TrackValue::Quad(Quad::new(10.0, 20.0, 30.0, 40.0)), 0.5);

        assert_eq!(value, TrackValue::Quad(Quad::new(5.0, 15.0, 25.0, 35.0)));
    }

    #[test]
    fn interpolates_color_values() {
        let value = TrackValue::Color(Color::new(0.0, 0.0, 0.0, 0.0))
            .lerp(&TrackValue::Color(Color::new(1.0, 0.5, 0.25, 1.0)), 0.5);

        assert_eq!(value, TrackValue::Color(Color::new(0.5, 0.25, 0.125, 0.5)));
    }

    #[test]
    fn string_values_change_at_the_segment_end() {
        let from = TrackValue::String("Source!".to_owned());
        let to = TrackValue::String("Aé🦀!".to_owned());

        assert_eq!(from.lerp(&to, 0.0), from);
        assert_eq!(from.lerp(&to, 0.5), from);
        assert_eq!(from.lerp(&to, 1.0), to);
    }

    #[test]
    fn interpolates_bool_values_at_the_segment_end() {
        let from = TrackValue::Bool(false);
        let to = TrackValue::Bool(true);

        assert_eq!(from.lerp(&to, 0.0), from);
        assert_eq!(from.lerp(&to, 0.5), from);
        assert_eq!(from.lerp(&to, 0.999), from);
        assert_eq!(from.lerp(&to, 1.0), to);
    }

    #[test]
    fn interpolates_u32_values_to_the_nearest_integer() {
        let from = TrackValue::U32(10);
        let to = TrackValue::U32(20);

        assert_eq!(from.lerp(&to, 0.55), TrackValue::U32(16));
        assert_eq!(from.lerp(&to, 1.0), to);
    }

    #[test]
    fn interpolates_i32_values_to_the_nearest_integer() {
        let from = TrackValue::I32(-10);
        let to = TrackValue::I32(10);

        assert_eq!(from.lerp(&to, 0.25), TrackValue::I32(-5));
        assert_eq!(from.lerp(&to, 0.53), TrackValue::I32(1));
        assert_eq!(from.lerp(&to, 1.0), to);
    }

    fn tween_track() -> Track {
        let mut track = Track::new(&TEST_TRACK_INFO);

        track.set_keyframe(0.0, TrackValue::F32(0.0), Some(Easing::Linear));
        track.set_keyframe(10.0, TrackValue::F32(10.0), Some(Easing::Linear));
        track.set_keyframe(20.0, TrackValue::F32(20.0), None);

        track
    }

    fn offset_tween_track() -> Track {
        let mut track = Track::new(&TEST_TRACK_INFO);

        track.set_keyframe(3.0, TrackValue::F32(3.0), Some(Easing::Linear));
        track.set_keyframe(10.0, TrackValue::F32(10.0), None);

        track
    }

    #[test]
    fn sample_evaluates_without_writing_to_the_world() {
        let track = tween_track();
        let mut world = hecs::World::new();
        let entity = world.spawn((0.0_f32,));

        assert_eq!(track.sample(5.0), Some(TrackValue::F32(5.0)));
        assert_eq!(*world.get::<&f32>(entity).unwrap(), 0.0);
    }
}

#[derive(Debug)]
pub struct TrackInfo {
    /// Stable track id inside the component type.
    pub id: TrackId,
    /// Human-readable field name used by tooling and debugging.
    pub name: &'static str,
    /// Field documentation shared by Lua definitions and editor assistance.
    pub documentation: &'static str,
    /// Optional numeric bounds shared by animation and editing.
    pub limits: TrackLimits,
    /// Optional choices presented by editor controls.
    pub choices: TrackChoices,
    /// Reads the current value of the tracked field.
    pub get: TrackGetter,
    /// Writes an interpolated value back to the field.
    pub set: TrackSetter,
}

/// Choices available for a tracked field in the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackChoices {
    None,
    Enum(&'static [&'static str]),
}

impl TrackInfo {
    /// Restricts a runtime value to this track's numeric bounds.
    pub fn clamp(&self, value: TrackValue) -> TrackValue {
        self.limits.clamp(value)
    }
}

impl TrackLimits {
    pub(crate) fn clamp(self, value: TrackValue) -> TrackValue {
        match (value, self) {
            (TrackValue::F32(value), TrackLimits::F32 { min, max }) => {
                TrackValue::F32(clamp_numeric(value, min, max))
            }
            (TrackValue::I32(value), TrackLimits::I32 { min, max }) => {
                TrackValue::I32(clamp_numeric(value, min, max))
            }
            (TrackValue::U32(value), TrackLimits::U32 { min, max }) => {
                TrackValue::U32(clamp_numeric(value, min, max))
            }
            (value, _) => value,
        }
    }
}

fn clamp_numeric<T: PartialOrd>(mut value: T, min: Option<T>, max: Option<T>) -> T {
    if let Some(min) = min
        && value < min
    {
        value = min;
    }

    if let Some(max) = max
        && value > max
    {
        value = max;
    }

    value
}

/// Optional bounds for a numeric track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrackLimits {
    /// An unbounded track.
    None,

    /// Bounds for an `f32` track.
    F32 { min: Option<f32>, max: Option<f32> },

    /// Bounds for an `i32` track.
    I32 { min: Option<i32>, max: Option<i32> },

    /// Bounds for a `u32` track.
    U32 { min: Option<u32>, max: Option<u32> },
}

/// Metadata for a component that exposes one or more tracked fields.
#[derive(Clone, Copy)]
pub struct TrackableInfo {
    /// Explicit display name of the trackable component.
    pub name: &'static str,
    /// Returns the runtime type id of the trackable component.
    pub type_id: fn() -> std::any::TypeId,
    /// Returns the static list of tracked fields for the component.
    pub get: fn() -> &'static [TrackInfo],
}

/// Trait implemented by types that expose animatable fields.
pub trait Trackable {
    /// Internal field layer added to generated object handlers.
    type HandlerFields<Next: HandlerContext>: HandlerContext<Object = Next::Object>;

    /// Builds this component's tracked fields around the next handler layer.
    fn handler_fields<Next: HandlerContext>(
        world: SceneWorld,
        entity: hecs::Entity,
        animator: AnimatorHandle,
        next: Next,
    ) -> Self::HandlerFields<Next>;

    /// Returns metadata for a tracked field id.
    fn track(id: TrackId) -> &'static TrackInfo;

    /// Returns metadata for the whole trackable component.
    fn info() -> &'static TrackableInfo;
}

/// Interprets invalid rotations as identity and normalizes valid rotations.
pub(crate) fn normalized_quaternion(value: Quaternion) -> Quaternion {
    if value.is_finite() && value.length_squared() > f32::EPSILON {
        value.normalize()
    } else {
        Quaternion::IDENTITY
    }
}

pub(crate) fn quaternion_with_euler_axis(
    value: Quaternion,
    axis: Vector3,
    angle: f32,
) -> Quaternion {
    assert!(angle.is_finite(), "Rotation angle must be finite.");

    let (mut x, mut y, mut z) = normalized_quaternion(value).to_euler(glam::EulerRot::XYZ);

    if axis == Vector3::X {
        x = angle;
    } else if axis == Vector3::Y {
        y = angle;
    } else if axis == Vector3::Z {
        z = angle;
    } else {
        panic!("Euler rotation axis must be X, Y, or Z.");
    }

    normalized_quaternion(Quaternion::from_euler(glam::EulerRot::XYZ, x, y, z))
}
