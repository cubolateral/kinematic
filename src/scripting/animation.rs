use super::runtime::{LuaTrack, ObjectHandle, duration, engine, parse_easing};
use crate::core::{Task, TrackValue};
use mlua::{Lua, Result, Table, UserData, UserDataMethods, Value};

pub(super) struct LuaTrajectory(pub crate::core::trajectory::TrajectoryView);
impl UserData for LuaTrajectory {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        use super::value::ValueHandle;
        use mlua::UserDataRef;

        methods.add_method("length", |_, this, ()| Ok(this.0.length()));
        methods.add_method("origin", |_, this, ()| {
            Ok(ValueHandle(TrackValue::Vector2(this.0.origin())))
        });
        methods.add_method("scale", |_, this, ()| {
            Ok(ValueHandle(TrackValue::Vector2(this.0.scale())))
        });
        methods.add_method(
            "to_local",
            |_,
             this,
             (origin, scale): (
                Option<UserDataRef<ValueHandle>>,
                Option<UserDataRef<ValueHandle>>,
            )| {
                let read_vec2 = |value: Option<UserDataRef<ValueHandle>>, name| {
                    value
                        .map(|value| match value.0 {
                            TrackValue::Vector2(vector) => Ok(vector),
                            _ => Err(mlua::Error::runtime(format!(
                                "Trajectory {name} must be a vec2."
                            ))),
                        })
                        .transpose()
                };
                this.0
                    .to_local(read_vec2(origin, "origin")?, read_vec2(scale, "scale")?)
                    .map(Self)
                    .map_err(mlua::Error::runtime)
            },
        );
        for (name, tangent) in [("point", false), ("tangent", true)] {
            methods.add_method(name, move |_, this, t: f32| {
                if !t.is_finite() {
                    return Err(mlua::Error::runtime("Progress must be finite."));
                }
                let value = if tangent {
                    this.0.tangent(t.clamp(0.0, 1.0))
                } else {
                    this.0.point(t).unwrap_or(glam::Vec2::ZERO)
                };
                Ok(super::value::ValueHandle(TrackValue::Vector2(value)))
            });
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Operation {
    To,
    By,
    From,
}

#[derive(Clone)]
struct Destination {
    property: LuaTrack,
    start: Option<TrackValue>,
    finish: TrackValue,
    operation: Operation,
    mask: u8,
    instant: bool,
    rotation: Option<(glam::Vec3, f32)>,
}

impl Destination {
    fn parse(
        lua: &Lua,
        property: LuaTrack,
        from: Option<Value>,
        to: Value,
        operation: Operation,
    ) -> Result<Self> {
        let start = from
            .map(|value| property.parse_value(lua, value, true))
            .transpose()?;
        let finish = property.parse_value(lua, to, operation != Operation::By)?;
        let mut mask = property.mask()?;

        if operation == Operation::By {
            match &finish {
                TrackValue::Paint(paint) => {
                    if paint.gradient.is_some() && property.channel.is_none() {
                        return Err(mlua::Error::runtime(
                            "By requires a solid color or numeric channel.",
                        ));
                    }

                    mask &= (1 << TrackValue::PAINT_GRADIENT_CHANNEL) - 1;
                }
                TrackValue::F32(_)
                | TrackValue::I32(_)
                | TrackValue::U32(_)
                | TrackValue::Vector2(_)
                | TrackValue::Vector3(_)
                | TrackValue::Color(_)
                | TrackValue::Quad(_) => (),
                _ => {
                    return Err(mlua::Error::runtime(
                        "By requires a numeric track or channel.",
                    ));
                }
            }
        }

        Ok(Self {
            property,
            start,
            finish,
            operation,
            mask,
            instant: false,
            rotation: None,
        })
    }
}

#[derive(Clone)]
pub(crate) struct AnimationDefinition {
    pub(super) object: ObjectHandle,
    trajectory: Option<crate::core::trajectory::TrajectoryView>,
    destinations: Vec<Destination>,
    delay: f32,
    code_action: Option<super::code::CodeAction>,
}

pub(super) fn channel(value: &TrackValue, name: &str) -> Result<u8> {
    let names: &[&str] = match value {
        TrackValue::Vector2(_) => &["x", "y"],
        TrackValue::Vector3(_) => &["x", "y", "z"],

        TrackValue::Color(_) | TrackValue::Paint(_) => &["r", "g", "b", "a"],
        TrackValue::Quad(_) => &["a", "b", "c", "d"],
        _ => &[],
    };

    names
        .iter()
        .position(|v| *v == name)
        .map(|i| i as u8)
        .ok_or_else(|| {
            mlua::Error::runtime(format!("Unknown channel '{name}' for this value type."))
        })
}

// Resolve declarations before applying them, so overlaps never depend on table order.
fn properties(
    object: &ObjectHandle,
    table: Table,
    uniforms: bool,
) -> Result<Vec<(LuaTrack, Value)>> {
    let mut result = Vec::new();

    for pair in table.pairs::<String, Value>() {
        let (name, value) = pair?;

        if !uniforms && name == "uniforms" {
            let Value::Table(table) = value else {
                return Err(mlua::Error::runtime("Uniforms must be a table."));
            };

            result.extend(properties(object, table, true)?);

            continue;
        }

        let property = if uniforms {
            object.uniform(&name)?
        } else {
            object.track(&name)?
        };

        if let Value::Table(table) = &value
            && property.channel.is_none()
            && table
                .clone()
                .pairs::<Value, Value>()
                .any(|entry| matches!(entry, Ok((Value::String(_), _))))
        {
            for pair in table.clone().pairs::<String, Value>() {
                let (name, value) = pair?;
                let channel = channel(&property.expected()?, &name)?;

                result.push((property.clone().with_channel(channel), value));
            }
        } else {
            result.push((property, value));
        }
    }

    let mut masks: Vec<(crate::core::TrackStorage, u8)> = Vec::new();

    for (property, _) in &result {
        let mask = binding_mask(property)?;

        if masks
            .iter()
            .any(|(target, previous)| target.same(&property.target) && previous & mask != 0)
        {
            return Err(mlua::Error::runtime(
                "Overlapping track or channel declarations.",
            ));
        }

        masks.push((property.target.clone(), mask));
    }

    Ok(result)
}

fn binding_mask(property: &LuaTrack) -> Result<u8> {
    property.mask()
}

pub(super) fn configure(lua: &Lua, object: &ObjectHandle, options: &Table) -> Result<()> {
    let fields = lua.create_table()?;

    for pair in options.clone().pairs::<String, Value>() {
        let (name, value) = pair?;

        if name != "id" && name != "name" && !super::resources::reserved(&name) {
            fields.set(name, value)?;
        }
    }

    let resolved = properties(object, fields, false)?;

    for (property, value) in resolved {
        property.initialize(lua, value)?;
    }

    let runtime = object.runtime()?;
    let world = runtime.world.borrow();
    let world = world.borrow();

    if let Ok(camera) = world.get::<&crate::core::components::Camera3D>(object.entity) {
        camera.validate().map_err(mlua::Error::runtime)?;
    }

    Ok(())
}

fn pair(value: Value) -> Result<(Value, Value)> {
    let Value::Table(table) = value else {
        return Err(mlua::Error::runtime(
            "From requires a pair {start, finish}.",
        ));
    };
    let entries = table
        .clone()
        .pairs::<Value, Value>()
        .collect::<Result<Vec<_>>>()?;

    if entries.len() != 2
        || entries
            .iter()
            .any(|(k, _)| !matches!(k, Value::Integer(1 | 2)))
    {
        return Err(mlua::Error::runtime(
            "From requires exactly two indexed values.",
        ));
    }

    let start = table.raw_get::<Value>(1)?;
    let finish = table.raw_get::<Value>(2)?;

    if start.is_nil() || finish.is_nil() {
        return Err(mlua::Error::runtime("From pairs cannot omit an endpoint."));
    }

    Ok((start, finish))
}

impl AnimationDefinition {
    fn new(object: ObjectHandle) -> Self {
        Self {
            object,
            destinations: Vec::new(),
            delay: 0.0,
            trajectory: None,
            code_action: None,
        }
    }

    pub(super) fn along(
        property: LuaTrack,
        curve: crate::core::trajectory::TrajectoryView,
    ) -> Result<Self> {
        property.object.runtime()?.construction()?;
        if property.channel.is_some() || !matches!(property.expected()?, TrackValue::Vector2(_)) {
            return Err(mlua::Error::runtime("Along requires a vec2 track."));
        }
        let mut animation = Self::new(property.object.clone());
        if curve.curve.vertices.len() >= 2 {
            let from = curve.convert_point(curve.curve.vertices.first().unwrap().point);
            let to = curve.convert_point(curve.curve.vertices.last().unwrap().point);
            animation.destinations.push(Destination {
                property,
                start: Some(TrackValue::Vector2(from)),
                finish: TrackValue::Vector2(to),
                operation: Operation::To,
                mask: 3,
                instant: false,
                rotation: None,
            });
        }
        animation.trajectory = Some(curve);
        Ok(animation)
    }

    pub(super) fn code(object: ObjectHandle, action: super::code::CodeAction) -> Self {
        Self {
            object,
            destinations: Vec::new(),
            delay: 0.0,
            trajectory: None,
            code_action: Some(action),
        }
    }

    pub(super) fn fields(
        lua: &Lua,
        object: ObjectHandle,
        table: Table,
        operation: Operation,
    ) -> Result<Self> {
        object.runtime()?.construction()?;

        let mut result = Self::new(object);

        for (property, value) in properties(&result.object, table, false)? {
            let (start, value) = if operation == Operation::From {
                let (start, value) = pair(value)?;
                (Some(start), value)
            } else {
                (None, value)
            };

            result
                .destinations
                .push(Destination::parse(lua, property, start, value, operation)?);
        }

        Ok(result)
    }

    pub(super) fn property(
        lua: &Lua,
        property: LuaTrack,
        from: Option<Value>,
        value: Value,
        operation: Operation,
    ) -> Result<Self> {
        property.object.runtime()?.construction()?;

        let object = property.object.clone();
        let mut result = Self::new(object);
        result
            .destinations
            .push(Destination::parse(lua, property, from, value, operation)?);

        Ok(result)
    }

    pub(super) fn play(&self, seconds: Option<f32>, ease: Option<String>) -> Result<()> {
        let runtime = self.object.runtime()?;

        runtime.construction()?;

        if self.delay == 0.0 {
            return self.play_now(seconds, ease);
        }

        let scope = engine(|| {
            let mut scene = runtime.scene.borrow_mut();
            let scene = scene.as_mut().unwrap();
            let scope = scene.begin_schedule(false, false);

            scene.wait(self.delay);

            scope
        })?;
        let result = self.play_now(seconds, ease);
        let close = engine(|| {
            runtime
                .scene
                .borrow_mut()
                .as_mut()
                .unwrap()
                .end_schedule(scope, false, false)
        });

        result.and(close)
    }

    fn play_now(&self, seconds: Option<f32>, ease: Option<String>) -> Result<()> {
        let runtime = self.object.runtime()?;

        if let Some(action) = &self.code_action {
            return super::code::resolve(&self.object, action)?.play(seconds, ease);
        }

        let seconds = duration(seconds.unwrap_or(0.0))?;
        let easing = parse_easing(ease)?;
        if self.trajectory.is_some() && self.destinations.is_empty() {
            return engine(|| runtime.scene.borrow_mut().as_mut().unwrap().wait(seconds));
        }
        let tasks = self
            .destinations
            .iter()
            .map(|d| {
                let current = d.property.expected()?;
                let from = d.start.clone().unwrap_or(current);
                let mut to = d.finish.clone();

                if d.operation == Operation::By {
                    let sum = add(&from, &d.finish)?;

                    to = if from.channels() == 1 {
                        sum
                    } else {
                        let mut value = from.clone();

                        for channel in 0..from.channels() {
                            if d.mask & (1 << channel) != 0 {
                                value = value.with_channel(&sum, channel);
                            }
                        }

                        value
                    };
                }

                Ok(Task::TrackTween {
                    trajectory: self.trajectory.clone(),
                    address: d.property.address(),
                    from,
                    to,
                    rotation: d.rotation,
                    duration: if d.instant { 0.0 } else { seconds },
                    easing,
                    mask: d.mask,
                    relative: if d.operation == Operation::By {
                        d.mask
                    } else {
                        0
                    },
                    implicit: d.start.is_none(),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let camera = runtime
            .world
            .borrow()
            .borrow()
            .get::<&crate::core::components::Camera3D>(self.object.entity)
            .map(|camera| (*camera).clone())
            .ok();

        if let Some(mut camera) = camera {
            for name in [
                "camera_mode",
                "camera_position",
                "camera_rotation",
                "camera_fov",
                "camera_near",
                "camera_far",
            ] {
                let property = self.object.track(name)?;
                let value = property.value()?;

                camera_value(&mut camera, name, &value);
            }

            let mut initial = camera.clone();

            for task in &tasks {
                if let Task::TrackTween {
                    address, from, to, ..
                } = task
                {
                    camera_value(&mut initial, address.storage.name(), from);
                    camera_value(&mut camera, address.storage.name(), to);
                }
            }

            initial.validate().map_err(mlua::Error::runtime)?;

            camera.validate().map_err(mlua::Error::runtime)?;
        }

        engine(|| {
            runtime
                .scene
                .borrow_mut()
                .as_mut()
                .unwrap()
                .play(Task::All(tasks))
        })
    }

    pub(crate) fn target(
        object: ObjectHandle,
        target: crate::core::TrackStorage,
        finish: TrackValue,
    ) -> Self {
        let mask = (1 << finish.channels()) - 1;

        Self {
            object: object.clone(),
            delay: 0.0,
            trajectory: None,
            code_action: None,
            destinations: vec![Destination {
                property: LuaTrack::new(object, target),
                start: None,
                finish,
                operation: Operation::To,
                mask,
                instant: false,
                rotation: None,
            }],
        }
    }

    pub(super) fn from_task(object: ObjectHandle, task: Task) -> Result<Self> {
        let mut result = Self::new(object.clone());

        match task {
            Task::All(tasks) => {
                for task in tasks {
                    result
                        .destinations
                        .extend(Self::from_task(object.clone(), task)?.destinations);
                }
            }
            Task::TrackTween {
                address,
                from,
                to,
                implicit,
                mask,
                rotation,
                duration,
                ..
            } => {
                let property = LuaTrack::new(object, address.storage);

                property.validate(&from)?;
                property.validate(&to)?;

                result.destinations.push(Destination {
                    property,
                    start: if implicit { None } else { Some(from) },
                    finish: to,
                    operation: Operation::To,
                    mask,
                    instant: duration == 0.0,
                    rotation,
                });
            }
            _ => {
                return Err(mlua::Error::runtime(
                    "Native Lua methods must return runtime tween tasks.",
                ));
            }
        }

        Ok(result)
    }

    pub(super) fn destinations(
        object: ObjectHandle,
        values: Vec<(crate::core::TrackStorage, TrackValue)>,
    ) -> Self {
        let mut result = Self::new(object.clone());

        for (target, finish) in values {
            result
                .destinations
                .extend(Self::target(object.clone(), target, finish).destinations);
        }

        result
    }
}

impl UserData for AnimationDefinition {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("delay", |_, this, seconds: f32| {
            this.object.runtime()?.construction()?;

            let mut delayed = this.clone();

            delayed.delay = duration(seconds)?;

            Ok(delayed)
        });
        methods.add_method(
            "play",
            |_, this, (seconds, ease): (Option<f32>, Option<String>)| this.play(seconds, ease),
        );
    }
}

fn add(from: &TrackValue, delta: &TrackValue) -> Result<TrackValue> {
    Ok(match (from, delta) {
        (TrackValue::F32(a), TrackValue::F32(b)) => TrackValue::F32(a + b),
        (TrackValue::I32(a), TrackValue::I32(b)) => TrackValue::I32(
            a.checked_add(*b)
                .ok_or_else(|| mlua::Error::runtime("Integer increment overflow."))?,
        ),
        (TrackValue::U32(a), TrackValue::U32(b)) => TrackValue::U32(
            a.checked_add(*b)
                .ok_or_else(|| mlua::Error::runtime("Integer increment overflow."))?,
        ),
        (TrackValue::Vector2(a), TrackValue::Vector2(b)) => TrackValue::Vector2(*a + *b),
        (TrackValue::Vector3(a), TrackValue::Vector3(b)) => TrackValue::Vector3(*a + *b),
        (TrackValue::Paint(a), TrackValue::Paint(b)) => {
            let mut paint = a.clone();

            paint.color =
                std::array::from_fn::<_, 4, _>(|i| a.color.rgba()[i] + b.color.rgba()[i]).into();

            TrackValue::Paint(paint)
        }
        (TrackValue::Color(a), TrackValue::Color(b)) => {
            TrackValue::Color(std::array::from_fn::<_, 4, _>(|i| a.rgba()[i] + b.rgba()[i]).into())
        }
        (TrackValue::Quad(a), TrackValue::Quad(b)) => TrackValue::Quad(
            crate::core::types::Quad::new(a.a + b.a, a.b + b.b, a.c + b.c, a.d + b.d),
        ),
        _ => return Err(mlua::Error::runtime("Incompatible increment type.")),
    })
}

fn camera_value(camera: &mut crate::core::components::Camera3D, name: &str, value: &TrackValue) {
    use crate::core::components::Camera3DMode;

    match (name, value) {
        ("camera_mode", TrackValue::Enum("perspective")) => {
            camera.camera_mode = Camera3DMode::Perspective
        }
        ("camera_mode", TrackValue::Enum("orthogonal")) => {
            camera.camera_mode = Camera3DMode::Orthogonal
        }
        ("camera_fov", TrackValue::F32(value)) => camera.camera_fov = *value,
        ("camera_near", TrackValue::F32(value)) => camera.camera_near = *value,
        ("camera_far", TrackValue::F32(value)) => camera.camera_far = *value,
        ("camera_position", TrackValue::Vector3(value)) => camera.camera_position = *value,
        ("camera_rotation", TrackValue::Quaternion(value)) => camera.camera_rotation = *value,
        _ => (),
    }
}
