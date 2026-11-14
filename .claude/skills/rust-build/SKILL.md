---
name: rust-build
description: Build, type-check, test and lint the Spacers Rust GDExtension crate (`rust/`), and diagnose build or library-loading failures. Use after any change under `rust/`, before reporting Rust work as done, or when Godot cannot load `libspacers`.
---

# Build and check the Rust crate

All commands run from `rust/` (or pass `--manifest-path rust/Cargo.toml`).

## The loop

```sh
cargo check --tests     # fast; do this after every edit
cargo test              # pure-Rust unit tests
cargo clippy            # lint
cargo build             # produces target/debug/libspacers.so — what the Godot editor loads
```

- First build downloads and compiles gdext and takes about a minute; later ones are seconds.
- `cargo clippy` is currently clean. Keep it that way.
- Tests run without a Godot engine. Anything that constructs a `Gd<…>` or calls into the engine will fail at
  runtime in `cargo test`; test plain Rust types and logic only (see `util.rs` for the existing example).
- Release build for export: `cargo build --release`.

## Dependencies

`godot = "0.5.5"` from crates.io (gdext) with features `api-4-7`, `experimental-godot-api`, `register-docs`,
`experimental-threads`; plus `chrono`. `rust-version = "1.94"` (gdext 0.5's minimum).

- `api-4-7` fixes the Godot API the library is compiled against: it loads in Godot 4.7 and anything newer, and not in older editors.
  Without an `api-4-x` feature gdext targets its newest supported Godot, and the library would refuse to load
  in an older editor. Raise it only when every machine's GodotSteam editor has moved up, and change
  `compatibility_minimum` in `godot/Spacers.gdextension` with it.
- `cargo update` stays within 0.5.x and is safe; commit the `Cargo.lock` change on its own.
- A new gdext minor (0.6, …) is a breaking upgrade: do it as its own task, read the gdext changelog, and expect
  to touch every class.
- To look up an API as it exists in this version, read the generated bindings in
  `rust/target/debug/build/godot-core-*/out/classes/` or the source in
  `~/.cargo/registry/src/*/godot-core-0.5.*/`.

## How Godot finds the library

`godot/Spacers.gdextension` maps platform → path:

| Platform | Path (relative to `godot/`) |
|---|---|
| Linux | `../rust/target/{debug,release}/libspacers.so` |
| macOS | `../rust/target/{debug,release}/libspacers.dylib` |
| Windows | `../rust/target/x86_64-pc-windows-msvc/{debug,release}/spacers.dll` — build with `--target x86_64-pc-windows-msvc` |

`reloadable = true`: with the editor open, a successful `cargo build` hot-reloads the classes.

## When it goes wrong

| Symptom | Likely cause |
|---|---|
| Godot: "GDExtension dynamic library not found" | No `cargo build` yet, wrong profile, or (Windows) built without the msvc target dir |
| Scene opens with a node type falling back to its base / "class not found" | Class not registered: file missing from `mod` list in `lib.rs`, or the struct lost `#[derive(GodotClass)]` |
| "method not found" on a scene connection or GDScript call | Function is missing `#[func]`, or was renamed — grep `godot/` for the old name |
| Panic in `ready()` about a node | `#[init(node = "…")]` path no longer matches the `.tscn` |
| Godot: extension refuses to load, message about a newer API/version | Built without `api-4-7` (or with a higher level) for an older editor |
| Many compile errors after touching dependencies | `godot` moved to a new minor — restore `Cargo.toml`/`Cargo.lock` |
| `loading_scene.rs` / `cache.rs` errors | Those files are intentionally not in `lib.rs`; do not add them back without finishing them |

## Report

State exactly which of check / test / clippy / build you ran and their results. A green `cargo test` is not
in-game verification — say that the engine was not run.
