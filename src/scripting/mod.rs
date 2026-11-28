//! Lua project loading and isolated scene revisions.
mod native;
mod project;
pub(crate) use project::AudioClip;
mod runtime;
mod value;

pub use runtime::LuaScene;
pub(crate) use runtime::SeekReplay;
mod sources;
pub use sources::Sources;

pub use project::{LuaProject, MANIFEST, Manifest};

mod definitions;
pub use definitions::definitions;

mod snapshot;

mod adapters;
mod drawing;
mod extension;
mod resources;

mod callback;

pub(crate) fn release_unused() {
    resources::release_unused();

    audio::release_unused();

    drawing::release_unused();
}

mod animation;
mod methods;

mod code;

pub(crate) mod audio;

mod audio_file;
