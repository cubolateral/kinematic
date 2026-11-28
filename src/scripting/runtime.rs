use super::{Sources, extension, native, value};
use crate::core::objects::Object;
use crate::core::{
    AnimatorHandle, Easing, Margin, ProjectContext, Scene, SceneWorld, Task, TrackChoices,
    TrackTarget, TrackValue,
    components::{Name, TreeNode},
    objects::{ObjectHandler, attach_child, deactivate_subtree},
};
use mlua::{
    FromLuaMulti, Function, Lua, MetaMethod, MultiValue, Result, Table, UserData, UserDataMethods,
    Value,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq)]
struct Definition {
    kind: String,
    entity: hecs::Entity,
    fingerprint: String,
}

pub(crate) struct Runtime {
    pub(super) audio: crate::core::audio::SceneAudio,
    pub(super) audio_undo: RefCell<Option<super::audio::AudioUndo>>,
    pub(super) audio_step: RefCell<Option<super::audio::AudioStep>>,
    pub(super) lua: Lua,
    pub(super) context: ProjectContext,
    pub(super) sources: Sources,
    pub(super) dependencies: RefCell<BTreeSet<PathBuf>>,
    pub(super) scene: RefCell<Option<Scene>>,
    pub(super) world: RefCell<SceneWorld>,
    pub(super) animator: RefCell<AnimatorHandle>,
    definitions: RefCell<BTreeMap<String, Definition>>,
    previous: RefCell<BTreeMap<String, (String, hecs::Entity)>>,
    pub(super) anonymous: Cell<u64>,
    pub(super) building: Cell<bool>,
    drawing: Cell<bool>,
    pub(super) assets: RefCell<Vec<Box<dyn std::any::Any>>>,
    pub(super) deadline: Rc<Cell<Instant>>,
    pub(super) errors: RefCell<Vec<String>>,
    pub(super) console: RefCell<Vec<String>>,
    last_print: RefCell<Option<String>>,
    pub(super) writes: RefCell<Option<Vec<(hecs::Entity, TrackTarget, TrackValue)>>>,
    pub(super) id: u64,
    pub(super) callbacks: RefCell<BTreeMap<hecs::Entity, extension::Callbacks>>,
    pub(super) simulation_steps: Cell<u64>,
    pub(super) simulation_modules: RefCell<BTreeMap<String, String>>,
    pub(super) mutations: RefCell<Vec<Function>>,
    fps: u32,
    pub(super) operation_keys: RefCell<BTreeMap<hecs::Entity, Vec<String>>>,
}

/// A compiled Lua scene and the isolated VM that owns its callbacks.
pub struct LuaScene {
    pub(crate) scene: Scene,
    runtime: Rc<Runtime>,
    path: PathBuf,
    resolution: (u32, u32),
    fps: u32,
    margin: Margin,
    revision: u64,
    simulation_order: Vec<hecs::Entity>,
    pending_write: Option<(PathBuf, Vec<u8>, Option<Vec<u8>>)>,
}

struct EvaluationCheckpoint {
    time: f32,
    overrides: Vec<crate::core::SignalOverride>,
    values: Vec<(hecs::Entity, TrackTarget, TrackValue)>,
}

/// Replay state exchanged with the live scene only while advancing a slice.
pub(crate) struct SeekReplay {
    simulations: Vec<(hecs::Entity, crate::core::components::Simulation)>,
    audio: crate::core::audio::AudioEvents,
    console: Vec<String>,
    last_print: Option<String>,
    steps: u64,
}

impl SeekReplay {
    pub(crate) fn new(scene: &LuaScene) -> Self {
        Self {
            simulations: scene
                .scene
                .world()
                .query::<(hecs::Entity, &crate::core::components::Simulation)>()
                .iter()
                .map(|(entity, simulation)| (entity, simulation.clone()))
                .collect(),
            audio: scene.runtime.audio.borrow().clone(),
            console: Vec::new(),
            last_print: scene.runtime.last_print.borrow().clone(),
            steps: 0,
        }
    }

    fn exchange(&mut self, scene: &LuaScene) {
        let world = scene.scene.world();
        for (entity, simulation) in &mut self.simulations {
            std::mem::swap(
                simulation,
                &mut *world
                    .get::<&mut crate::core::components::Simulation>(*entity)
                    .unwrap(),
            );
        }
        std::mem::swap(&mut self.audio, &mut scene.runtime.audio.borrow_mut());
        std::mem::swap(&mut self.console, &mut scene.runtime.console.borrow_mut());
        std::mem::swap(
            &mut self.last_print,
            &mut scene.runtime.last_print.borrow_mut(),
        );
        self.steps = scene.runtime.simulation_steps.replace(self.steps);
    }

    pub(crate) fn advance(
        &mut self,
        scene: &LuaScene,
        time: f32,
        deadline: Instant,
        validate: impl FnOnce(&Scene) -> std::result::Result<(), String>,
    ) -> Result<bool> {
        let checkpoint = scene.evaluation_checkpoint(time);
        self.exchange(scene);
        let result = scene.update_slice(time, deadline).and_then(|complete| {
            if complete {
                validate(&scene.scene).map_err(mlua::Error::runtime)?;
            }
            Ok(complete)
        });
        if !matches!(result, Ok(true)) {
            self.exchange(scene);
            scene.restore_evaluation(checkpoint);
            scene.runtime.errors.borrow_mut().clear();
        } else {
            scene
                .runtime
                .simulation_steps
                .set(scene.simulation_steps() + self.steps);
            let mut console = scene.runtime.console.borrow_mut();
            self.console.append(&mut console);
            std::mem::swap(&mut *console, &mut self.console);
        }
        result
    }

    pub(crate) fn steps(&self) -> u64 {
        self.steps
    }
}

pub(super) fn engine<T>(f: impl FnOnce() -> T) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|panic| {
        let message = panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "Engine operation failed.".to_owned());

        mlua::Error::runtime(message)
    })
}

impl LuaScene {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn simulation_steps(&self) -> u64 {
        self.runtime.simulation_steps.get()
    }

    /// Compiles one scene without writing files or changing any active revision.
    pub fn load(
        context: ProjectContext,
        path: impl AsRef<Path>,
        sources: Sources,
        resolution: (u32, u32),
        fps: u32,
        margin: Margin,
    ) -> Result<Self> {
        Self::prepare(
            context,
            path.as_ref().to_owned(),
            sources,
            resolution,
            fps,
            margin,
            BTreeMap::new(),
            Vec::new(),
            None,
        )
    }

    fn prepare(
        context: ProjectContext,
        path: PathBuf,
        sources: Sources,
        resolution: (u32, u32),
        fps: u32,
        margin: Margin,
        previous: BTreeMap<String, (String, hecs::Entity)>,
        allocated: Vec<hecs::Entity>,
        identity: Option<u64>,
    ) -> Result<Self> {
        if fps == 0
            || fps > 1000
            || resolution.0 == 0
            || resolution.1 == 0
            || resolution.0 > 8192
            || resolution.1 > 8192
        {
            return Err(mlua::Error::runtime(
                "Resolution must be 1–8192 pixels per dimension; FPS must be 1–1000.",
            ));
        }

        let lua = Lua::new_with(
            mlua::StdLib::TABLE | mlua::StdLib::STRING | mlua::StdLib::MATH | mlua::StdLib::UTF8,
            mlua::LuaOptions::default(),
        )?;

        lua.set_memory_limit(64 * 1024 * 1024)?;

        lua.globals()
            .get::<Table>("math")?
            .get::<Function>("randomseed")?
            .call::<()>((0_i64, 0_i64))?;

        for name in ["dofile", "loadfile", "load", "collectgarbage"] {
            lua.globals().set(name, Value::Nil)?;
        }

        let deadline = Rc::new(Cell::new(Instant::now() + Duration::from_secs(2)));
        let limit = deadline.clone();

        lua.set_hook(
            mlua::HookTriggers::new().every_nth_instruction(1000),
            move |_, _| {
                if Instant::now() > limit.get() {
                    Err(mlua::Error::runtime("Lua execution limit exceeded."))
                } else {
                    Ok(mlua::VmState::Continue)
                }
            },
        )?;

        let mut scene = Scene::new_candidate("Lua", resolution);

        scene.set_fps(fps);
        scene.set_margin(margin);

        if let Some(identity) = identity {
            scene.set_identity(identity);
        }

        for entity in allocated {
            if !scene.world().contains(entity) {
                scene.world_mut().spawn_at(entity, ());
            }
        }

        let initial_update = previous.is_empty();
        let runtime = Rc::new(Runtime {
            audio: scene.audio.clone(),
            audio_undo: RefCell::default(),
            audio_step: RefCell::new(None),
            fps,
            id: extension::next_runtime(),
            callbacks: RefCell::new(BTreeMap::new()),
            simulation_steps: Cell::new(0),
            simulation_modules: RefCell::new(BTreeMap::new()),
            mutations: RefCell::new(Vec::new()),
            operation_keys: RefCell::new(BTreeMap::new()),
            world: RefCell::new(scene.world_handle()),
            animator: RefCell::new(scene.animator_handle()),
            scene: RefCell::new(Some(scene)),
            lua,
            context,
            sources,
            dependencies: RefCell::new(BTreeSet::new()),
            definitions: RefCell::new(BTreeMap::new()),
            previous: RefCell::new(previous),
            anonymous: Cell::new(0),
            building: Cell::new(true),
            drawing: Cell::new(false),
            assets: RefCell::new(Vec::new()),
            deadline,
            errors: RefCell::new(Vec::new()),
            console: RefCell::new(Vec::new()),
            last_print: RefCell::new(None),
            writes: RefCell::new(None),
        });

        extension::register_runtime(&runtime);

        runtime.register()?;

        let events = event_path(&path);

        runtime.dependencies.borrow_mut().insert(events.clone());

        let file = if let Some(text) = runtime.sources.get(&events) {
            ron::from_str(text).map_err(mlua::Error::external)?
        } else {
            crate::core::scene_file::SceneFile::read(
                &runtime
                    .context
                    .resolve(&events)
                    .map_err(mlua::Error::external)?,
            )
            .map_err(mlua::Error::external)?
        };

        runtime
            .scene
            .borrow_mut()
            .as_mut()
            .unwrap()
            .set_event_definitions(file);

        let text = runtime.source(&path)?;
        let returned: mlua::MultiValue = runtime
            .lua
            .load(&text)
            .set_name(format!("@{}", path.display()))
            .eval()?;

        if returned.len() != 1 || !matches!(returned.front(), Some(Value::Function(_))) {
            return Err(mlua::Error::runtime(
                "A scene file must return exactly one function.",
            ));
        }

        let Value::Function(build) = returned.into_iter().next().unwrap() else {
            unreachable!()
        };
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();

        runtime.scene.borrow_mut().as_mut().unwrap().set_name(name);

        build.call::<()>(())?;

        if let Some(error) = runtime.errors.borrow().first() {
            return Err(mlua::Error::runtime(error.clone()));
        }

        let mut scene = runtime.scene.borrow_mut().take().unwrap();

        engine(|| scene.finish_build())?;

        runtime.building.set(false);

        {
            let world = scene.world();

            for definition in runtime.definitions.borrow_mut().values_mut() {
                definition.fingerprint = fingerprint(&world, definition.entity);

                if let Some(callback) = runtime.callbacks.borrow().get(&definition.entity) {
                    definition.fingerprint.push_str(&callback.visual_key);
                }
            }
        }

        let simulation_order = extension::simulation_order(&runtime)?;
        for &entity in &simulation_order {
            let key = runtime.simulation_key(entity);
            runtime
                .callbacks
                .borrow_mut()
                .get_mut(&entity)
                .unwrap()
                .simulation_key = key;
        }

        scene.keep_runtime(runtime.clone());

        let result = Self {
            scene,
            runtime,
            path,
            resolution,
            fps,
            margin,
            revision: 1,
            simulation_order,
            pending_write: None,
        };

        result.runtime.previous.borrow_mut().clear();
        if initial_update {
            result.update(0.0)?;
        }

        Ok(result)
    }

    /// Accesses the native scene for drawing and inspection.
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Evaluates the same compiled animation tracks used by native projects.
    pub fn update(&self, time: f32) -> Result<()> {
        if !time.is_finite() || time < 0.0 {
            return Err(mlua::Error::runtime(
                "Scene time must be finite and nonnegative.",
            ));
        }

        self.runtime.errors.borrow_mut().clear();
        self.runtime
            .deadline
            .set(Instant::now() + Duration::from_secs(2));

        let saved = self
            .scene
            .world()
            .query::<(hecs::Entity, &crate::core::components::Simulation)>()
            .iter()
            .map(|(entity, state)| (entity, state.clone()))
            .collect::<Vec<_>>();
        self.runtime.audio_undo.replace(Some(Vec::new()));
        let checkpoint = self.evaluation_checkpoint(time);
        let result = engine(|| self.scene.try_update(time))
            .and_then(|r| r.map_err(mlua::Error::runtime))
            .and_then(|()| {
                self.runtime
                    .errors
                    .borrow()
                    .first()
                    .map_or(Ok(()), |error| Err(mlua::Error::runtime(error.clone())))
            });

        let undo = self.runtime.audio_undo.take().unwrap();
        if let Err(error) = result {
            let mut audio = self.runtime.audio.borrow_mut();
            for (key, events) in undo.into_iter().rev() {
                audio.replace_step(key, events.unwrap_or_default());
            }
            drop(audio);

            let mut world = self.scene.world_mut();

            for (entity, state) in saved {
                world
                    .insert_one(entity, state)
                    .map_err(mlua::Error::external)?;
            }

            drop(world);
            self.restore_evaluation(checkpoint);

            return Err(error);
        }

        Ok(())
    }

    fn evaluation_checkpoint(&self, time: f32) -> EvaluationCheckpoint {
        let previous_time = self.scene.time();
        let signals = self.scene.animator_handle().signals();
        let overrides = signals.checkpoint();
        let mut values = signals.snapshot_values(&self.scene.world());
        self.scene.animated_values_at(time, &mut values);
        EvaluationCheckpoint {
            time: previous_time,
            overrides,
            values,
        }
    }

    fn restore_evaluation(&self, checkpoint: EvaluationCheckpoint) {
        let signals = self.scene.animator_handle().signals();
        let world = self.scene.world();
        signals.restore_overrides(&world);
        for (entity, target, value) in checkpoint.values {
            target.set(&world, entity, value);
        }
        signals.restore_checkpoint(checkpoint.overrides);
        drop(world);
        self.scene.restore_time(checkpoint.time);
    }

    pub(crate) fn update_slice(&self, time: f32, deadline: Instant) -> Result<bool> {
        self.runtime.errors.borrow_mut().clear();
        self.runtime
            .deadline
            .set(Instant::now() + Duration::from_millis(100));

        let complete = engine(|| self.scene.update_slice(time, Some(deadline)))?
            .map_err(mlua::Error::runtime)?;

        if let Some(error) = self.runtime.errors.borrow().first() {
            return Err(mlua::Error::runtime(error.clone()));
        }

        Ok(complete)
    }

    /// Returns the entity of an explicit scene-local ID.
    #[cfg(test)]
    pub fn entity(&self, id: &str) -> Option<hecs::Entity> {
        self.runtime.definitions.borrow().get(id).map(|d| d.entity)
    }

    pub(crate) fn prepare_event_duration(&self, index: usize, seconds: f32) -> Result<Self> {
        let seconds = duration(seconds)?;
        let mut file = self.scene.event_definitions();
        let event = self
            .scene
            .events()
            .get(index)
            .ok_or_else(|| mlua::Error::runtime("Event no longer exists."))?;

        file.events[event.file_index].duration = seconds;

        let path = event_path(&self.path);
        let full = self
            .runtime
            .context
            .resolve(&path)
            .map_err(mlua::Error::external)?;
        let expected = std::fs::read(&full).ok();
        let text = ron::ser::to_string_pretty(&file, ron::ser::PrettyConfig::default())
            .map_err(mlua::Error::external)?;
        let mut sources = self.runtime.sources.clone();

        sources.insert(path, text.clone());

        let mut candidate = self.prepare_reload_pending(sources)?;

        candidate.pending_write = Some((full, text.into_bytes(), expected));

        Ok(candidate)
    }

    pub(crate) fn persist_prepared(&mut self) -> Result<()> {
        if let Some((path, bytes, expected)) = &self.pending_write {
            crate::core::atomic_write(path, bytes, expected.as_deref())
                .map_err(mlua::Error::external)?;
        }

        self.pending_write = None;

        Ok(())
    }

    /// Returns the compiled timeline duration.
    pub fn duration(&self) -> f32 {
        self.scene.duration()
    }

    /// Returns the active source revision.
    #[cfg(test)]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Drains bounded script print output.
    pub fn console(&self) -> Vec<String> {
        self.runtime.console.take()
    }

    /// Lists modules loaded by this scene, relative to the project root.
    pub fn dependencies(&self) -> BTreeSet<PathBuf> {
        self.runtime.dependencies.borrow().clone()
    }

    /// Prepares and validates a revision, then reconciles entities at the current time.
    #[cfg(test)]
    pub fn reload(&mut self, sources: Sources) -> Result<()> {
        let candidate = self.prepare_reload(sources)?;

        self.apply_reload(candidate);

        Ok(())
    }

    pub(crate) fn prepare_seek(&self) -> Result<Self> {
        let mut sources = self.runtime.sources.clone();

        sources.insert(
            event_path(&self.path),
            ron::to_string(&self.scene.event_definitions()).map_err(mlua::Error::external)?,
        );

        self.prepare_configured(sources, self.resolution, self.fps, self.margin)
    }

    pub(crate) fn can_replay_in_place(&self) -> bool {
        // Captured drawing state and signal closures need an isolated VM.
        !self.scene.animator_handle().signals().has_signals()
            && self.runtime.callbacks.borrow().values().all(|callback| {
                callback
                    .draw
                    .iter()
                    .chain(&callback.bounds)
                    .all(|f| f.info().num_upvalues == 0)
            })
    }

    pub(crate) fn has_simulations(&self) -> bool {
        self.runtime
            .callbacks
            .borrow()
            .iter()
            .any(|(entity, callback)| {
                callback.update.is_some()
                    || self.runtime.operation_keys.borrow().contains_key(entity)
            })
    }

    #[cfg(test)]
    pub(crate) fn prepare_reload(&self, sources: Sources) -> Result<Self> {
        let candidate = self.prepare_reload_pending(sources)?;

        candidate.update(self.scene.time().min(candidate.duration()))?;

        Ok(candidate)
    }

    pub(crate) fn prepare_reload_pending(&self, sources: Sources) -> Result<Self> {
        self.prepare_configured(sources, self.resolution, self.fps, self.margin)
    }

    pub(crate) fn prepare_settings_pending(
        &self,
        sources: Sources,
        resolution: (u32, u32),
        fps: u32,
        margin: Margin,
    ) -> Result<Self> {
        self.prepare_configured(sources, resolution, fps, margin)
    }

    fn prepare_configured(
        &self,
        sources: Sources,
        resolution: (u32, u32),
        fps: u32,
        margin: Margin,
    ) -> Result<Self> {
        let previous = self
            .runtime
            .definitions
            .borrow()
            .iter()
            .map(|(id, d)| (id.clone(), (d.kind.clone(), d.entity)))
            .collect();
        let allocated = self.scene.world().iter().map(|e| e.entity()).collect();
        let candidate = Self::prepare(
            self.runtime.context.clone(),
            self.path.clone(),
            sources,
            resolution,
            fps,
            margin,
            previous,
            allocated,
            Some(self.scene.render_key().0),
        )?;

        {
            let previous = self.scene.world();
            let mut next = candidate.scene.world_mut();

            for entity in previous.iter().map(|entity| entity.entity()) {
                if next.contains(entity) {
                    crate::core::objects::reuse_image_texture(&previous, &mut next, entity);
                }
            }
        }

        let environment = candidate
            .runtime
            .lua
            .named_registry_value::<Table>("kinematic.update_environment")?;
        let require = environment.get::<Function>("require")?;

        for name in self.runtime.simulation_modules.borrow().keys() {
            // Failed helper validation invalidates history; evaluation reports errors only if still used.
            let _ = require.call::<Value>(name.clone());
        }

        let modules_changed = *self.runtime.simulation_modules.borrow()
            != *candidate.runtime.simulation_modules.borrow();

        let mut compatible = BTreeSet::new();
        let callbacks = candidate.runtime.callbacks.borrow();
        let previous = self.runtime.callbacks.borrow();
        for entity in &candidate.simulation_order {
            let callback = &callbacks[entity];
            if modules_changed
                || previous.get(entity).is_none_or(|old| {
                    old.simulation_key != callback.simulation_key || old.states != callback.states
                })
                || !callback
                    .states
                    .iter()
                    .all(|(_, dependency)| compatible.contains(dependency))
            {
                continue;
            }
            compatible.insert(*entity);
            if let Ok(simulation) = self
                .scene
                .world()
                .get::<&crate::core::components::Simulation>(*entity)
            {
                let world = candidate.scene.world();
                let mut next = world
                    .get::<&mut crate::core::components::Simulation>(*entity)
                    .map_err(mlua::Error::external)?;

                next.copy_history(&simulation);

                candidate
                    .runtime
                    .audio
                    .borrow_mut()
                    .copy_steps(&self.runtime.audio.borrow(), *entity)
                    .map_err(mlua::Error::runtime)?;

                next.map_states::<extension::ScriptState>(|state| {
                    state.runtime = candidate.runtime.id
                });
            }
        }
        drop(callbacks);

        candidate.scene.revision_after(&self.scene);

        Ok(candidate)
    }

    pub(crate) fn apply_reload(&mut self, mut candidate: Self) {
        let previous = self.runtime.definitions.borrow();
        let next = candidate.runtime.definitions.borrow();
        let mut changed = next
            .iter()
            .filter(|(id, definition)| previous.get(*id) != Some(*definition))
            .map(|(_, d)| d.entity)
            .collect::<BTreeSet<_>>();

        for entity in candidate.runtime.callbacks.borrow().keys() {
            changed.insert(*entity);
        }

        let retained = next.values().map(|d| d.entity).collect::<BTreeSet<_>>();
        let removed = previous
            .values()
            .filter(|old| !retained.contains(&old.entity))
            .map(|d| d.entity)
            .collect::<Vec<_>>();

        drop(next);
        drop(previous);

        self.scene
            .reconcile(&mut candidate.scene, &changed, &removed);

        candidate.runtime.world.replace(self.scene.world_handle());

        self.resolution = candidate.resolution;
        self.fps = candidate.fps;
        self.margin = candidate.margin;
        self.runtime = candidate.runtime;
        self.simulation_order = candidate.simulation_order;

        self.revision += 1;

        drop(candidate.scene);

        super::release_unused();
    }
}

fn fingerprint(world: &hecs::World, entity: hecs::Entity) -> String {
    let properties = native::properties(world, entity)
        .into_iter()
        .map(|target| (target.name().to_owned(), target.get(world, entity)))
        .collect::<Vec<_>>();
    let node = world.get::<&TreeNode>(entity).ok();
    let tracks = world
        .get::<&crate::core::components::Animation>(entity)
        .ok();
    let resources = world
        .get::<&super::resources::ResourceStamp>(entity)
        .ok()
        .map(|stamp| stamp.0.clone());

    format!(
        "{properties:?}|{node:?}|{resources:?}|{:?}",
        tracks
            .as_ref()
            .map(|a| a.tracks.iter().map(|t| &t.track).collect::<Vec<_>>())
    )
}

impl Runtime {
    pub(super) fn from_lua(lua: &Lua) -> Result<Rc<Self>> {
        lua.app_data_ref::<Weak<Self>>()
            .and_then(|runtime| runtime.upgrade())
            .ok_or_else(|| mlua::Error::runtime("Scene runtime is unavailable."))
    }

    fn spawn_native(
        self: &Rc<Self>,
        lua: &Lua,
        native: native::NativeObject,
        options: Table,
    ) -> Result<ObjectHandle> {
        self.construction()?;

        let (key, entity) = self.allocate(&options, native.name)?;

        engine(|| (native.spawn)(self.scene.borrow_mut().as_mut().unwrap(), entity))?;

        let handle = ObjectHandle {
            runtime: Rc::downgrade(self),
            entity,
        };

        super::resources::configure(lua, self, &handle, &options)?;

        if let Some(name) = options.get::<Option<String>>("name")? {
            self.world
                .borrow()
                .borrow()
                .get::<&mut Name>(entity)
                .unwrap()
                .set(&name);
        }

        super::animation::configure(lua, &handle, &options)?;

        crate::core::objects::initialize_object_snapshots(&self.world.borrow(), entity);

        self.definitions.borrow_mut().insert(
            key,
            Definition {
                kind: native.name.to_owned(),
                entity,
                fingerprint: String::new(),
            },
        );

        Ok(handle)
    }

    pub(super) fn spawn_custom(
        self: &Rc<Self>,
        lua: &Lua,
        definition: &extension::ObjectDefinition,
        options: Table,
    ) -> Result<ObjectHandle> {
        extension::validate_definition(definition)?;
        self.construction()?;

        let kind = if definition.dimension == 2 {
            "Lua2D"
        } else {
            "Lua3D"
        };
        let (key, entity) = self.allocate(&options, kind)?;
        let world = self.world.borrow().clone();
        let animator = self.animator.borrow().clone();

        engine(|| {
            if definition.dimension == 2 {
                extension::Script2D::spawn_at(
                    world.clone(),
                    animator,
                    extension::Script2D::default(),
                    Name::new(kind),
                    Some(entity),
                );
            } else {
                extension::Script3D::spawn_at(
                    world.clone(),
                    animator,
                    extension::Script3D::default(),
                    Name::new(kind),
                    Some(entity),
                );
            }
        })?;

        for name in definition.properties.fields.keys() {
            if native::properties(&world.borrow(), entity)
                .iter()
                .any(|target| target.name() == name)
            {
                return Err(mlua::Error::runtime(format!(
                    "Custom property '{name}' conflicts with a native property."
                )));
            }
        }

        world
            .borrow_mut()
            .insert_one(entity, definition.properties.clone())
            .map_err(mlua::Error::external)?;

        let handle = ObjectHandle {
            runtime: Rc::downgrade(self),
            entity,
        };

        super::resources::configure(lua, self, &handle, &options)?;

        if let Some(name) = options.get::<Option<String>>("name")? {
            world.borrow().get::<&mut Name>(entity).unwrap().set(&name);
        }

        super::animation::configure(lua, &handle, &options)?;

        extension::configure(self, &handle, definition)?;

        if options.get::<Option<String>>("name")?.is_none() {
            world
                .borrow()
                .get::<&mut Name>(entity)
                .unwrap()
                .set(&definition.name);
        }

        crate::core::objects::initialize_object_snapshots(&world, entity);

        self.definitions.borrow_mut().insert(
            key,
            Definition {
                kind: kind.into(),
                entity,
                fingerprint: String::new(),
            },
        );

        Ok(handle)
    }

    pub(super) fn resource(&self, path: &Path) -> Result<Vec<u8>> {
        self.dependencies.borrow_mut().insert(path.to_owned());
        self.sources
            .read(&self.context, path)
            .map_err(mlua::Error::external)
    }

    pub(super) fn source(&self, path: &Path) -> Result<String> {
        String::from_utf8(self.resource(path)?).map_err(mlua::Error::external)
    }

    pub(super) fn construction(&self) -> Result<()> {
        if self.building.get() && !self.drawing.get() {
            Ok(())
        } else {
            Err(mlua::Error::runtime(
                "This operation is only valid while building the scene.",
            ))
        }
    }

    fn register(self: &Rc<Self>) -> Result<()> {
        let lua = &self.lua;

        lua.set_app_data(Rc::downgrade(self));

        let rawset: Function = lua.globals().get("rawset")?;

        lua.globals().set(
            "rawset",
            lua.create_function(move |_, (table, key, value): (Table, Value, Value)| {
                if table
                    .metatable()
                    .is_some_and(|meta| meta.raw_get::<bool>("kinematic.readonly").unwrap_or(false))
                {
                    return Err(mlua::Error::runtime(
                        "Engine and simulation libraries are read-only.",
                    ));
                }

                rawset.call::<Table>((table, key, value))
            })?,
        )?;

        let api = lua.create_table()?;

        let margin = self.scene.borrow().as_ref().unwrap().margin();

        api.set(
            "margin",
            lua.create_function(move |_, ()| Ok(value::RectHandle(margin)))?,
        )?;

        value::register(lua, &api)?;

        extension::register(lua, &api)?;

        super::drawing::register(lua, &api)?;

        super::resources::register(self, &api)?;

        super::audio::register(self, &api)?;

        register_scene(lua, &api)?;

        for native in native::objects() {
            api.set(
                native.name,
                lua.create_function(move |lua, options: Option<Table>| {
                    Runtime::from_lua(lua)?.spawn_native(
                        lua,
                        native,
                        options.unwrap_or(lua.create_table()?),
                    )
                })?,
            )?;
        }

        let api = extension::readonly(lua, api)?;

        lua.globals().set("k", api.clone())?;

        let loaded = lua.create_table()?;

        loaded.set("kinematic", api)?;

        let weak = Rc::downgrade(self);
        let loading = Rc::new(RefCell::new(BTreeSet::new()));

        lua.globals().set(
            "require",
            lua.create_function(move |lua, name: String| {
                if let Value::Nil = loaded.get::<Value>(name.as_str())? {
                } else {
                    return loaded.get::<Value>(name.as_str());
                }

                let runtime = weak
                    .upgrade()
                    .ok_or_else(|| mlua::Error::runtime("Scene has been released."))?;

                if name.contains('/')
                    || name.contains('\\')
                    || name.starts_with('.')
                    || name.ends_with('.')
                {
                    return Err(mlua::Error::runtime("Invalid module name."));
                }

                if !loading.borrow_mut().insert(name.clone()) {
                    return Err(mlua::Error::runtime(format!(
                        "Cyclic module dependency: {name}."
                    )));
                }

                let module = name.replace('.', "/");
                let file = PathBuf::from(format!("{module}.lua"));
                let path = if runtime.sources.contains_key(&file)
                    || runtime
                        .context
                        .resolve(&file)
                        .is_ok_and(|path| path.is_file())
                {
                    file
                } else {
                    PathBuf::from(format!("{module}/init.lua"))
                };
                let result = runtime.source(&path).and_then(|text| {
                    lua.load(&text)
                        .set_name(format!("@{}", path.display()))
                        .eval::<Value>()
                });

                loading.borrow_mut().remove(&name);

                let result = result?;
                let result = if result.is_nil() {
                    Value::Boolean(true)
                } else {
                    result
                };

                loaded.set(name, result.clone())?;

                Ok(result)
            })?,
        )?;

        let weak = Rc::downgrade(self);
        let tostring: Function = lua.globals().get("tostring")?;

        lua.globals().set(
            "print",
            lua.create_function(move |_, args: mlua::Variadic<Value>| {
                let runtime = weak
                    .upgrade()
                    .ok_or_else(|| mlua::Error::runtime("Scene has been released."))?;
                let line = args
                    .into_iter()
                    .map(|value| tostring.call::<String>(value))
                    .collect::<Result<Vec<_>>>()?
                    .join("\t");
                let line: String = line.chars().take(8192).collect();

                if runtime.last_print.borrow().as_ref() == Some(&line) {
                    return Ok(());
                }

                runtime.last_print.replace(Some(line.clone()));

                let mut console = runtime.console.borrow_mut();

                if console.len() == 500 {
                    console.remove(0);
                }

                console.push(line);

                Ok(())
            })?,
        )?;

        extension::prepare_environment(self)
    }
}

pub(super) fn easing_name(ease: Easing) -> String {
    let name = format!("{ease:?}");

    if let Some(rest) = name.strip_prefix("InOut") {
        format!("{}_in_out", rest.to_lowercase())
    } else if let Some(rest) = name.strip_prefix("Out") {
        format!("{}_out", rest.to_lowercase())
    } else if let Some(rest) = name.strip_prefix("In") {
        format!("{}_in", rest.to_lowercase())
    } else {
        name.to_lowercase()
    }
}
pub(super) fn parse_easing(name: Option<String>) -> Result<Easing> {
    match name {
        None => Ok(Easing::default()),
        Some(name) => Easing::ALL
            .into_iter()
            .find(|ease| easing_name(*ease) == name)
            .ok_or_else(|| mlua::Error::runtime("Unknown easing curve.")),
    }
}
pub(super) fn duration(value: f32) -> Result<f32> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(mlua::Error::runtime(
            "Duration must be finite and nonnegative.",
        ))
    }
}

fn register_scene(lua: &Lua, api: &Table) -> Result<()> {
    api.set(
        "audio",
        lua.create_function(|lua, options: Table| {
            super::audio::create(Runtime::from_lua(lua)?, options)
        })?,
    )?;
    api.set(
        "track",
        lua.create_function(|lua, (initial, id): (Value, Option<String>)| {
            let runtime = Runtime::from_lua(lua)?;

            runtime.construction()?;

            let options = lua.create_table()?;

            if let Some(id) = id {
                options.set("id", id)?;
            }

            let (key, entity) = runtime.allocate(&options, "StandaloneTrack")?;
            let value = extension::infer(initial)?;
            let (entity, target) = engine(|| {
                crate::core::standalone_value(
                    &runtime.world.borrow(),
                    &runtime.animator.borrow(),
                    value,
                    Some(entity),
                )
            })?;

            runtime.definitions.borrow_mut().insert(
                key,
                Definition {
                    entity,
                    kind: "StandaloneTrack".into(),
                    fingerprint: String::new(),
                },
            );

            Ok(PropertyHandle {
                object: ObjectHandle {
                    runtime: Rc::downgrade(&runtime),
                    entity,
                },
                target,
                channel: None,
            })
        })?,
    )?;
    let containers = {
        let runtime = Runtime::from_lua(lua)?;
        let scene = runtime.scene.borrow();
        let scene = scene.as_ref().unwrap();

        [
            ("root", scene.root().entity()),
            ("world_2d", scene.world_2d().entity()),
            ("world_3d", scene.world_3d().entity()),
        ]
    };

    for (name, entity) in containers {
        api.set(
            name,
            lua.create_function(move |lua, ()| {
                let runtime = Runtime::from_lua(lua)?;

                Ok(ObjectHandle {
                    runtime: Rc::downgrade(&runtime),
                    entity,
                })
            })?,
        )?;
    }

    api.set(
        "view",
        lua.create_function(|lua, view: String| {
            if view != "2d" && view != "3d" {
                return Err(mlua::Error::runtime("View must be '2d' or '3d'."));
            }

            let runtime = Runtime::from_lua(lua)?;

            runtime.construction()?;
            let entity = runtime.scene.borrow().as_ref().unwrap().root().entity();
            let root = ObjectHandle {
                runtime: Rc::downgrade(&runtime),
                entity,
            };
            let table = lua.create_table()?;

            table.set("view_2d", view == "2d")?;

            super::animation::AnimationDefinition::fields(
                lua,
                root,
                table,
                super::animation::Operation::To,
            )?
            .play(None, None)
        })?,
    )?;
    api.set(
        "wait",
        lua.create_function(|lua, seconds: f32| {
            let runtime = Runtime::from_lua(lua)?;

            runtime.construction()?;

            let seconds = duration(seconds)?;

            engine(|| runtime.scene.borrow_mut().as_mut().unwrap().wait(seconds))
        })?,
    )?;
    api.set(
        "event",
        lua.create_function(|lua, name: String| {
            let runtime = Runtime::from_lua(lua)?;

            runtime.construction()?;

            engine(|| runtime.scene.borrow_mut().as_mut().unwrap().event(&name))
        })?,
    )?;

    for name in ["chain", "all", "parallel", "loop", "delay"] {
        api.set(
            name,
            lua.create_function(move |lua, args: MultiValue| {
                let (seconds, callback) = if name == "delay" {
                    let (seconds, callback) = <(f32, Function)>::from_lua_multi(args, lua)?;

                    (duration(seconds)?, callback)
                } else {
                    (0.0, Function::from_lua_multi(args, lua)?)
                };
                let runtime = Runtime::from_lua(lua)?;

                runtime.construction()?;

                let repeating = name == "loop";
                let saved = if repeating {
                    let world = runtime.world.borrow();
                    let world = world.borrow();

                    world
                        .iter()
                        .flat_map(|entity| {
                            native::properties(&world, entity.entity())
                                .into_iter()
                                .map(|target| {
                                    (
                                        entity.entity(),
                                        target.clone(),
                                        target.get(&world, entity.entity()),
                                    )
                                })
                                .collect::<Vec<_>>()
                        })
                        .collect::<Vec<_>>()
                } else {
                    Vec::new()
                };
                let scope = engine(|| {
                    runtime
                        .scene
                        .borrow_mut()
                        .as_mut()
                        .unwrap()
                        .begin_schedule(name == "all", repeating)
                })?;
                let result = (|| {
                    if name == "delay" {
                        engine(|| runtime.scene.borrow_mut().as_mut().unwrap().wait(seconds))?;
                    }

                    callback.call::<()>(())
                })();
                let close = engine(|| {
                    runtime.scene.borrow_mut().as_mut().unwrap().end_schedule(
                        scope,
                        repeating,
                        name == "parallel",
                    )
                });

                for (entity, target, value) in saved {
                    target.set(&runtime.world.borrow().borrow(), entity, value);
                }

                result?;

                close
            })?,
        )?;
    }
    Ok(())
}

#[derive(Clone)]
pub(crate) struct ObjectHandle {
    pub runtime: Weak<Runtime>,
    pub entity: hecs::Entity,
}
impl ObjectHandle {
    pub(super) fn runtime(&self) -> Result<Rc<Runtime>> {
        let runtime = self
            .runtime
            .upgrade()
            .ok_or_else(|| mlua::Error::runtime("Scene has been released."))?;

        if runtime
            .world
            .borrow()
            .borrow()
            .get::<&crate::core::components::Inspection>(self.entity)
            .is_err()
        {
            return Err(mlua::Error::runtime(
                "Object handle no longer belongs to this scene revision.",
            ));
        }

        Ok(runtime)
    }

    pub(super) fn uniform(&self, name: &str) -> Result<PropertyHandle> {
        let runtime = self.runtime()?;

        crate::core::objects::shader_uniform(&runtime.world.borrow().borrow(), self.entity, name)
            .map_err(mlua::Error::runtime)?;

        Ok(PropertyHandle {
            object: self.clone(),
            target: TrackTarget::uniform(name),
            channel: None,
        })
    }

    pub(super) fn property(&self, name: &str) -> Result<PropertyHandle> {
        let runtime = self.runtime()?;
        let (name, component) = name
            .split_once('.')
            .map_or((name, None), |(name, component)| (name, Some(component)));
        let target = native::property(&runtime.world.borrow().borrow(), self.entity, name)
            .ok_or_else(|| mlua::Error::runtime(format!("Unknown object property '{name}'.")))?;
        let channel = component
            .map(|name| {
                super::animation::channel(
                    &target.get(&runtime.world.borrow().borrow(), self.entity),
                    name,
                )
            })
            .transpose()?;

        Ok(PropertyHandle {
            object: self.clone(),
            target,
            channel,
        })
    }
}
impl UserData for ObjectHandle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        super::adapters::object_methods(methods);

        methods.add_meta_method(MetaMethod::Index, |lua, this, name: String| {
            use mlua::IntoLua;

            if let Some(method) = extension::method(this, &name)? {
                return method.into_lua(lua);
            }

            let runtime = this.runtime()?;
            let class = runtime
                .world
                .borrow()
                .borrow()
                .get::<&crate::core::components::Inspection>(this.entity)
                .unwrap()
                .object_name;

            if let Some(method) = native::objects()
                .iter()
                .filter(|native| native.object_name == class)
                .flat_map(|native| native.methods)
                .find(|method| method.name == name)
            {
                let object = this.clone();

                return lua
                    .create_function(move |lua, mut args: mlua::MultiValue| {
                        let receiver = args
                            .pop_front()
                            .ok_or_else(|| mlua::Error::runtime("Native methods require self."))?;
                        let Value::UserData(receiver) = receiver else {
                            return Err(mlua::Error::runtime(
                                "Native methods require an object receiver.",
                            ));
                        };
                        let receiver = receiver.borrow::<ObjectHandle>()?;

                        if receiver.entity != object.entity
                            || !Weak::ptr_eq(&receiver.runtime, &object.runtime)
                        {
                            return Err(mlua::Error::runtime(
                                "Native method receiver belongs to another object.",
                            ));
                        }

                        (method.invoke)(lua, &object, args)
                    })?
                    .into_lua(lua);
            }

            this.property(&name)?.into_lua(lua)
        });
        methods.add_method("prop", |_, this, name: String| this.property(&name));
        methods.add_method("get", |lua, this, name: String| {
            let property = this.property(&name)?;
            let value = property.value()?;

            if let Some(channel) = property.channel {
                Ok(Value::Number(value.channel(channel) as f64))
            } else {
                value::to_lua(lua, value)
            }
        });

        for (name, op) in [
            ("to", super::animation::Operation::To),
            ("by", super::animation::Operation::By),
            ("from", super::animation::Operation::From),
        ] {
            methods.add_method(name, move |lua, this, table: Table| {
                super::animation::AnimationDefinition::fields(lua, this.clone(), table, op)
            });
        }

        methods.add_method("add", |_, this, child: mlua::UserDataRef<Self>| {
            let runtime = this.runtime()?;

            runtime.construction()?;

            if !Weak::ptr_eq(&this.runtime, &child.runtime) {
                return Err(mlua::Error::runtime("Objects belong to different scenes."));
            }

            child.runtime()?;

            engine(|| {
                runtime.animator.borrow().assert_finite_scope();

                attach_child(
                    &runtime.world.borrow(),
                    this.entity,
                    child.entity,
                    runtime.animator.borrow().time(),
                )
            })?;

            Ok(child.clone())
        });
        methods.add_method("reparent", |_, this, parent: mlua::UserDataRef<Self>| {
            let runtime = this.runtime()?;

            runtime.construction()?;

            if !Weak::ptr_eq(&this.runtime, &parent.runtime) {
                return Err(mlua::Error::runtime("Objects belong to different scenes."));
            }

            parent.runtime()?;

            engine(|| {
                runtime.animator.borrow().assert_finite_scope();

                crate::core::objects::reparent_child(
                    &runtime.world.borrow(),
                    parent.entity,
                    this.entity,
                    runtime.animator.borrow().time(),
                );
            })
        });
        methods.add_method("remove", |_, this, ()| {
            let runtime = this.runtime()?;

            runtime.construction()?;

            engine(|| {
                runtime.animator.borrow().assert_finite_scope();

                deactivate_subtree(
                    &runtime.world.borrow().borrow(),
                    this.entity,
                    runtime.animator.borrow().time(),
                )
            })
        });
        methods.add_method("texture", |_, this, ()| {
            let runtime = this.runtime()?;

            runtime.construction()?;

            crate::core::objects::validate_canvas(&runtime.world.borrow().borrow(), this.entity)
                .map_err(mlua::Error::runtime)?;

            Ok(super::resources::TextureHandle {
                texture: crate::core::objects::CanvasTexture {
                    scene: crate::core::objects::scene_identity(&runtime.world.borrow()),
                    entity: this.entity,
                },
                runtime: this.runtime.clone(),
            })
        });
        methods.add_method("camera_rect", |_, this, ()| {
            let runtime = this.runtime()?;
            let world = runtime.world.borrow();
            let world = world.borrow();

            crate::core::objects::validate_canvas(&world, this.entity)
                .map_err(mlua::Error::runtime)?;

            let settings = world
                .get::<&crate::core::objects::CanvasSettings>(this.entity)
                .map_err(mlua::Error::external)?;
            let camera = world
                .get::<&crate::core::components::Camera2D>(this.entity)
                .map_err(|_| mlua::Error::runtime("Camera rectangle requires a 2D canvas."))?;
            let (width, height) = settings.resolution();
            let width = width as f32 / camera.camera_zoom;
            let height = height as f32 / camera.camera_zoom;

            Ok(super::value::RectHandle(crate::core::types::Rect::new(
                camera.camera_position.x - width * 0.5,
                camera.camera_position.y - height * 0.5,
                width,
                height,
            )))
        });
        methods.add_method("uniform", |_, this, name: String| this.uniform(&name));
        methods.add_method("inputs", |_, this, inputs: Table| {
            extension::configure_inputs(this, inputs)
        });
        methods.add_method("state", |lua, this, ()| {
            let runtime = this.runtime()?;
            let world = runtime.world.borrow();
            let world = world.borrow();

            world
                .get::<&crate::core::components::Simulation>(this.entity)
                .map_err(mlua::Error::external)?
                .read_state::<extension::ScriptState, _>(|state| state.data.value(lua))
        });

        for (name, checkpoint) in [("update", false), ("checkpoint", true)] {
            methods.add_method(name, move |_, this, ()| {
                let runtime = this.runtime()?;

                runtime.construction()?;

                runtime.animator.borrow().assert_finite_scope();

                let world = runtime.world.borrow();
                let world = world.borrow();
                let mut simulation = world
                    .get::<&mut crate::core::components::Simulation>(this.entity)
                    .map_err(mlua::Error::external)?;
                let time = runtime.animator.borrow().time();

                if checkpoint {
                    simulation.schedule_checkpoint(time);
                } else {
                    simulation.schedule_update(time);
                }

                runtime
                    .operation_keys
                    .borrow_mut()
                    .entry(this.entity)
                    .or_default()
                    .push(format!("{name}:{time}"));

                Ok(())
            });
        }

        methods.add_method("mutate", |_, this, callback: Function| {
            let runtime = this.runtime()?;

            runtime.construction()?;

            extension::validate_update(&runtime.lua, &callback)?;

            let key = runtime.callback_source(&callback)?;
            let callback_id = runtime.mutations.borrow().len();

            runtime.mutations.borrow_mut().push(callback);
            runtime
                .operation_keys
                .borrow_mut()
                .entry(this.entity)
                .or_default()
                .push(format!("{}:{key}", runtime.animator.borrow().time()));

            let entity = this.entity;

            runtime
                .world
                .borrow()
                .borrow()
                .get::<&mut crate::core::components::Simulation>(entity)
                .map_err(mlua::Error::external)?
                .schedule_fallible_mutation::<extension::ScriptState>(
                    runtime.animator.borrow().time(),
                    move |state| {
                        let result: Result<()> = (|| {
                            let runtime = extension::runtime(state.runtime)?;
                            let callback = runtime.mutations.borrow()[callback_id].clone();
                            let value = state.data.value(&runtime.lua)?;

                            callback.call::<()>(value.clone())?;

                            state.data = super::snapshot::Snapshot::read(value)?;

                            Ok(())
                        })();

                        result.map_err(|error| {
                            extension::runtime(state.runtime).map_or_else(
                                |_| format!("Mutation {entity:?}: {error}"),
                                |runtime| runtime.diagnostic("Mutation", entity, &error),
                            )
                        })
                    },
                );

            Ok(())
        });
        methods.add_method("signal", |_, this, callback: Function| {
            let runtime = this.runtime()?;

            runtime.construction()?;

            let object = this.clone();
            let weak = this.runtime.clone();
            let signal = engine(|| {
                runtime.animator.borrow().signal(this.entity, move |frame| {
                    let Some(runtime) = weak.upgrade() else {
                        return;
                    };

                    runtime
                        .deadline
                        .set(Instant::now() + Duration::from_millis(100));
                    runtime.writes.replace(Some(Vec::new()));

                    let result = (|| {
                        let info = runtime.lua.create_table()?;

                        info.set("time", frame.time)?;

                        info.set("index", frame.index)?;

                        info.set("dt", frame.dt)?;

                        callback.call::<()>((object.clone(), info))
                    })();
                    let writes = runtime.writes.take().unwrap_or_default();

                    match result {
                        Ok(()) => {
                            let world = runtime.world.borrow();
                            let world = world.borrow();

                            for (entity, target, value) in writes {
                                let old = target.get(&world, entity);

                                runtime.animator.borrow().signals().record_target_override(
                                    entity,
                                    target.clone(),
                                    old,
                                );

                                target.set(&world, entity, value);
                            }
                        }

                        Err(error) => runtime.errors.borrow_mut().push(runtime.diagnostic(
                            "Signal",
                            object.entity,
                            error,
                        )),
                    }
                })
            })?;

            Ok(SignalHandle(signal))
        });
    }
}
struct SignalHandle(crate::core::SignalHandle);
impl UserData for SignalHandle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("stop", |_, this, ()| engine(|| this.0.stop()));
    }
}

#[derive(Clone)]
pub(super) struct PropertyHandle {
    pub object: ObjectHandle,
    pub target: TrackTarget,
    pub channel: Option<u8>,
}
impl PropertyHandle {
    pub(super) fn value(&self) -> Result<TrackValue> {
        let runtime = self.object.runtime()?;

        if let Some(writes) = runtime.writes.borrow().as_ref() {
            if let Some((_, _, value)) = writes.iter().rev().find(|(entity, target, _)| {
                *entity == self.object.entity && target.same(&self.target)
            }) {
                return Ok(value.clone());
            }
        }

        if runtime.building.get() {
            return engine(|| {
                runtime.animator.borrow().sample_scheduled(
                    &runtime.world.borrow().borrow(),
                    self.object.entity,
                    &self.target,
                )
            });
        }

        let value = self
            .target
            .get(&runtime.world.borrow().borrow(), self.object.entity);

        Ok(value)
    }

    fn convert(&self, lua: &Lua, value: Value) -> Result<TrackValue> {
        self.parse_value(lua, value, true)
    }

    pub(super) fn parse_value(
        &self,
        lua: &Lua,
        value: Value,
        validate: bool,
    ) -> Result<TrackValue> {
        let expected = self.value()?;

        if let Some(channel) = self.channel {
            let TrackValue::F32(number) =
                value::from_lua(lua, value, &TrackValue::F32(0.0), TrackChoices::None)?
            else {
                unreachable!()
            };

            if !number.is_finite() {
                return Err(mlua::Error::runtime("Property values must be finite."));
            }

            let mut result = expected.clone();

            match &mut result {
                TrackValue::Vector2(v) => v[channel as usize] = number,
                TrackValue::Vector3(v) => v[channel as usize] = number,
                TrackValue::Color(v) => {
                    let mut rgba = v.rgba();

                    rgba[channel as usize] = number;

                    *v = rgba.into();
                }
                TrackValue::Paint(v) => {
                    let mut rgba = v.color.rgba();

                    rgba[channel as usize] = number;
                    v.color = rgba.into();
                }
                TrackValue::Quad(v) => {
                    let mut channels = [v.a, v.b, v.c, v.d];

                    channels[channel as usize] = number;

                    *v = channels.into();
                }
                _ => return Err(mlua::Error::runtime("Unsupported subchannel.")),
            };

            if validate {
                self.validate(&result)?;
            }

            return Ok(result);
        }

        let choices = match &self.target {
            TrackTarget::Property { info, .. } => info.choices,
            _ => TrackChoices::None,
        };
        let value = value::from_lua(lua, value, &expected, choices)?;

        if !validate {
            return Ok(value);
        }

        self.validate(&value)?;

        Ok(value)
    }

    pub(super) fn validate(&self, value: &TrackValue) -> Result<()> {
        value.validate().map_err(mlua::Error::runtime)?;

        if let (TrackTarget::Property { type_id, .. }, TrackValue::String(text)) =
            (&self.target, value)
        {
            use crate::core::objects::{Latex2DShape, Latex3DShape, validate_latex};

            if *type_id == std::any::TypeId::of::<Latex2DShape>()
                || *type_id == std::any::TypeId::of::<Latex3DShape>()
            {
                validate_latex(text).map_err(mlua::Error::runtime)?;
            }
        }

        if let TrackTarget::Dynamic(schema) = &self.target {
            schema.validate(value).map_err(mlua::Error::runtime)?;
        } else if self.target.clamp(value.clone()) != *value {
            return Err(mlua::Error::runtime(
                "Property is outside its allowed range.",
            ));
        }

        Ok(())
    }

    pub(super) fn set(&self, lua: &Lua, value: Value) -> Result<()> {
        let runtime = self.object.runtime()?;
        let value = self.convert(lua, value)?;

        if let Some(writes) = runtime.writes.borrow_mut().as_mut() {
            writes.push((self.object.entity, self.target.clone(), value));

            return Ok(());
        }

        runtime.construction()?;

        self.target
            .set(&runtime.world.borrow().borrow(), self.object.entity, value);

        Ok(())
    }
}
impl UserData for PropertyHandle {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("signal", |lua, this, callback: Function| {
            use mlua::ObjectLike;

            let property = this.clone();
            let callback = lua.create_function(move |_, (_, frame): (Value, Table)| {
                callback.call::<()>((property.clone(), frame))
            })?;

            lua.create_userdata(this.object.clone())?
                .call_method::<Value>("signal", callback)
        });
        methods.add_method("get", |lua, this, ()| {
            let value = this.value()?;

            if let Some(channel) = this.channel {
                return Ok(Value::Number(value.channel(channel) as f64));
            }

            value::to_lua(lua, value)
        });
        methods.add_method("set", |lua, this, value: Value| this.set(lua, value));
        methods.add_meta_method(MetaMethod::Index, |_, this, name: String| {
            let channel = super::animation::channel(&this.value()?, &name)?;

            Ok(Self {
                channel: Some(channel),
                ..this.clone()
            })
        });
        methods.add_method(
            "rotate",
            |_, this, (axis, angle): (mlua::UserDataRef<value::ValueHandle>, f32)| {
                let runtime = this.object.runtime()?;

                runtime.construction()?;

                let (TrackValue::Quaternion(from), TrackValue::Vector3(axis)) =
                    (this.value()?, &axis.0)
                else {
                    return Err(mlua::Error::runtime(
                        "Rotation needs a quaternion property and vec3 axis.",
                    ));
                };

                if !axis.is_finite() || axis.length_squared() <= f32::EPSILON || !angle.is_finite()
                {
                    return Err(mlua::Error::runtime(
                        "Rotation needs a nonzero finite axis and finite angle.",
                    ));
                }

                let axis = axis.normalize();
                let from = crate::core::normalized_quaternion(from);
                let to = TrackValue::Quaternion(crate::core::normalized_quaternion(
                    from * glam::Quat::from_axis_angle(axis, angle),
                ));

                super::animation::AnimationDefinition::from_task(
                    this.object.clone(),
                    Task::RuntimeTween {
                        entity: this.object.entity,
                        target: this.target.clone(),
                        from: TrackValue::Quaternion(from),
                        to,
                        rotation: Some((axis, angle)),
                        duration: 1.0,
                        easing: Easing::default(),
                        mask: 1,
                        relative: 0,
                        implicit: true,
                    },
                )
            },
        );

        for (name, op) in [
            ("to", super::animation::Operation::To),
            ("by", super::animation::Operation::By),
        ] {
            methods.add_method(name, move |lua, this, value: Value| {
                super::animation::AnimationDefinition::property(lua, this.clone(), None, value, op)
            });
        }

        methods.add_method("from", |lua, this, (from, to): (Value, Value)| {
            super::animation::AnimationDefinition::property(
                lua,
                this.clone(),
                Some(from),
                to,
                super::animation::Operation::From,
            )
        });
    }
}

impl crate::core::SceneRuntime for Runtime {
    fn check(&self) -> std::result::Result<(), String> {
        self.errors.borrow().first().cloned().map_or(Ok(()), Err)
    }
}
impl Runtime {
    pub(super) fn draw_call<T>(&self, f: impl FnOnce() -> Result<T>) -> Result<T> {
        self.deadline
            .set(Instant::now() + Duration::from_millis(100));

        struct Restore<'a>(&'a Cell<bool>, bool);

        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.0.set(self.1);
            }
        }

        let _restore = Restore(&self.drawing, self.drawing.replace(true));

        f()
    }
}
impl Drop for Runtime {
    fn drop(&mut self) {
        extension::release_runtime(self.id);

        self.assets.borrow_mut().clear();

        super::resources::release_unused();
    }
}
impl Runtime {
    fn allocate(&self, options: &Table, kind: &str) -> Result<(String, hecs::Entity)> {
        let id = options.get::<Option<String>>("id")?;
        let key = if let Some(id) = &id {
            if id.is_empty() || id.starts_with('@') {
                return Err(mlua::Error::runtime(
                    "Explicit IDs must be nonempty and cannot start with @.",
                ));
            }

            id.clone()
        } else {
            let n = self.anonymous.get();

            self.anonymous.set(n + 1);

            format!("@anonymous-{n}")
        };

        if self.definitions.borrow().contains_key(&key) {
            return Err(mlua::Error::runtime(format!(
                "Duplicate object ID '{key}'."
            )));
        }

        let previous = self.previous.borrow();
        let entity = id
            .as_ref()
            .and_then(|id| previous.get(id))
            .filter(|(previous_kind, _)| previous_kind == kind)
            .map(|(_, entity)| *entity)
            .unwrap_or_else(|| self.world.borrow().borrow_mut().spawn(()));

        Ok((key, entity))
    }

    pub(super) fn diagnostic(
        &self,
        phase: &str,
        entity: hecs::Entity,
        error: impl std::fmt::Display,
    ) -> String {
        let id = self
            .definitions
            .borrow()
            .iter()
            .find(|(_, definition)| definition.entity == entity)
            .map(|(id, _)| id.clone())
            .unwrap_or_else(|| format!("{entity:?}"));

        format!("{phase} object '{id}': {error}")
    }

    pub(super) fn callback_source(&self, callback: &Function) -> Result<String> {
        let info = callback.info();
        let path = info
            .source
            .as_deref()
            .and_then(|s| s.strip_prefix('@'))
            .ok_or_else(|| {
                mlua::Error::runtime("Callbacks must be defined in a project source file.")
            })?;

        self.source(Path::new(path))?;

        super::callback::key(callback)
    }

    fn simulation_key(&self, entity: hecs::Entity) -> String {
        let callbacks = self.callbacks.borrow();
        let callback = &callbacks[&entity];
        let world = self.world.borrow();
        let world = world.borrow();
        let auto_update = TrackTarget::Property {
            type_id: std::any::TypeId::of::<crate::core::components::Simulation>(),
            info: <crate::core::components::Simulation as crate::core::Trackable>::track(0),
        };
        let own_input = [("auto_update".to_owned(), entity, auto_update, None)];
        let inputs = callback
            .inputs
            .iter()
            .chain(own_input.iter())
            .map(|(name, entity, target, channel)| {
                let animation = world
                    .get::<&crate::core::components::Animation>(*entity)
                    .ok();
                let tracks = animation.as_ref().map(|a| {
                    a.tracks
                        .iter()
                        .filter(|t| t.track.target.same_field(target))
                        .map(|t| format!("{:?}", t.track))
                        .collect::<Vec<_>>()
                });

                format!(
                    "{name}:{entity:?}:{channel:?}:{:?}:{tracks:?}",
                    target.get(&world, *entity)
                )
            })
            .collect::<Vec<_>>();
        let node = world.get::<&TreeNode>(entity).ok();
        format!(
            "{}|{}|{inputs:?}|{:?}|{:?}|{:?}",
            self.fps,
            callback.simulation_key,
            node.as_ref().map(|n| n.lifetime),
            self.operation_keys.borrow().get(&entity),
            callback
                .sounds
                .iter()
                .map(|(name, sound)| (name, sound.fingerprint()))
                .collect::<Vec<_>>()
        )
    }
}
#[cfg(test)]
mod extension_tests {
    use super::*;
    const SOURCE: &str = r##"
local settings=k.component('Settings', { speed={default=2,min=0,max=20}})
local counter=k.object_2d('Counter', {
    components={settings}, state={total=0}, inputs={speed='speed'},
    on_update=function(self,frame,inputs) local state=self.state;
        state.total=state.total+inputs.speed*frame.dt
    end,
    on_bounds=function(self) local props=self; local state=self.state; return k.rect(10, 20, 30, 40) end,
    on_draw=function(self,ctx) local props=self; local state=self.state;
        ctx:rect(10,20,30,40,props.fill)
    end,
})
return function()
    local counter=counter({id='counter',fill=k.color('#ff0000')})
    k.world_2d():add(counter)
    counter:to {speed = 8}:play(3, 'linear')
    k.wait(1)
end
"##;
    fn sources(text: &str) -> Sources {
        [(PathBuf::from("counter.lua"), text.to_owned())].into()
    }
    fn load(text: &str) -> LuaScene {
        LuaScene::load(
            ProjectContext::new(".").unwrap(),
            "counter.lua",
            sources(text),
            (100, 100),
            60,
            Margin::default(),
        )
        .unwrap()
    }
    fn total(scene: &LuaScene) -> f64 {
        let world = scene.scene.world();

        world
            .get::<&crate::core::components::Simulation>(scene.entity("counter").unwrap())
            .unwrap()
            .read_state::<extension::ScriptState, _>(|state| {
                state
                    .data
                    .value(&scene.runtime.lua)
                    .unwrap()
                    .as_table()
                    .unwrap()
                    .get("total")
                    .unwrap()
            })
    }

    #[test]
    fn required_module_bounds_can_read_scene_containers() {
        let module = SOURCE.replace(
            "return k.rect(10, 20, 30, 40)",
            "assert(k.root() ~= nil); assert(k.world_3d():get('ambient_intensity') > 0); assert(not pcall(function() k.root():add(k.world_2d()) end)); return k.rect(10, 20, k.world_2d():camera_rect().width, 40)",
        );
        let sources = [
            (
                PathBuf::from("counter.lua"),
                "return require('modules.counter')".to_owned(),
            ),
            (PathBuf::from("modules/counter.lua"), module),
        ]
        .into();
        let scene = LuaScene::load(
            ProjectContext::new(".").unwrap(),
            "counter.lua",
            sources,
            (100, 100),
            60,
            Margin::default(),
        )
        .unwrap();
        let entity = scene.entity("counter").unwrap();
        let bounds = super::super::drawing::bounds_2d(&scene.scene.world(), entity);

        assert!(
            scene.runtime.errors.borrow().is_empty(),
            "{:?}",
            scene.runtime.errors.borrow()
        );
        assert_eq!(bounds, skia_safe::Rect::from_xywh(10.0, 20.0, 100.0, 40.0));
    }

    #[test]
    fn canvas_ambient_lighting_animates_and_seeks_independently() {
        use crate::core::{objects::AmbientLight3D, types::Color};

        let scene = load(
            r##"
return function()
    local world = k.world_3d()
    local other = k.canvas_3d{
        id = 'other',
        ambient_color = k.color('#0000FF'),
        ambient_intensity = 0.2,
    }
    k.root():add(other)
    assert(math.abs(world.ambient_intensity:get() - 0.4) < 0.000001)
    world:to {
        ambient_color = k.color('#FF0000'),
        ambient_intensity = 0,
    }:play(2, 'linear')
end
"##,
        );

        for (time, intensity, color) in [
            (2.0, 0.0, Color::RED),
            (1.0, 0.2, Color::new(1.0, 0.5, 0.5, 1.0)),
            (0.0, 0.4, Color::WHITE),
        ] {
            scene.update(time).unwrap();

            let world = scene.scene.world();
            let ambient = world
                .get::<&AmbientLight3D>(scene.scene.world_3d().entity())
                .unwrap();
            let other = world
                .get::<&AmbientLight3D>(scene.entity("other").unwrap())
                .unwrap();

            assert!((ambient.ambient_intensity - intensity).abs() < 1e-6);
            assert_eq!(ambient.ambient_color, color);
            assert_eq!(other.ambient_intensity, 0.2);
            assert_eq!(other.ambient_color, Color::BLUE);
        }
    }

    #[test]
    fn canvas_filters_are_animatable_enums_in_lua() {
        use crate::core::objects::{CanvasFilter, CanvasSettings};

        let scene = load(
            r#"
return function()
    local two = k.canvas_2d{id='two', resolution={2, 2}}
    local three = k.canvas_3d{id='three', resolution={2, 2}, filter='linear'}
    k.root():add(two)
    k.root():add(three)
    assert(two.filter:get() == 'nearest')
    assert(three.filter:get() == 'linear')
    two:to {filter='linear'}:play(1, 'linear')
    three:to {filter='nearest'}:play(1, 'linear')
end
"#,
        );

        for (time, two, three) in [
            (2.0, CanvasFilter::Linear, CanvasFilter::Nearest),
            (0.0, CanvasFilter::Nearest, CanvasFilter::Linear),
        ] {
            scene.update(time).unwrap();

            let world = scene.scene.world();

            assert_eq!(
                world
                    .get::<&CanvasSettings>(scene.entity("two").unwrap())
                    .unwrap()
                    .filter,
                two
            );
            assert_eq!(
                world
                    .get::<&CanvasSettings>(scene.entity("three").unwrap())
                    .unwrap()
                    .filter,
                three
            );
        }
    }

    #[test]
    fn canvas_2d_camera_rect_uses_resolution_and_zoom_and_ignores_rotation() {
        let _scene = load(
            r#"
return function()
    local canvas = k.canvas_2d{
        resolution={800, 600},
        camera_position=k.vec2(10, 20),
        camera_zoom=2,
        camera_rotation=1.25,
    }
    local rect = canvas:camera_rect()
    assert(rect.x == -190 and rect.y == -130)
    assert(rect.width == 400 and rect.height == 300)
end
"#,
        );
    }

    #[test]
    fn simulation_seek_visual_reload_and_logic_replay() {
        let mut scene = load(SOURCE);

        scene.update(3.0).unwrap();

        let expected = total(&scene);

        scene.update(0.5).unwrap();
        scene.update(3.0).unwrap();

        assert_eq!(total(&scene), expected);

        let entity = scene.entity("counter");

        scene
            .reload(sources(&SOURCE.replace("#ff0000", "#00ff00")))
            .unwrap();

        assert_eq!(scene.entity("counter"), entity);
        assert_eq!(total(&scene), expected);
        assert_eq!(
            scene.runtime.simulation_steps.get(),
            0,
            "Visual edits must reuse compatible history."
        );

        let source = SOURCE.replace("inputs.speed*frame.dt", "2*inputs.speed*frame.dt");

        scene.reload(sources(&source)).unwrap();

        let clean = load(&source);

        clean.update(3.0).unwrap();

        assert_eq!(total(&scene), total(&clean));
        assert!(scene.runtime.simulation_steps.get() > 0);

        let before = total(&scene);

        assert!(
            scene
                .reload(sources(&source.replace(
                    "state.total=state.total+2*inputs.speed*frame.dt",
                    "state.total=99; error('Update failed')"
                )))
                .is_err()
        );
        assert_eq!(total(&scene), before);
    }
    #[test]
    fn sliced_seek_publishes_only_after_validation() {
        let scene = load(
            r#"
return function()
    local sound = k.audio{source=k.audio_synth{preset="click"}}
    local counter = k.object_2d("Counter", {
        state={total=0},
        on_update=function(self, frame, inputs)
            self.state.total = self.state.total + 1
            if frame.index % 10 == 0 then inputs.hit:play() end
        end
    })({id="counter"})
    counter:inputs{hit=sound}
    k.world_2d():add(counter)
    k.wait(3)
end
"#,
        );
        assert!(scene.can_replay_in_place());
        let initial = total(&scene);
        let initial_audio = scene.runtime.audio.borrow().step_events;
        let mut replay = SeekReplay::new(&scene);
        assert!(
            !replay
                .advance(&scene, 2.0, Instant::now(), |_| panic!(
                    "Incomplete replay."
                ))
                .unwrap()
        );
        assert_eq!(scene.scene.time(), 0.0);
        assert_eq!(total(&scene), initial);
        drop(replay);

        let mut replay = SeekReplay::new(&scene);
        let deadline = Instant::now() + Duration::from_secs(2);
        assert!(
            replay
                .advance(&scene, 2.0, deadline, |_| Err("Drawing failed.".into()))
                .is_err()
        );
        assert_eq!(scene.scene.time(), 0.0);
        assert_eq!(total(&scene), initial);
        assert_eq!(scene.runtime.audio.borrow().step_events, initial_audio);

        let mut replay = SeekReplay::new(&scene);
        while !replay
            .advance(
                &scene,
                1.0,
                Instant::now() + Duration::from_millis(8),
                |_| Ok(()),
            )
            .unwrap()
        {}
        assert_eq!(scene.scene.time(), 1.0);
        assert_eq!(total(&scene), initial + 60.0);
        assert_eq!(scene.runtime.audio.borrow().step_events, initial_audio + 6);
    }

    #[test]
    fn dependent_simulations_sample_each_step_and_replay_only_changed_dependencies() {
        let source = r#"
return function()
    local a = k.object_2d('A', {
        state={total=0},
        on_update=function(self,frame) local state=self.state; state.total=state.total+1 end,
    })({id='source'})
    local b = k.object_2d('B', {
        state={total=0}, inputs={source=a},
        on_update=function(self,frame,inputs) local state=self.state; state.total=state.total+inputs.source.total end,
    })({id='counter'})
    k.world_2d():add(a)
    k.world_2d():add(b)
    k.wait(4)
end
"#;
        let mut scene = load(source);

        scene.update(3.0).unwrap();

        let expected = 181.0 * 182.0 / 2.0;

        assert_eq!(total(&scene), expected);

        scene.update(0.5).unwrap();
        scene.update(3.0).unwrap();

        assert_eq!(total(&scene), expected);

        scene
            .reload(sources(&format!("-- A comment.\n{source}")))
            .unwrap();

        assert_eq!(scene.runtime.simulation_steps.get(), 0);

        let changed = source.replace("state.total+1", "state.total+2");

        scene.reload(sources(&changed)).unwrap();

        let clean = load(&changed);

        clean.update(3.0).unwrap();

        assert_eq!(total(&scene), total(&clean));
        assert_eq!(total(&scene), expected * 2.0);

        let cycle = changed.replace("k.wait(4)", "a:inputs{source=b}; k.wait(4)");
        let error = scene.reload(sources(&cycle)).err().unwrap().to_string();

        assert!(error.contains("cycle"), "{error}");
        assert_eq!(total(&scene), expected * 2.0);
    }

    #[test]
    fn simulation_libraries_ignore_hidden_mutations_and_support_owned_values() {
        let source = r#"
local hidden=0
math.sin=function() hidden=hidden+1; return hidden end
local counter=k.object_2d('Counter', {state={total=0},inputs={}, on_update=function(self) local state=self.state;
    local values=require('kinematic')
    state.total=state.total+values.vec2(3,4):length()+math.sin(0)
end})
return function()
    local a=counter({id='counter'})
    k.world_2d():add(a)
    k.wait(1)
end
"#;
        let scene = load(source);

        scene.update(1.0).unwrap();

        assert_eq!(total(&scene), 305.0);

        scene.update(0.0).unwrap();
        scene.update(1.0).unwrap();

        assert_eq!(total(&scene), 305.0);
    }

    #[test]
    fn life_and_manual_operations_reproduce_playback_seek_and_reload() {
        let source = include_str!("../tests/fixtures/life.lua");
        let state = |scene: &LuaScene, id: &str| {
            scene
                .scene
                .world()
                .get::<&crate::core::components::Simulation>(scene.entity(id).unwrap())
                .unwrap()
                .read_state::<extension::ScriptState, _>(|state| format!("{:?}", state.data))
        };
        let mut scene = load(source);

        for frame in 0..=120 {
            scene.update(frame as f32 / 60.0).unwrap();
        }

        let expected = state(&scene, "life");

        scene.update(0.0).unwrap();
        scene.update(2.0).unwrap();

        assert_eq!(state(&scene, "life"), expected);

        scene
            .reload(sources(&format!("-- Visual edit.\n{source}")))
            .unwrap();

        assert_eq!(state(&scene, "life"), expected);
        assert_eq!(scene.runtime.simulation_steps.get(), 0);

        let changed = source.replace("% 6", "% 4");

        scene.reload(sources(&changed)).unwrap();

        let clean = load(&changed);

        clean.update(2.0).unwrap();

        assert_eq!(state(&scene, "life"), state(&clean, "life"));

        let manual = load(
            r#"
local definition=k.object_2d('Definition', {state={total=0},inputs={},on_update=function(self) local state=self.state; state.total=state.total+1 end})
return function()
    local obj=definition({id='counter',auto_update=false})
    k.world_2d():add(obj)
    k.wait(0.5)
    obj:mutate(function(state) state.total=state.total+5 end)
    obj:update()
    obj:checkpoint()
    k.wait(0.5)
end
"#,
        );

        manual.update(1.0).unwrap();

        assert_eq!(total(&manual), 6.0);

        manual.update(0.0).unwrap();

        assert_eq!(total(&manual), 0.0);

        manual.update(1.0).unwrap();

        assert_eq!(total(&manual), 6.0);
    }

    #[test]
    fn legacy_inspector_overrides_are_ignored() {
        let root =
            std::env::temp_dir().join(format!("kinematic-no-overrides-{}", std::process::id()));

        std::fs::create_dir_all(root.join("kinematic")).unwrap();

        let legacy = root.join("kinematic/overrides.ron");

        std::fs::write(&legacy, "Obsolete contents.").unwrap();

        let mut scene = LuaScene::load(
            ProjectContext::new(&root).unwrap(), "counter.lua",
            sources("return function() local a=k.circle{id='ball',radius=4}; k.world_2d():add(a); a:to{radius=8}:play(1,'linear') end"),
            (100, 100), 60, Margin::default(),
        ).unwrap();

        scene.update(1.0).unwrap();

        let entity = scene.entity("ball").unwrap();
        let target = native::property(&scene.scene.world(), entity, "radius").unwrap();

        assert_eq!(
            target.get(&scene.scene.world(), entity),
            TrackValue::F32(8.0)
        );
        assert!(
            !scene
                .dependencies()
                .contains(Path::new("kinematic/overrides.ron"))
        );

        scene.persist_prepared().unwrap();

        assert_eq!(
            std::fs::read_to_string(legacy).unwrap(),
            "Obsolete contents."
        );

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn custom_text_reuses_the_default_font_for_integer_labels() {
        let scene = load(&SOURCE.replace(
            "ctx:rect(10,20,30,40,props.fill)",
            "for n=-50,50 do ctx:text(tostring(n), 10, 40, 16, props.fill) end",
        ));
        let mut surface = skia_safe::surfaces::raster_n32_premul((100, 100)).unwrap();
        let started = Instant::now();

        for _ in 0..3 {
            scene.scene.draw(surface.canvas());
        }

        eprintln!("Integer labels, three frames: {:?}.", started.elapsed());
        assert!(
            scene.runtime.errors.borrow().is_empty(),
            "{:?}",
            scene.runtime.errors.borrow()
        );
        let pixels = surface.peek_pixels().unwrap();

        assert!((0..100).any(|y| (0..100).any(|x| pixels.get_color((x, y)).a() > 0)));
    }

    #[test]
    fn custom_latex_draws_cached_formulas_and_rejects_invalid_submissions() {
        let source = SOURCE.replace(
            "ctx:rect(10,20,30,40,props.fill)",
            r#"
            ctx:save()
            ctx:translate(50, 50)
            ctx:latex([[\frac{x^2}{\sqrt{2}}+\color{blue}{y}]], 0, 0, 20, props.fill)
            ctx:restore()
            "#,
        );
        let scene = load(&source);
        let mut surface = skia_safe::surfaces::raster_n32_premul((100, 100)).unwrap();

        for _ in 0..2 {
            surface.canvas().clear(skia_safe::colors::TRANSPARENT);
            scene.scene.draw(surface.canvas());

            let pixels = surface.peek_pixels().unwrap();
            let colors: Vec<_> = (0..100)
                .flat_map(|y| (0..100).map(move |x| (x, y)))
                .map(|point| pixels.get_color(point))
                .collect();

            assert!(scene.runtime.errors.borrow().is_empty());
            assert!(
                colors
                    .iter()
                    .any(|c| c.a() > 0 && c.r() > 200 && c.b() < 20)
            );
            assert!(
                colors
                    .iter()
                    .any(|c| c.a() > 0 && c.b() > 200 && c.r() < 20)
            );
        }

        for (submission, message) in [
            (
                r#"ctx:latex([[\invalidcommand{x}]], 50, 50, 20, props.fill)"#,
                "Invalid LaTeX",
            ),
            (
                "ctx:latex('x', 50, 50, -1, props.fill)",
                "LaTeX exceeds drawing limits",
            ),
            (
                "ctx:latex('x', 0/0, 50, 20, props.fill)",
                "Drawing coordinates must be finite",
            ),
        ] {
            let source = SOURCE.replace(
                "ctx:rect(10,20,30,40,props.fill)",
                &format!("ctx:rect(10,20,30,40,props.fill); {submission}"),
            );
            let scene = load(&source);

            surface.canvas().clear(skia_safe::colors::TRANSPARENT);
            scene.scene.draw(surface.canvas());

            assert_eq!(surface.peek_pixels().unwrap().get_color((15, 25)).a(), 0);
            assert!(
                scene
                    .runtime
                    .errors
                    .borrow()
                    .iter()
                    .any(|e| e.contains(message))
            );
        }
    }

    #[test]
    fn custom_drawing_uses_displaced_bounds_and_commits_only_complete_callbacks() {
        let source = SOURCE.replace(
            "ctx:rect(10,20,30,40,props.fill)",
            "assert(not pcall(k.view,'3d')); assert(not pcall(k.wait,1)); assert(not pcall(k.circle,{})); ctx:rect(10,20,30,40,props.fill)",
        );
        let scene = load(&source);
        let entity = scene.entity("counter").unwrap();
        let bounds = super::super::drawing::bounds_2d(&scene.scene.world(), entity);

        assert_eq!(bounds, skia_safe::Rect::from_xywh(10.0, 20.0, 30.0, 40.0));

        let mut surface = skia_safe::surfaces::raster_n32_premul((100, 100)).unwrap();

        scene.scene.draw(surface.canvas());

        assert_eq!(surface.peek_pixels().unwrap().get_color((15, 25)).r(), 255);

        let scene = load(&SOURCE.replace(
            "ctx:rect(10,20,30,40,props.fill)",
            "ctx:rect(10,20,30,40,props.fill); error('Draw failed')",
        ));

        surface.canvas().clear(skia_safe::colors::TRANSPARENT);

        scene.scene.draw(surface.canvas());

        assert_eq!(surface.peek_pixels().unwrap().get_color((15, 25)).a(), 0);
        assert!(!scene.runtime.errors.borrow().is_empty());
    }
}

fn event_path(path: &Path) -> PathBuf {
    Path::new("kinematic/scenes")
        .join(path)
        .with_extension("ron")
}

pub(super) const OBJECT_METHODS: &[&str] = &[
    "to",
    "by",
    "from",
    "play",
    "get",
    "prop",
    "add",
    "remove",
    "reparent",
    "texture",
    "uniform",
    "inputs",
    "state",
    "update",
    "checkpoint",
    "mutate",
    "signal",
    "snapshot",
    "save",
    "restore",
    "reset",
    "children",
    "parent",
    "move_to",
    "move_up",
    "move_down",
    "move_to_top",
    "move_to_bottom",
    "on_bounds",
    "box_size",
    "global_matrix",
    "global_position",
    "global_scale",
    "global_rotation",
    "global_opacity",
    "type_name",
    "get_child",
    "ancestor",
    "insert",
    "remove_children",
    "get_pixel_color",
    "focus_camera",
];
