---
name: rustify-node
description: Add a new Godot node class in Rust (gdext) or port an existing GDScript node to Rust, and wire it into a scene. Use when creating a gameplay entity in `rust/src/`, when asked to "rustify"/port a `.gd` script, or when changing a Rust class's Godot-facing API.
---

# Add or port a node class in Rust

`player.rs` and `door.rs` are the working examples; `godot/scripts/rustified/` holds the GDScript they replaced.
Follow their shape; the crate uses gdext (`godot` crate) 0.5 with the `api-4-7` feature.

## 1. Fix the contract before writing code

Write down (in the task or PR text):

- Class name and base class (`Node2D`, `CharacterBody2D`, `Control`, `RefCounted`, …).
- Child nodes it needs, by exact path (`"DoorPath/DoorPosition"`).
- Exported properties (name, type, default).
- Functions callable from scenes/GDScript, and signals it emits.
- Whether any of it is networked — if yes, do the `netcode-change` skill first.

When porting, list everything the `.gd` exposes — functions, signals, `@export`s, `class_name`, properties set
from outside (e.g. `SceneAuthority.init_packed_scene` assigns arbitrary properties by name) — and find every
user: `grep -rn "<name>" godot/scenes godot/scripts`.

## 2. Write the class

`rust/src/<snake_name>.rs`:

```rust
use godot::classes::{Area2D, INode2D, Node2D};
use godot::obj::WithBaseField;
use godot::prelude::{godot_api, Base, Gd, GodotClass, OnReady};
use crate::logging::{Level, Log};

#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Thing {
    #[export]
    #[init(val = 1.0)]
    speed: f64,
    #[init(node = "DetectionArea")]
    area: OnReady<Gd<Area2D>>,
    #[init(val = OnReady::manual())]
    log_ref: OnReady<Gd<Log>>,

    base: Base<Node2D>,
}

#[godot_api]
impl INode2D for Thing {
    fn ready(&mut self) {
        self.log_ref.init(Log::create(Level::Trace, self.base().get_path()));
    }

    fn physics_process(&mut self, delta: f64) { /* … */ }
}

#[godot_api]
impl Thing {
    #[func]
    fn on_something(&mut self, body: Gd<Node2D>) { /* … */ }
}
```

Then add `mod <snake_name>;` to `rust/src/lib.rs`.

Notes for gdext 0.5:

- Virtuals come from the `I<Base>` trait (`INode2D`, `ICharacterBody2D`, …) and are named without the
  underscore (`ready`, `physics_process`, `unhandled_input`).
- Engine calls take `impl AsArg<…>`: pass `"literal"` or `&gstring` directly, without `.into()`
  (see `is_action_pressed("ui_mouse")` in `player.rs`).
- Engine classes are imported from `godot::classes`; the prelude only re-exports the most common ones.
- `self.base()` / `self.base_mut()` reach the base node; do not hold a `base_mut()` across another call on `self`.
- `Level` is passed from GDScript as a string (`"Trace"`), from Rust as `Level::Trace`.
- Put decisions and arithmetic in plain functions/structs without `Gd<>` and unit-test them.
- Unsure about a signature? Read the generated bindings in `rust/target/debug/build/godot-core-*/out/classes/`
  or the crate source in `~/.cargo/registry/src/*/godot-core-0.5.*/`.

## 3. Wire the scene

Smallest possible `.tscn` edit (or ask Mochi):

- Root (or the node) becomes `type="Thing"`; remove its old `script = ExtResource(...)` line and the matching
  `[ext_resource type="Script" …]` entry, and decrement `load_steps`.
- Exported values that differed from the default stay as properties on the node (`speed = 125.0`).
- `[connection signal="…" from="…" to="." method="on_something"]` must name a `#[func]`.
- Child nodes must exist at the paths given in `#[init(node = …)]`.
- GDScript that used the old `class_name` keeps working only if the Rust class has the same name.

## 4. Retire the GDScript

Move the old script to `godot/scripts/rustified/` (current habit) or delete it — and its `.gd.uid` if present.
Make sure no scene still references it: `grep -rn "<script>.gd" godot/`.

## 5. Verify and record

1. `cargo check --tests && cargo test` in `rust/` (`rust-build` skill).
2. Grep both directions: every Rust-side name used in `godot/`, every `godot/`-side use backed by Rust.
3. The engine cannot be run here: give the manual check (open the scene, no errors in output, behaviour as
   before) using the `run-game` skill.
4. Update `doc/ARCHITECTURE.md` (Rust side table, scene table) and log it via `track-progress`.

## Cautionary example

`rust/src/loading_scene.rs` is an abandoned port: it tried to redesign the state machine during the port and
never compiled. Port behaviour one-to-one first; refactor after it runs.
