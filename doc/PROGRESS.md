# Progress

Single place to see where the project stands. Keeper: Kuro (`.claude/agents/kuro.md`); everyone updates it with
their change (use the `track-progress` skill).

Last updated: 2026-12-16

## Status at a glance

| Area | State | Notes |
|---|---|---|
| Build (Rust) | ✅ works | `cargo check --tests`, `cargo test` (35 tests), `cargo clippy --all-targets` (no warnings) and `cargo build` pass (2026-11-18) |
| Dependencies | 🟡 updated, loads in engine, not played | `godot` 0.5.5 (`api-4-7`), `chrono` 0.4.45. GodotSteam 4.24 GDExtension on stock Godot 4.7.2. Rust library loads; all 23 scripts and 12 scenes load headless (2026-11-15) |
| Steam init / lobby create, list, join, leave | 🟡 prototype | Uses test app id 480; fixed lobby name. A failed create or join returns to the menu with the reason (unplayed: cannot be provoked without a second account) |
| Loading screen | ✅ works | GDScript; Rust port abandoned |
| Lobby chat | ✅ works | Steam lobby chat; local only in dev mode. Starts empty (the scene's sample rows are removed at start) |
| Player spawn in life pods | 🟡 prototype | Host decides: caller identified by sender id, one character per peer, only before the session starts, up to the ship's player limit; joiners queue for a free pod |
| Click-to-move + position sync | 🟡 prototype | Client-authoritative. The target is where the click happened (it used to be wherever the pointer was a frame later) |
| Doors | 🟡 prototype | Host-owned: the host decides open/locked/trace and sends it; peers only animate. Door console in Control locks and releases doors. An automatic door stays open 0.4 s after the last body left its sensor |
| Hex map, popup | ⚪ stub | Scenes exist, not instanced; hex map is superseded |
| Ship model (phase A) | 🟡 prototype | Rooms and doors of the scene become a graph in Rust (`rules/`); host tracks who is in which place and tells each player their own; session Lobby → Play → Lost; template id in lobby data |
| Noise and one creature (phase B) | 🟡 prototype, uncalibrated | Entering an empty place may leave a trace on a door; a second trace brings a creature; it roams, hears walking next door, hunts, brings players down; a downed player is carried to a pod and revived. Sneak with Shift |
| Balance simulator | 🟡 first version | `cargo run --bin sim` (from `rust/`): abstract sessions on the courier graph with the game's own noise and creature rules |
| Dev mode (no Steam) | ✅ works | `-- --dev`: the usual menu over ENet (Create hosts, Search + Connect joins); `-- --dev-host` / `-- --dev-join` press those buttons at start. Port busy, no host and a session in progress are reported on the menu |
| Gameplay loop (objectives, items, hazards, ends) | ⚪ not started | Phases C–G in `ROADMAP.md` |
| Tests | 🟡 rules + full path | 35 Rust unit tests (log levels, RNG, graph, state, noise, creature). Engine side: `tools/smoke_dev.sh` plays host and client from menu to exit through input events, no Steam; `tools/smoke_host.gd` (Steam host, calls functions directly) |
| CI | ⚪ none | |
| In-game verification of this snapshot | 🟡 played by script, not by a person | 2026-11-18: `tools/smoke_dev.sh` passes on a virtual display, two 940×1000 windows, everything done by injected clicks and keys: menu, busy port refused, Search + Connect, pods, chat, Wake the crew, walking through doors, console lock/unlock, locked door blocks, sneaking, noise → trace → creature → down, carry / drop / carry, revive in a pod, crew lost, Leave, late join refused, Exit; host Leave → Create again → Quit. Screenshots of each stage looked at. Not done: a person playing it, any Steam join |

Legend: ✅ done · 🟡 works but rough · ⚪ not started/stub · 🔴 problem · ❓ unverified

## Known issues

Found by code review on 2026-11-14 (read, not reproduced in-game unless stated). Remove an entry when fixed and
mention it in the log.

| # | Sev | Where | Issue |
|---|---|---|---|
| 6 | Low | `steam_network.gd` `_on_lobby_created`, `_on_lobby_joined` | Failure paths now call `SteamNetwork.fail` (menu + reason), but neither has ever run: Steam does not fail on demand |
| 7 | Med | `loading_scene.gd` | `connection_failed` now returns to the menu with a reason, but there is still no timeout or cancel if the awaited signal simply never fires (e.g. Steam never answers), and a dev join to an address with no host waits out ENet's 32 s before it fails |
| 9 | Low | `rust/src/player.rs` | Movement is client-authoritative and unvalidated. Accepted shortcut; it now also means a client decides its own position for noise, reach and the creature's attack, and reports its own sneaking. Revisit with phase C |
| 10 | Low | `rust/src/door.rs` | `#[init(val = 3.0)] speed` vs GDScript original `1` — confirm the intended value; exact float compares `progress != 1.0` rely on clamping |
| 12 | Low | `godot/Spacers.gdextension` | Linux/macOS use `target/<profile>/`, Windows uses `target/x86_64-pc-windows-msvc/<profile>/` — README tells Windows users to edit the file by hand |
| 13 | Low | repo | Dead code: `rust/src/cache.rs`, `rust/src/loading_scene.rs` (does not compile), `scripts/rustified/*`, `menu_menu.gd` (references the removed `lobby_members_max`), `map_control.tscn` + hex tile set (superseded by decision 2026-11-15), `simple_main.gd`, `simple_player_spawner.gd` (declares `class_name PlayerSpawner`), `lobby_control.gd` |
| 14 | Low | `lobby_control.tscn`, `main_menu.tscn` | 39 placeholder chat items and 7 placeholder lobby items are still saved in the scenes; both lists now remove them at start, so they are no longer shown |
| 15 | Low | `project.godot` | `steam_app_id` 480 is the public test app |
| 16 | Low | `godot/assets/` | Both Kenney packs are committed unpacked *and* as `.zip`; `doc/nemesis-rules.pdf` (untracked, 16 MB, third-party copyrighted) should stay out of git |
| 17 | Med | `godot/scripts/global/steam_network.gd` | Client side of the GodotSteam 4.24 lobby flow (`Steam.joinLobby` → `connect_to_lobby`) is untested: it needs a second Steam account. Everything after the transport is covered by `tools/smoke_dev.sh` over ENet |
| 18 | Med | `godot/scenes/main.tscn` (template #1) | The ship is a tree: every room has one route to every other, so one locked door or one creature cuts the ship in two, and `ROOM_TYPES.md`'s two-routes rule is not met. Needs corridors or a new map (owner: "either this or new map altogether") |
| 19 | Med | noise numbers | Calibrated once by simulator only (`NoiseParams::default`): first creature after ~2–4 min of walking. Constant walking is safe in the simulator and sneaking players get caught, because a creature is slower than a walker and faster than a sneaker. Needs play by people |
| 20 | Low | `rust/src/ship.rs` `spawn_creature` | A creature appears at the centre of the neighbouring room, in plain sight if someone is there. Ducts (phase E) are the intended entrance |
| 21 | Low | `character_body.tscn`, `creature.tscn` | Standing bodies block each other: a player in a doorway blocks it for other players, and a creature blocks players. (A downed body no longer blocks, and a creature now attacks a player it touches across a doorway.) No art: the creature is a red polygon, a downed player a grey rotated icon |
| 22 | Low | `godot/scripts/main/hud.gd`, `lobby_control.tscn` | HUD seen only in test screenshots (940×1000 and 1916×1029): readable, but the door console panel opens on top of the character, and the chat panel covers the lower left of the ship in a narrow window |
| 23 | Low | `rust/src/rules/fixtures.rs` | The simulator's courier graph is written by hand and must be kept in step with `main.tscn`; nothing checks it |
| 24 | Low | lobby data | Only the template id is published (`ship`); no content hash yet, so two builds with different versions of the same ship are not told apart |
| 25 | Low | tooling | A new `class_name` script is unknown to headless runs until the editor (or `godot --headless --path godot --import`) has rebuilt `.godot/global_script_class_cache.cfg` |
| 26 | Low | `tools/smoke_dev.sh` | Needs `Xvfb` (or `Xephyr` with `SMOKE_SHOW=1`) and `xdpyinfo`: on the real desktop a tiling window manager covers one window with the other, a covered window is not drawn, and Godot's `--headless` has no window to click in. Linux only |
| 27 | Low | `godot/scripts/main/main.gd` | A dev (ENet) host cannot be closed to new connections without leaving late joiners hanging, so a late joiner connects, is refused at the spawn request and dropped after 2 s. Until then it receives the ship state snapshot |
| 28 | Low | `player_spawner.gd`, `lobby_chat.gd`, `lobby_selection.gd` | Scenes are `load()`ed, not `preload()`ed: a preload inside a script that the loading screen loads on a thread makes Godot 4.7.2 report "2 ObjectDB instances were leaked at exit". Do not turn them back |
| 29 | Med | toolchain | Godot 4.8 (what Arch's `godot` package became on 2026-12-13) is not supported: gdext 0.5.5 built with `api-4-7` panics when the library loads (`Failed to load class method GDScriptTextDocument::foldingRange`, with `Parameter "mb" is null`). The game still plays, but `tools/smoke_dev.sh` fails on those two lines. Run the checks with a 4.7.2 `godot` first on `PATH`; moving to a 4.8 API level is its own change |

## Log

Newest first. One line per change: `YYYY-MM-DD — who — what (files) — verified how`.

- 2026-12-16 — Claude — Checked the prototype again before committing it. With Godot 4.7.2 (binary taken from
  the package cache, first on `PATH`): `cargo build`, `cargo test` (35), `cargo clippy --all-targets`, load
  check 39/39, `tools/smoke_dev.sh` once (93 expectations, `SMOKE ALL PASS`). With the system's Godot 4.8 the
  same smoke run meets all 93 expectations but fails on the gdext load panic (new issue 29). Not run:
  `tools/smoke_host.gd` (Steam was not running), any Steam join, a person playing it.
- 2026-11-18 — owner + Claude — **Full-path smoke test, and what it found.** The owner ran the prototype and
  it did not work for them; the old smoke test had passed because it called game functions and
  never clicked anything. `tools/smoke_dev.gd`/`.sh` rewritten: two windows on a virtual display, each played
  from the first menu to the exit button through injected mouse and keyboard events only, checked against
  state and on-screen text, screenshots per stage, and the run fails on any error or warning line in the logs.
  Dev mode now uses the real menu (`--dev`; Create hosts, Search + Connect joins; `--dev-host`/`--dev-join`
  press them). Found and fixed on the way: a click walked to wherever the pointer was a frame later, not to
  the click (`player.rs`); a carried body blocked its own carrier, who could not leave the room
  (`player.rs`: no collision while down); a creature in a doorway never attacked a player touching it from
  the next room (`CreatureBrain::engage`, `ship.rs`); a late joiner to a dev host hung in an empty ship
  (refused at the spawn request, with the reason on the menu); hosting on a busy port and a failed
  connection left a dead menu / an endless loading screen (`SteamNetwork.fail`, `notice_label.gd`); an
  abandoned loading screen left the half-entered ship in the tree; doors flapped every frame with a body at
  the edge of the sensor (0.4 s hold, `rules/state.rs`); sample rows shown in the chat and lobby lists;
  "ObjectDB instances leaked" at every exit (issue 28). New test hook `Ship.debug_set_noise`.
  Verified: `cargo test` (35), clippy, load check, `tools/smoke_dev.sh` six times in a row (93 expectations each, ~75 s; once
  in `SMOKE_SHOW=1` mode), `tools/smoke_host.gd` with Steam, a join to an address with no host (back on the
  menu with the reason after ENet's 32 s timeout). Not verified: a person
  playing it; any Steam join; the two Steam failure paths.
- 2026-11-18 — Shiro (review) + Claude — Review of the prototype found no authority hole and no broken scene
  contract; seven defects fixed: clients kept stale carry state when a downed peer left (`sync_actor_gone`);
  a refused spawn request got no answer (`_spawn_refused` sends the client back to the menu); a player
  standing still counted as loud (the host now tracks `moving`); creatures kept walking after the session was
  lost; the attack timer carried over to a new target; a creature always chose the lowest peer id (now the
  nearest, random without distances); the console could be used through a wall (same place required).
  Verified: `cargo test` (33), clippy, load check, `tools/smoke_dev.sh` twice. Not verified in-engine: the
  disconnect and refusal paths themselves (read only).
- 2026-11-18 — owner + Claude — **Prototype: phases A and B, dev mode, simulator.** Rules in plain Rust
  (`rust/src/rules/`: `rng`, `graph`, `state`, `noise`, `creature`, `fixtures`) with 30 new unit tests; Godot
  classes `Room`, `Ship`, `Creature`, `Door` rewritten as host-owned, `Player` gains asleep/down/carried/sneak.
  Scene: rooms are `Room` nodes, doors name the two places they join, `ShipModel`, `Creatures`,
  `CreatureSpawner`, `UI/Hud`; new `creature.tscn`; inputs `interact` (E) and `sneak` (Shift). Spawning
  secured and queued (`main.gd`), player limit from `ShipTemplates`, lobby data `ship`, session closed to
  joiners at start. Dev mode over ENet (`global.gd`, `steam_network.gd`). Fixed: log filtering and the
  `static mut` (issues 1, 2), spawn trust and pod wait (3, 4), command-line bounds (5), unreplicated doors
  (8); also a crash when a client lost its host (peer dropped inside the multiplayer poll) and a gdext panic
  on a zero-length movement step. `cargo run --bin sim` added; noise defaults calibrated once with it.
  Verified: `cargo test` (32), `cargo clippy --all-targets`, headless load check (38 files),
  `tools/smoke_dev.sh` twice, `tools/smoke_host.gd` with Steam. Not verified: anything on a screen, a
  two-account Steam join.
- 2026-11-15 — owner + Claude — Card proposal reworked after owner's objections: cards by the pods, some moved
  by creatures, ownerless command card; new "Replay and tension" rules in `ADAPTATION_PLAN.md` §9.4 (with a
  short web check of comparable games). Still a proposal. Docs only.
- 2026-11-15 — owner + Claude — Access scheme decided (face scan / card / superior card) and recorded;
  `ADAPTATION_PLAN.md` §9.2 gains a proposed completion (cards owned by roles and kept at posts, revocation,
  role-restricted doors) and an opening-moves table as the balance tool. Docs only.
- 2026-11-15 — owner + Claude — First card proposal rejected (too much power to holders). `ADAPTATION_PLAN.md`
  §9.2 now compares four card variants and proposes access levels where a card is never the only way. Docs only.
- 2026-11-15 — owner + Claude — Decision recorded: sending needs an access card and the record names the card.
  Proposed card rules added to `ADAPTATION_PLAN.md` §9.2. Docs only.
- 2026-11-15 — owner + Claude — Comms decisions recorded (outbox, course-dependent late range, several
  starts/ends/relay hubs, unreliable buoys); `ADAPTATION_PLAN.md` §9.2 rewritten with a proposed rule set from
  an anti-camping / anti-exposure review. Docs only.
- 2026-11-15 — owner + Claude — Build order approved (thin slice first): `ROADMAP.md` M1–M3 replaced by phases
  A–G plus a balance simulator. Decisions recorded: two-step return from death, parasite rule left open between
  two variants, last-stand details, message rules, completed win rules. `ADAPTATION_PLAN.md` §6 and §9
  rewritten. Docs only.
- 2026-11-15 — owner + Claude — Corrected and recorded: return from death is always available, the parasite
  (not the player) dies when its timer ends; surviving to landing with the danger reported is a win for
  everyone who wants to return, and the message can be sent during the last stand. Docs only.
- 2026-11-15 — owner + Claude — Owner decisions recorded in `GAME_DESIGN.md`: last stand hours before landing
  and its conditions, the warning message, random course on waking, knowledge = map memory, parasite timer on
  return from death. `ADAPTATION_PLAN.md` §9 rewritten (end sequence, adjusted hostile-goal proposal, open
  points); comms is now a required room type in `ROOM_TYPES.md`. Docs only.
- 2026-11-15 — owner + Claude — More owner decisions recorded in `GAME_DESIGN.md`: several decks; simple ship
  automation (doors open for creatures); players' misses damage the ship by weapon type; sleepers safe unless
  infected, live creatures arrive with the ship; pods save knowledge/skills only, free return from death with a
  whole body; win rule per mode; no external conflict. `ADAPTATION_PLAN.md` §9 now holds a proposal for hostile
  goals (judge the ship's state at arrival) and an aftermath analysis; `ROOM_TYPES.md` updated. Docs only.
- 2026-11-15 — owner + Claude — Owner decisions on the threat, ship hazards, layout (free space, rooms and
  corridors; hex map superseded), known-ship/unknown-status, session length and end, both exits, pod
  checkpoints and resurrection, no mid-session join — recorded in `GAME_DESIGN.md`. New
  `doc/design/ROOM_TYPES.md` (room-type catalogue with placement/connection constraints). Plan, roadmap and the
  listen-server table (host also runs the threat AI) updated. Docs only.
- 2026-11-15 — owner + Claude — Two clarifications recorded in `GAME_DESIGN.md`: reference quantities may serve
  as starting values; ship templates are authored and should read as believable ships. `ADAPTATION_PLAN.md` §5
  now has a starting-value table (with a turn-to-seconds conversion constant), §9 details each open question.
  Docs only.
- 2026-11-15 — owner + Claude — Owner decisions recorded in `GAME_DESIGN.md`: real time with noise from actions;
  both co-op and semi-co-op; player limit from the ship, pods are reusable spawn points; ships are templates and
  moddable; inspiration = processes, parameters are the game's own. `doc/design/ADAPTATION_PLAN.md` rewritten to
  match (pulse/stamina model and all reference-derived numbers removed); roadmap wording adjusted. Build order
  still unapproved. Docs only.
- 2026-11-15 — Claude — Read the reference rulebook in full and wrote `doc/design/ADAPTATION_PLAN.md`: system
  mapping (keep / adapt / later / drop), recommended answers to design questions 1–7, build phases A–F.
  **Proposal only** — no decision recorded, roadmap milestones unchanged. Pointers added in `GAME_DESIGN.md` and
  `ROADMAP.md`. Docs only — no code changed, nothing run.
- 2026-11-15 — Claude — First run against live Steam. Added `tools/smoke_host.gd` (headless host smoke test) —
  passes: the rewritten host lobby flow works on GodotSteam 4.24. Found on the way: game logging is completely
  silent (issue 1 confirmed); a lambda left connected to a `Steam` signal aborts the process at exit (test-only,
  the game connects methods). Client join still untested (issue 17).
- 2026-11-15 — Claude — Owner decision: the GodotSteam plugin stays out of git. `godot/addons/godotsteam/` added
  to `.gitignore`; install steps written in `README.md`. Closes issue 18. Docs only.
- 2026-11-15 — owner + Claude — Moved to stock Godot 4.7.2 + GodotSteam 4.24 GDExtension (owner installed;
  project files converted by the editor). Ported scripts to the new GodotSteam API: `steamInitEx(app_id, false)`
  and stop after failed init, Steam Deck check via `OS.has_feature` (`steam_state.gd`); lobby via
  `Steam.createLobby`/`joinLobby`, peer bound in `Steam.lobby_joined` with `host_with_lobby`/`connect_to_lobby`,
  peer attached to the tree only when both it and the ship scene exist (`steam_network.gd`); role-dependent
  signal hookups moved to `_on_scene_ready` (`main.gd`). Added `tools/check_godot.gd`. Verified: Rust library
  loads in 4.7.2; headless load check 35/35 ok. **Not played** — Steam was not running. See issue 17.
- 2026-11-15 — Claude — Recorded owner decisions: stay on the Steam listen server, dedicated server deferred with
  revisit triggers and pivot-safety rules (`doc/ARCHITECTURE.md`, `doc/GAME_DESIGN.md`, `doc/CONVENTIONS.md`,
  netcode skill, agents); rulebook is inspiration only. Noted GodotSteam 4.24 as the target and that the
  MultiplayerPeer module is merged into main GodotSteam since 4.17 (from the Codeberg release pages; not yet
  tried). Docs only — no code changed.
- 2026-11-14 — Claude — Dependency update: gdext git `master` pin (0.1.3, Nov 2024) → crates.io `godot` 0.5.5 with
  `api-4-7`; `chrono` 0.4.38 → 0.4.45; `rust-version = 1.94`; `compatibility_minimum` 4.1 → 4.7
  (`rust/Cargo.toml`, `Cargo.lock`, `rust/src/player.rs` imports + `AsArg` call, `godot/Spacers.gdextension`).
  Targets the Godot 4.7 API at the owner's request (engine moved to 4.7; the old 4.3 editor can no longer load
  the library). Fixes issue 11. Verified `cargo check --tests`, `cargo test`, `cargo clippy`, `cargo build`; **not loaded in
  the editor** — two gdext major steps were crossed, so the in-game smoke test is still owed.
- 2026-11-14 — Claude — Repository review; added `CLAUDE.md`, `doc/` (architecture, conventions, design, roadmap,
  progress, team), agent team in `.claude/agents/`, skills in `.claude/skills/`. No game code changed —
  verified `cargo check --tests` + `cargo test` pass; game not launched.
- 2024-11-24 — owner — README with build steps; new hex tiles, file reorganisation, Rust work (`e440c89`, `8309b55`).
- 2024-11-03 — owner — Multiplayer bug fixes (`16df021`, `d76282b`).
- 2024-10-31 — owner — MVP: Steam lobby, spawn, movement, doors (`3f41a31`).
