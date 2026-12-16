mod creature;
mod door;
mod player;
mod room;
mod ship;
// mod loading_scene;
mod logging;
pub mod rules;
mod util;

use godot::prelude::*;

struct SpacersExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SpacersExtension {}
