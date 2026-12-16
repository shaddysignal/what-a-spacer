# Roadmap

Order of work. M0 was written during the 2026-11-14 review and follows directly from the code.

Tick items as they land (`- [x]`) and link the commit. Issue numbers refer to `doc/PROGRESS.md`.

M1–M3 below are the phases A–G of `doc/design/ADAPTATION_PLAN.md` §6, approved by the owner on 2026-11-15
(thin slice first). Design decisions behind them: `doc/GAME_DESIGN.md` → Decisions.

## M0 — Solid ground (no new features)

- [x] Fix log level filtering and the `static mut` (issues 1, 2); add unit tests for `Level` ordering/filter
- [x] Secure and bound spawning (issues 3, 4): sender-id check, one player per peer, no infinite pod wait
      (queue for a pod; pods free up when the occupant leaves), lobby limit taken from the ship, not the pod count
- [ ] Error paths back to the menu with a message. Done 2026-11-18: port busy, connection failed, refused by
      the host, Steam lobby create/join failure (`SteamNetwork.fail`, shown under the menu buttons; the two
      Steam ones are unplayed). Left: a timeout or cancel on the loading screen (issue 7)
- [ ] Delete or finish dead code (issue 13); remove scene placeholders (issue 14)
- [x] Update dependencies: gdext `master` git pin → crates.io `godot` 0.5.5 with `api-4-7`; `chrono` 0.4.45
      (issue 11) — not yet loaded in the editor
- [x] Godot 4.7.2 + GodotSteam 4.24 GDExtension set up (owner); project converted; scripts ported to the new
      GodotSteam API; headless load check added (`tools/check_godot.gd`)
- [x] Host smoke test on the new stack — automated in `tools/smoke_host.gd`, passes with Steam running
- [ ] Two-peer test with a second Steam account (`run-game` skill): the Steam join itself is still unplayed
      (everything after the transport runs in `tools/smoke_dev.sh`)
- [ ] CI: `cargo check --tests`, `cargo test`, `cargo clippy` on push (the headless load check could join once
      CI has Godot and the addon)
- [x] Verify the whole current flow in-game with host + one client and record it in the log — automated:
      `tools/smoke_dev.sh` plays both windows from menu to exit through input events (dev mode; the Steam
      join is the item above)

## M1 — Ship and first scare (phases A–B)

- [x] Decide ship layout approach — decided 2026-11-15: authored templates, free space with rooms and
      corridors, several decks possible, mod-friendly
- [x] **A — Ship template and model.** `ShipTemplate`, `ShipGraph` (rooms, corridors, decks, links), `RoomState`,
  `LinkState` (door, trace), RNG wrappers; area nodes reporting occupancy to a server-side `Ship` node;
  server-owned doors and the door console; one `request_interact` RPC as the interaction entry point; template
  id in lobby data; player cap from the template; lobby closes when the session starts. *Done when* host and
  client agree on doors and occupancy. *Built 2026-11-18;* occupancy is by outline test in Rust, not area
  nodes; no content hash in the lobby data yet.
- [x] **B — Thin slice: noise and one creature.** Noise emission from walking/sneaking, decay, traces, arrival near
  the player, one creature tier with host AI that hunts and persists, the simplest possible harm (hit → down)
  and return through a pod. No items, no hazards. **Purpose: find out early whether real-time noise feels
  right; calibrate §5 here.** Includes the first version of the balance simulator (below). *Built
  2026-11-18, calibrated once by simulator;* **play it with people before going on** (issues 18–22).
- [x] Balance simulator: headless runner over the Rust rules with scripted/random policies and seeds —
      first version, `cargo run --bin sim`
- [ ] Template #1 needs a second route between rooms: corridors, or a new map (issue 18)
- [ ] Remove the superseded hex map scene and tile set

## M2 — Core loop (phases C–E)

- [ ] **C — Time and hazards.** Session state machine (lobby → briefing → play → last stand → resolution), session
  clock, timed interruptible actions, fire and faults caused by misses, ship loss, known-type / unknown-status
  map with per-player memory, HUD.
- [ ] **D — Crew and items.** Wounds, pack and hands, item data, search, use, drop, give, craft, weapons with
  miss effects by type; room functions that need no threat.
- [ ] **E — The full threat.** Threat pool and its timer, tiers per template and level, ducts, lair (clutch and
  apex), strain, infection and scans; revisit phase B's numbers now that wounds and items exist.

## M3 — Ends, goals, depth (phases F–G)

- [ ] **F — Ends and goals.** Pods (save, place body, activate), lifeboats, course, comms and the message, scuttle,
  the last stand, landing states and staged resolution; goals dealt per peer for both modes.
- [ ] **G — Depth.** Roles and abilities, lab and weaknesses, remaining room functions, a second ship template
  (multi-deck), then mod loading.
- [ ] Reconnect policy (joining a session in progress is prohibited)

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
- Dedicated / central server (GodotSteam Server) — deferred by decision 2026-11-15; revisit triggers are in
  `doc/ARCHITECTURE.md` → "Decision: listen server". Cheaper steps first: host migration, invite-only lobbies,
  vote-kick
