//! Game rules as plain Rust: no `Gd<>`, no engine calls, so they run under `cargo test` and in the
//! headless balance simulator (`src/bin/sim.rs`). The Godot classes in the crate root wrap these.

pub mod creature;
pub mod fixtures;
pub mod graph;
pub mod noise;
pub mod rng;
pub mod state;
