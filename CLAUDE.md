# Spacers

Co-op multiplayer spaceship game (2D, top-down). Godot 4.7 project in `godot/`, gameplay nodes written in Rust
(godot-rust/gdext) in `rust/`, loaded as a GDExtension. Networking is Steam lobbies + `SteamMultiplayerPeer`
(GodotSteam 4.24 GDExtension in `godot/addons/godotsteam/`), on a stock Godot 4.7.2 editor with Steam running.

Status: early prototype (lobby, chat, ship model, host-owned doors, noise and one creature, down and revive).
See `doc/PROGRESS.md`.

## Layout

- `rust/src/` — GDExtension crate `spacers` (`Player`, `Door`, `Room`, `Ship`, `Creature`, `Log`). One file per Godot
  class, registered in `lib.rs`. `rust/src/rules/` holds the game rules as plain Rust (no `Gd<>`), unit-tested.
- `godot/scenes/`, `godot/scripts/` — scenes and GDScript glue (autoloads in `scripts/global/`, UI, lobby, spawning).
- `godot/scripts/rustified/` — old GDScript versions of nodes already ported to Rust. Reference only, not attached to any scene.
- `godot/Spacers.gdextension` — points Godot at `rust/target/{debug,release}/libspacers.*`.
- `doc/` — project docs (below). `.claude/agents/`, `.claude/skills/` — the team and its workflows.

## Commands

Run from `rust/`:

```sh
cargo build            # debug lib; Godot hot-reloads it (reloadable = true)
cargo check --tests    # fast type-check
cargo test             # unit tests (pure Rust only; no engine available)
cargo run --bin sim    # balance simulator: many abstract sessions on the rules, prints averages
```

From the repo root, load every script and scene headless (no Steam needed; catches parse errors, missing
classes and broken scene references):

```sh
godot --headless --path godot -s "$PWD/tools/check_godot.gd"   # expect one "CHECK ok" per file
```

With Steam running and logged in, the host flow can be driven headless too (creates a real lobby for a few
seconds; ends with `SMOKE PASS` / `SMOKE FAIL`):

```sh
godot --headless --path godot -s "$PWD/tools/smoke_host.gd" 2>&1 | grep SMOKE
```

Without Steam, host and client can run on one machine in dev mode (ENet): `godot --path godot -- --dev-host`
and `godot --path godot -- --dev-join` (or `-- --dev` and use the menu).

The full-path test plays two game windows from the first menu to the exit button through mouse and keyboard
events only, on a virtual display (needs `Xvfb`; about 80 s). It ends with `SMOKE ALL PASS` and fails on any
error or warning line in the logs. Screenshots of every stage land in `$TMPDIR/spacers-smoke/`:

```sh
tools/smoke_dev.sh                # SMOKE_SHOW=1 tools/smoke_dev.sh to watch it (needs Xephyr)
```

A feature is not done until `tools/smoke_dev.gd` plays it through input: the test may not call game functions
to make something happen (see the `run-game` skill). None of these checks covers a join over Steam (needs
another Steam account). Say exactly which checks you ran. After adding a script with `class_name`, run `godot --headless --path godot --import` once, or
headless runs will not know the class.

## Rules that are easy to get wrong

- A Rust class used in a `.tscn` is referenced by node `type="ClassName"` and by node paths in `#[init(node = "...")]`.
  Renaming a class, a `#[func]`, or a child node breaks scenes silently — grep `godot/` for the name first.
- GDScript calls `Log.create("Trace", get_path())` in almost every script; `Log`'s API is a cross-language contract.
- gdext is the crates.io `godot` 0.5 release built with `api-4-7` (needs Godot 4.7+). Don't raise the API level
  or bump the minor version as a side effect of other work — gdext minors break API.
- Peer id 1 is the lobby host/server. Spawning goes through `PlayerSpawner` (`MultiplayerSpawner`) on the server;
  players have client authority over their own `Player` node. Everything else about the ship is decided by the
  host in `Ship` and sent out; players ask through `Ship.request_interact`.
- In `main.tscn` a room's node name is its place key: doors (`place_a`/`place_b`) and `rules/fixtures.rs` refer
  to it. Renaming a room means changing those too.
- `.tscn`/`.tres`/`.import`/`project.godot` are editor-owned. Make minimal, targeted text edits; never reformat them.
- The game takes its *genre and mechanics* inspiration from semi-co-op spaceship survival board games.
  Keep all names, characters, text, art and scenarios original — see `doc/GAME_DESIGN.md`.

## Docs — read before changing, update after

| File | Use |
|---|---|
| `doc/ARCHITECTURE.md` | How the pieces fit: scene flow, autoloads, Rust classes, netcode |
| `doc/CONVENTIONS.md` | How to write Rust / GDScript / scenes / netcode here |
| `doc/GAME_DESIGN.md` | What the game is meant to become; open design questions |
| `doc/ROADMAP.md` | Milestones and their order |
| `doc/PROGRESS.md` | Current status, known issues, change log — **update on every change** |
| `doc/TEAM.md` | The agent team and who owns what |

After any change that alters behaviour: add a line to the log in `doc/PROGRESS.md`, tick/add items in
`doc/ROADMAP.md`, and fix `doc/ARCHITECTURE.md` if structure changed (the `track-progress` skill does this).
