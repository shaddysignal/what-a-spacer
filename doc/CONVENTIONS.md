# Conventions

How to make changes here. Where existing code disagrees with this file, follow this file for new code and note
the cleanup in `doc/PROGRESS.md` rather than doing drive-by rewrites.

## Rust vs GDScript — where does code go

- **Rust**: anything that runs per-frame, holds game rules, or represents a gameplay entity (player, door,
  items, enemies, ship systems, turn/round logic). Rule logic should live in plain Rust types with no `Gd<>`
  in them, wrapped by a thin `GodotClass`, so it can be unit-tested with `cargo test`.
- **GDScript**: UI wiring, scene switching, Steam/lobby glue, one-off signal plumbing.
- Port GDScript to Rust only when the node is stable; move the old script to `scripts/rustified/` or delete it
  (see the `rustify-node` skill).

## Rust

- One Godot class per file in `rust/src/`, file named after the class in snake_case, registered with `mod` in `lib.rs`.
- Class shape used here:
  ```rust
  #[derive(GodotClass)]
  #[class(init, base=Node2D)]
  pub struct Thing {
      #[export] #[init(val = 3.0)] speed: f64,              // tunables are exported
      #[init(node = "Child/Path")] child: OnReady<Gd<Node2D>>, // children via OnReady
      #[init(val = OnReady::manual())] log_ref: OnReady<Gd<Log>>,
      base: Base<Node2D>,
  }
  ```
  Initialise `log_ref` first thing in `ready()` with `Log::create(Level::…, self.base().get_path())`.
- Anything callable from a scene connection or GDScript needs `#[func]`. Its name is public API: grep `godot/`
  before renaming.
- Child node paths in `#[init(node = …)]` must match the `.tscn`. Change both together.
- No `unwrap()`/`expect()` on things that depend on the scene or the network; log and bail instead. A panic in a
  `#[func]` is reported by Godot but leaves the node in a half-updated state.
- Avoid new `static mut` / `unsafe`. (`logging.rs` has one; it is on the cleanup list.)
- gdext is the crates.io `godot` 0.5 release with the `api-4-7` feature. Write against that version: when unsure
  of a signature, read `~/.cargo/registry/src/*/godot-core-0.5.*/` (and the generated classes under `rust/target/debug/build/godot-core-*/out/classes/`).
  `cargo update` (patch bumps) is fine; moving to a new gdext minor or raising the `api-4-x` level is its own
  task, because the first breaks source and the second raises the minimum Godot version for everyone.
- Before finishing: `cargo check --tests` and `cargo test` from `rust/`; `cargo clippy` if available. New rule
  logic comes with tests.

## GDScript

- Typed where practical (`var x: int`, `-> void`). `snake_case` for functions/vars, `_on_<source>_<event>` for
  signal handlers, leading `_` for private.
- Each script that logs: `@onready var log_ref = Log.create("Trace", get_path())`. Use `log_ref.*`, not `print`.
- Cross-scene communication goes through `SignalBus` or an autoload's own signals, not `get_node("/root/…")`.
- Scene changes only through `SceneAuthority`. Steam lobby calls only through `SteamNetwork`.
- New files use tabs (Godot default). Existing files mix tabs and 4 spaces — keep each file's existing style.
- Scripts live under `scripts/<scene_name>/`; autoloads under `scripts/global/`.

## Scenes and resources

- `.tscn`, `.tres`, `.import`, `project.godot` are written by the editor. When editing by hand: smallest possible
  diff, keep ids/uids, never reorder or reformat. If a change needs new sub-resources, polygons or tile data,
  describe it for a human to do in the editor instead of hand-writing it.
- New input actions, layers, groups and autoloads go in `project.godot` and get a line in `doc/ARCHITECTURE.md`.
- Don't leave editor placeholder children in committed scenes for runtime-populated lists (the chat and lobby
  lists currently do; on the cleanup list).

## Netcode

- The host (peer 1) is authoritative for game state: spawning, world objects, rules, anything players could
  disagree about. Clients send *requests*; the server validates and replicates.
- In `@rpc("any_peer", …)` handlers, identify the caller with `multiplayer.get_remote_sender_id()`. Never trust a
  peer id passed as an argument.
- Replicate state with `MultiplayerSpawner` / `MultiplayerSynchronizer` where possible; use RPCs for events.
- Every networked change must state, in its PR/commit description: who has authority, what is replicated and how,
  and what happens on late join and on disconnect.
- Client-authoritative movement is a known, accepted shortcut for now (see `doc/PROGRESS.md`).
- The game is a Steam listen server by decision (`doc/ARCHITECTURE.md` → "Decision: listen server"). Follow its
  five "keep a later move cheap" rules: server decides, rules in UI-free Rust, host-is-a-player kept isolated,
  Steam only behind `SteamNetwork`/`SteamState`, hidden information sent only to its owner.
- Test with at least host + one client. Both need different Steam accounts; say plainly when this was not done.
- `tools/smoke_dev.sh` is the two-peer test without Steam. It plays the game through input events only, from
  the menu to the exit button. A new or changed feature gets its steps there, acted by clicks and keys and
  checked by what the state and the screen say; `Ship.debug_*` hooks are only for taking chance out of the
  script, and each use is marked `(hook)`.

## Game content

Mechanics may be inspired by existing games; expression may not be copied. No names, characters, card or rule
text, art, or scenarios from an existing game. Reference material (e.g. rulebook PDFs) stays out of git.

## Commits and docs

- One commit per logical unit: everything that belongs to one change goes together (code, scenes, docs),
  whatever the file types. Do not split by file type or directory, and do not mix unrelated changes.
- Message: a compact, imperative first line, a blank line, then a description of what the commit contains.
- Behaviour change ⇒ update `doc/PROGRESS.md` (log + known issues) and `doc/ROADMAP.md` in the same commit;
  structural change ⇒ also `doc/ARCHITECTURE.md`. Design decisions ⇒ `doc/GAME_DESIGN.md`.
