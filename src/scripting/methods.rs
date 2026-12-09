use super::{animation::AnimationDefinition, runtime::ObjectHandle, value::latex_selection};
use crate::core::{
    Task, TrackAddress, TrackStorage, TrackValue, Trackable,
    objects::{
        Latex2DHandler, Latex2DShape, Latex3DHandler, Latex3DShape, ObjectHandler, Text2DHandler,
        Text3DHandler, Text3DShape, TextFade, TextShape,
    },
};
use mlua::{IntoLua, Lua, MultiValue, Result, Value};

pub(crate) struct LuaMethod {
    pub name: &'static str,
    pub annotation: &'static str,
    pub documentation: &'static str,
    pub invoke: fn(&Lua, &ObjectHandle, MultiValue) -> Result<Value>,
}

const LATEX_SELECT: LuaMethod = LuaMethod {
    name: "select",
    annotation: "---@param marks? Kinematic.LatexSelection\n---@return Kinematic.Animation\nfunction Native:select(marks) end\n",
    documentation: "Dims parts outside the chosen `\\mark{id}{body}` groups. Pass an identifier or a list of identifiers. Nil or {} restores the full formula.",
    invoke: |lua, object, mut args| {
        if args.len() > 1 {
            return Err(mlua::Error::runtime(
                "LaTeX select accepts at most one argument.",
            ));
        }

        object.runtime()?.construction()?;
        let selection = latex_selection(lua, args.pop_front().unwrap_or(Value::Nil))?;

        AnimationDefinition::target(
            object.clone(),
            object.track("selection")?.target,
            TrackValue::LatexSelection(selection),
        )
        .into_lua(lua)
    },
};

#[kinematic_macros::lua_methods]
impl Text2DHandler {
    /// Moves matching glyphs and fades added or removed glyphs.
    /// Group matches whole words and individual symbols instead. Default: false.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn morph(&self, text: String, group: Option<bool>) -> Task {
        text_transition::<TextShape>(self.entity(), text, true, group.unwrap_or(false))
    }

    /// Crossfades the current text into the new text.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn fade(&self, text: String) -> Task {
        text_transition::<TextShape>(self.entity(), text, false, false)
    }
}

#[kinematic_macros::lua_methods(LATEX_SELECT)]
impl Latex2DHandler {
    /// Moves matching glyphs and fades added or removed glyphs.
    /// Group matches whole words and individual symbols instead. Default: false.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn morph(&self, text: String, group: Option<bool>) -> Task {
        text_transition::<Latex2DShape>(self.entity(), text, true, group.unwrap_or(false))
    }

    /// Crossfades the current formula into the new formula.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn fade(&self, text: String) -> Task {
        text_transition::<Latex2DShape>(self.entity(), text, false, false)
    }
}

#[kinematic_macros::lua_methods(LATEX_SELECT)]
impl Latex3DHandler {
    /// Moves matching glyphs and fades added or removed glyphs.
    /// Group matches whole words and individual symbols instead. Default: false.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn morph(&self, text: String, group: Option<bool>) -> Task {
        text_transition::<Latex3DShape>(self.entity(), text, true, group.unwrap_or(false))
    }

    /// Crossfades the current formula into the new formula.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn fade(&self, text: String) -> Task {
        text_transition::<Latex3DShape>(self.entity(), text, false, false)
    }
}

#[kinematic_macros::lua_methods]
impl Text3DHandler {
    /// Moves matching glyphs and fades added or removed glyphs.
    /// Group matches whole words and individual symbols instead. Default: false.
    /// Returns an animation; call `:play(duration, easing)` to schedule it.
    #[lua]
    pub(crate) fn morph(&self, text: String, group: Option<bool>) -> Task {
        text_transition::<Text3DShape>(self.entity(), text, true, group.unwrap_or(false))
    }
}

pub(super) fn text_transition<T: Trackable + 'static>(
    entity: hecs::Entity,
    text: String,
    morph: bool,
    group: bool,
) -> Task {
    let tween = |target, from, to, duration, implicit| Task::TrackTween {
        trajectory: None,
        address: TrackAddress {
            entity,
            storage: target,
        },
        from,
        to,
        duration,
        easing: Default::default(),
        mask: 1,
        relative: 0,
        implicit,
        rotation: None,
    };

    Task::All(vec![
        tween(
            TrackStorage::native(std::any::TypeId::of::<TextFade>(), TextFade::track(4)),
            TrackValue::Bool(group),
            TrackValue::Bool(group),
            0.0,
            false,
        ),
        tween(
            TrackStorage::native(std::any::TypeId::of::<TextFade>(), TextFade::track(3)),
            TrackValue::Bool(morph),
            TrackValue::Bool(morph),
            0.0,
            false,
        ),
        tween(
            TrackStorage::native(std::any::TypeId::of::<T>(), T::track(0)),
            TrackValue::String(text.clone()),
            TrackValue::String(text.clone()),
            1.0,
            true,
        ),
        tween(
            TrackStorage::native(std::any::TypeId::of::<TextFade>(), TextFade::track(0)),
            TrackValue::String(text.clone()),
            TrackValue::String(text),
            0.0,
            false,
        ),
        tween(
            TrackStorage::native(std::any::TypeId::of::<TextFade>(), TextFade::track(1)),
            TrackValue::F32(0.0),
            TrackValue::F32(1.0),
            1.0,
            false,
        ),
        tween(
            TrackStorage::native(std::any::TypeId::of::<TextFade>(), TextFade::track(2)),
            TrackValue::Bool(true),
            TrackValue::Bool(false),
            1.0,
            false,
        ),
    ])
}
