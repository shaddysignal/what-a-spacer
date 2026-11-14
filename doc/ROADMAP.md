# Roadmap

Proposed order of work, written during the 2026-11-14 review. M0–M1 follow directly from the code; M2 onward
depends on answers in `doc/GAME_DESIGN.md` and is a sketch for the owner to reshape.

Tick items as they land (`- [x]`) and link the commit. Issue numbers refer to `doc/PROGRESS.md`.

## M0 — Solid ground (no new features)

- [ ] Fix log level filtering and the `static mut` (issues 1, 2); add unit tests for `Level` ordering/filter
- [ ] Secure and bound spawning (issues 3, 4): sender-id check, one player per peer, no infinite pod wait,
      reconcile lobby size with pod count
- [ ] Error paths back to the menu with a message: lobby create/join failure, connection failure, loading
      timeout (issues 5, 6, 7) — `popup.tscn` is the natural place for the message
- [ ] Delete or finish dead code (issue 13); remove scene placeholders (issue 14)
- [x] Update dependencies: gdext `master` git pin → crates.io `godot` 0.5.5 with `api-4-7`; `chrono` 0.4.45
      (issue 11) — not yet loaded in the editor
- [x] Godot 4.7.2 + GodotSteam 4.24 GDExtension set up (owner); project converted; scripts ported to the new
      GodotSteam API; headless load check added (`tools/check_godot.gd`)
- [x] Host smoke test on the new stack — automated in `tools/smoke_host.gd`, passes with Steam running
- [ ] Two-peer test with a second Steam account (`run-game` skill): the client join path is still unplayed
- [ ] CI: `cargo check --tests`, `cargo test`, `cargo clippy` on push (the headless load check could join once
      CI has Godot and the addon)
- [ ] Verify the whole current flow in-game with host + one client and record it in the log

## M1 — Ship as a system

- [ ] Decide ship layout approach: polygons vs hex `TileMapLayer` (design Q5)
- [ ] Room as a first-class Rust type (id, name, function, state), with nodes knowing which room they are in
- [ ] Door state owned by the server (open/closed/locked), replicated; door control console can lock/unlock
- [ ] Interaction primitive: walk to a thing, use it (server-validated request)
- [ ] HUD basics: who is aboard, where am I, simple notifications via `SignalBus.game_message`

## M2 — Core loop (needs design Q1–Q3, Q6)

- [ ] Session state machine on the server: lobby → briefing → play → end, replicated to clients
- [ ] Player state: health/condition, inventory
- [ ] Items and room actions (repair, search, …)
- [ ] The threat: spawn rules, movement, encounters — host-simulated
- [ ] Win/lose conditions and end screen

## M3 — Semi-co-op layer (needs design Q2)

- [ ] Objectives (shared and/or private), dealt by the server, hidden from other clients
- [ ] Ship-wide events and escalating failures
- [ ] Late join / reconnect policy

## M4 — Presentation and release prep

- [ ] Original art and audio replacing placeholders; font/license audit
- [ ] Own Steam app id; lobby naming, privacy/password
- [ ] Export presets and release build of the Rust library per platform
- [ ] Settings, key rebinding, Steam Deck check

## Parking lot

Ideas not yet placed in a milestone. Add freely; move up when they become real.

- Rust port of the loading scene (abandoned attempt in `rust/src/loading_scene.rs`)
- Engine-level tests (gdext `itest`-style or a headless Godot scene runner) once a plain Godot build can load
  the project without Steam
- A no-Steam dev mode (ENet peer) so the game can be launched and played without a Steam client, e.g. by agents
- Dedicated / central server (GodotSteam Server) — deferred by decision 2026-11-15; revisit triggers are in
  `doc/ARCHITECTURE.md` → "Decision: listen server". Cheaper steps first: host migration, invite-only lobbies,
  vote-kick
