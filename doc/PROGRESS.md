# Progress

Single place to see where the project stands. Keeper: Kuro (`.claude/agents/kuro.md`); everyone updates it with
their change (use the `track-progress` skill).

Last updated: 2026-11-15

## Status at a glance

| Area | State | Notes |
|---|---|---|
| Build (Rust) | ✅ works | `cargo check --tests`, `cargo test`, `cargo clippy` (no warnings) and `cargo build` pass on rustc 1.96 with `godot` 0.5.5 (2026-11-14) |
| Dependencies | 🟡 updated, loads in engine, not played | `godot` 0.5.5 (`api-4-7`), `chrono` 0.4.45. GodotSteam 4.24 GDExtension on stock Godot 4.7.2. Rust library loads; all 23 scripts and 12 scenes load headless (2026-11-15) |
| Steam init / lobby create, list, join, leave | 🟡 prototype | Uses test app id 480; fixed lobby name; no error UI |
| Loading screen | ✅ works | GDScript; Rust port abandoned |
| Lobby chat | ✅ works | Steam lobby chat |
| Player spawn in life pods | 🟡 prototype | Server-side via `MultiplayerSpawner`; see known issues 3, 4 |
| Click-to-move + position sync | 🟡 prototype | Client-authoritative |
| Automatic doors | 🟡 prototype | Simulated per peer, not replicated |
| Door control console, hex map, popup | ⚪ stub | Scenes exist, no logic, not all instanced |
| Gameplay loop (objectives, threat, items, rooms) | ⚪ not started | Blocked on design questions in `GAME_DESIGN.md` |
| Tests | 🔴 minimal | One macro test. No engine/integration tests |
| CI | ⚪ none | |
| In-game verification of this snapshot | 🟡 host only | `tools/smoke_host.gd` passes with Steam (2026-11-15): create lobby, loading screen, ship, spawn in pod, camera, click-to-move, lobby visible in search, leave to menu. Not covered: a joining client, doors opening, chat, anything visual |

Legend: ✅ done · 🟡 works but rough · ⚪ not started/stub · 🔴 problem · ❓ unverified

## Known issues

Found by code review on 2026-11-14 (read, not reproduced in-game unless stated). Remove an entry when fixed and
mention it in the log.

| # | Sev | Where | Issue |
|---|---|---|---|
| 1 | High | `rust/src/logging.rs` `Log::write` | **Confirmed in a real run (2026-11-15): the game prints no log lines at all**, at any level. Level filter compares **pointer addresses**, not levels: `max_level: *const Level` is compared with `level: &Level` (coerced to a pointer). Filtering is effectively arbitrary. Take `&Level` / `Level` by value instead; this also removes the need for `addr_of!` on the `static mut` |
| 2 | Med | `rust/src/logging.rs` | `static mut GLOBAL_LEVEL` written from GDScript with `experimental-threads` enabled — data race in principle. Use an atomic or `RwLock` |
| 3 | High | `godot/scripts/main/main.gd` `_init_player` | `@rpc("any_peer")` trusts the `id` argument: any client can spawn a player for any peer id, any number of times. Use `multiplayer.get_remote_sender_id()`, reject if not server, and refuse a second spawn per peer |
| 4 | High | `main.gd` `_find_pod` | Retries forever when all pods are occupied. Lobby max is 10 (`steam_network.gd`) but the ship has 6 pods, and a player standing in a pod blocks it. Decided fix (2026-11-15): queue joiners for a pod, pods free up when left, lobby limit comes from the ship template |
| 5 | Med | `steam_network.gd` `check_command_line` | Reads `these_arguments[1]` after checking only `size() > 0`; `+connect_lobby` with no id is an out-of-bounds error |
| 6 | Med | `steam_network.gd` `_on_lobby_created`, `_on_lobby_joined` | Failure paths only log (TODOs): the player stays on the loading screen forever |
| 7 | Med | `loading_scene.gd` | If the awaited signal never fires (Steam down, connection failed) there is no timeout or cancel; `connection_failed` is logged only |
| 8 | Med | `rust/src/door.rs` | Doors are not replicated and move a `StaticBody2D` locally; peers can briefly disagree about whether a door is passable. Acceptable for now; revisit when doors can be locked from the console |
| 9 | Low | `rust/src/player.rs` | Movement is client-authoritative and unvalidated (the RPC variant is commented out). Accepted shortcut; revisit if cheating/desync matters |
| 10 | Low | `rust/src/door.rs` | `#[init(val = 3.0)] speed` vs GDScript original `1` — confirm the intended value; exact float compares `progress != 1.0` rely on clamping |
| 12 | Low | `godot/Spacers.gdextension` | Linux/macOS use `target/<profile>/`, Windows uses `target/x86_64-pc-windows-msvc/<profile>/` — README tells Windows users to edit the file by hand |
| 13 | Low | repo | Dead code: `rust/src/cache.rs`, `rust/src/loading_scene.rs` (does not compile), `scripts/rustified/*`, `menu_menu.gd`, `map_control.tscn` + hex tile set (superseded by decision 2026-11-15), `simple_main.gd`, `simple_player_spawner.gd` (declares `class_name PlayerSpawner`), `lobby_control.gd` |
| 14 | Low | `lobby_control.tscn`, `main_menu.tscn` | 39 placeholder chat items and 7 placeholder lobby items are saved in the scenes; the chat ones are shown at runtime |
| 15 | Low | `project.godot` | Group `life_support` is used but not declared under `[global_group]`; `steam_app_id` 480 is the public test app |
| 16 | Low | `godot/assets/` | Both Kenney packs are committed unpacked *and* as `.zip`; `doc/nemesis-rules.pdf` (untracked, 16 MB, third-party copyrighted) should stay out of git |
| 17 | Med | `godot/scripts/global/steam_network.gd` | Client side of the GodotSteam 4.24 lobby flow (`Steam.joinLobby` → `connect_to_lobby`, peer attached after the ship scene loads) is untested: it needs a second Steam account. Host side passes `tools/smoke_host.gd` |

## Log

Newest first. One line per change: `YYYY-MM-DD — who — what (files) — verified how`.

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
