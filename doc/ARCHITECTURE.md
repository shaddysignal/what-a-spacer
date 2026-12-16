# Architecture

Snapshot of how the project is put together. Keep it true: when structure changes, change this file in the same commit.

## Stack

| Piece | Version / source | Notes |
|---|---|---|
| Godot | 4.7.2 stock editor, `gl_compatibility` renderer | No custom build needed |
| GodotSteam | 4.24 GDExtension plugin in `godot/addons/godotsteam/` (Steamworks SDK 1.65). Not in git — installed per `README.md` | Provides the `Steam` singleton and `SteamMultiplayerPeer`. Scripts were ported to its API on 2026-11-15 |
| Steam | app id `480` (Valve's public test app) | Set in `steam_state.gd`; lobbies are filtered by the `mode` lobby-data string |
| Rust crate `spacers` | edition 2021, `cdylib`, rustc ≥ 1.94 | `godot` 0.5.5 from crates.io (gdext), built with `api-4-7` so it needs Godot 4.7 or newer |
| gdext features | `api-4-7`, `experimental-godot-api`, `register-docs`, `experimental-threads` | |
| Other deps | `chrono` | log timestamps |
| Crate types | `cdylib` + `rlib` | `cdylib` is what Godot loads; `rlib` lets `src/bin/sim.rs` use the rules |

`godot/Spacers.gdextension` loads the library straight out of `rust/target/` (`res://../rust/target/...`), so a
`cargo build` is all that is needed for the editor to pick up changes. `compatibility_minimum` is 4.7, matching
the `api-4-7` feature. The Windows entries expect the
`x86_64-pc-windows-msvc` target directory.

## Rust side (`rust/src/`)

| File | Godot class | Base | Role |
|---|---|---|---|
| `lib.rs` | — | — | `#[gdextension]` entry point; module list |
| `player.rs` | `Player` | `CharacterBody2D` | Click-to-move via `NavigationAgent2D`, slower while `sneak` is held; `camera_setup()` enables the local camera. Asleep until the session starts, cannot act when down, follows its carrier when carried (`set_awake`, `set_status`, `place_at` are called by `Ship`). Expects children `NavigationAgent`, `Camera2D`, `Sprite2D` |
| `door.rs` | `Door` | `Node2D` | Joins the places named by `place_a` / `place_b`. Decides nothing: `Ship` asks `something_near()` on the host and gives every peer the result through `apply_state(open, locked, trace)`; the node slides `DoorPath/DoorPosition` and shows lock and trace by colour |
| `room.rs` | `Room` | `Polygon2D` | A place of the ship template: the node name is the place key, the polygon its outline, plus `function`, `corridor`, `deck` |
| `ship.rs` | `Ship` | `Node` | The rules bound to the scene (group `ship`). Builds the graph from `Room` and `Door` nodes; on the host tracks places, runs doors, noise and creatures and validates requests; on every peer holds what the host sent. See "Multiplayer model" |
| `creature.rs` | `Creature` | `CharacterBody2D` | Body of a creature: walks where the host's `Ship` sends it |
| `rules/` | — | — | Game rules without `Gd<>`, unit-tested and shared with the simulator: `rng` (seeded `Rng`, `Deck`, `Pool`), `graph` (`ShipGraph`: places, links, paths, point-in-outline), `state` (`ShipState`: doors, traces, actors, session), `noise`, `creature` (`CreatureBrain`, `AttackTimer`), `fixtures` (courier graph without a scene) |
| `bin/sim.rs` | — | — | Balance simulator: `cargo run --bin sim` |
| `logging.rs` | `Log` | `RefCounted` | Leveled logger used from both Rust and GDScript: `Log.create(level, path)`, `.info/.warn/.error/.debug/.trace`, static `global_info`, `global_level_update` |
| `util.rs` | — | — | `ordered_string_enum!` macro (enum ⇄ `GString`, ordered by declaration) + its test |
| `cache.rs` | — | — | **Not compiled** (not in `lib.rs`). Unfinished lazy-value helper |
| `loading_scene.rs` | — | — | **Not compiled** (commented out in `lib.rs`). Abandoned port of `loading_scene.gd`; does not build |

Scenes reference Rust classes by node type: `character_body.tscn` root is `type="Player"`, `door.tscn` root is
`type="Door"`, `creature.tscn` root is `type="Creature"`, and in `main.tscn` the rooms are `type="Room"` and
`ShipModel` is `type="Ship"`. GDScript refers to `Player` and `Log` by class name and calls `Ship`'s `#[func]`s
(`begin`, `start_session`, the getters used by `hud.gd`) and its RPC `request_interact` by name.

## Godot side (`godot/`)

### Autoloads (`project.godot`, in load order)

| Name | Script | Role |
|---|---|---|
| `Global` | `scripts/global/global.gd` | Sets global log level; reads the dev-mode arguments (`dev_role`, `dev_address`, `dev_port`); `queue_free_children`, `await_sec` helpers |
| `GameState` | `scripts/global/game_state.gd` | Handles window close: leaves lobby, quits (`auto_accept_quit=false`) |
| `SignalBus` | `scripts/global/signal_bus.gd` | `game_message(tag, message)`, `game_quit` |
| `SteamState` | `scripts/global/steam_state.gd` | `Steam.steamInitEx`, runs Steam callbacks each frame, holds `steam_id` / `steam_username`. Does nothing in dev mode |
| `SteamNetwork` | `scripts/global/steam_network.gd` | Lobby create/join/leave, member list, owns the multiplayer peer (`SteamMultiplayerPeer`, or `ENetMultiplayerPeer` in dev mode), `ship_id`, `set_joinable`, `in_session`, `fail(reason)` and `notice` (why hosting or joining did not work; shown by the menu); signals `lobby_ready`, `lobby_leave`, `notice_changed` |
| `SceneAuthority` | `scripts/global/scene_authority.gd` | Scene switching; `with_path()` routes through the loading scene |

### Scene flow

```
main_menu.tscn ──Create──▶ SteamNetwork.create_lobby ─┐
      │                                              ├─▶ SceneAuthority.with_path("main.tscn", {signal_handle, message})
      └──Connect (lobby list)──▶ join_lobby_request ──┘                      │
                                                                             ▼
                                                        loading_scene.tscn  (LOAD → WAIT → DONE)
                                                        LOAD: threaded-load target, add it under root (index 0)
                                                        WAIT: until `signal_handle` fires
                                                              (host: SteamNetwork.lobby_ready,
                                                               client: multiplayer.connected_to_server)
                                                        DONE: emit loading_done, free itself, target becomes current scene
                                                                             │
                                                                             ▼
                                                        main.tscn (ShipRoot) — main.gd
```

`main.gd` relies on the loading scene still being `current_scene` during its own `_ready` (it connects to
`get_tree().current_scene.loading_done`). Loading `main.tscn` any other way breaks that.

### Scenes

| Scene | Root | Notes |
|---|---|---|
| `main_menu.tscn` | `CenterContainer` | Create / Exit buttons, lobby search + list (`lobby_selection.gd`), spinner |
| `loading_scene.tscn` | `Control` + `loading_scene.gd` (`class_name LoadingScene`) | Described above |
| `main.tscn` | `ShipRoot` (`Node2D`) + `main.gd` | Ship template #1 ("courier"): 8 `Room` nodes under `Ship` (Cabin, Control, Storage, Armory, Weaponsary, Life Support, Computer Warfare, Engine), `WallBody`, 7 `Door`s, `NavigationMap`, `Characters` + `PlayerSpawner`, `Creatures` + `CreatureSpawner`, `ShipModel` (`Ship`), `UI/LobbyControl`, `UI/Hud` (`hud.gd`, built in code) |
| `creature.tscn` | `Creature` (Rust), group `creatures` | Placeholder polygon, `NavigationAgent`, `MultiplayerSynchronizer` replicating `position` |
| `character_body.tscn` | `Player` (Rust), group `players` | Sprite, `Camera2D` (disabled by default), `NavigationAgent`, `MultiplayerSynchronizer` replicating `position` |
| `door.tscn` | `Door` (Rust) | `DetectionArea` (group `door_detectors`, physics layer 2) |
| `life_capsule.tscn` | `StaticBody2D` | Spawn pod: `Marker` (spawn point) + `PodArea` (occupancy check). Six instances in `main.tscn`, group `life_support` |
| `lobby_control.tscn` | `Control` | In-game overlay: lobby chat (`lobby_chat.gd`), Leave, Quit |
| `door_control.tscn` | `StaticBody2D` | The door console, placed in Control in group `door_consoles`. Standing next to it and pressing `interact` opens the HUD's door panel |
| `map_control.tscn`, `popup.tscn` | — | Not instanced anywhere. `map_control` (hex `TileMapLayer`s using `assets/tres/tile_set.tres`) is superseded |

### Physics layers and groups

- Layers: 2 = `Player`, 3 = `LifePods`. Player body is on layers/mask 1–3 (`7`); a creature is on layer 2
  with mask 1, so doors open for it and walls stop it; door detection is layer/mask 2; pod occupancy area is
  layers/mask 2–3 (`6`).
- Groups: `players`, `creatures`, `life_support`, `door_detectors`, `door_consoles`, `ship`, `roots`.
- Input actions: `ui_mouse` (left click: move), `interact` (E), `sneak` (Shift, held).

### Ship templates

`scripts/ship_templates.gd` (`ShipTemplates`) lists the ships: id, scene, player range. A template is that entry
plus its scene; `Ship` reads rooms and doors from the scene, so the rules know nothing about a particular ship.
The host publishes the id in the lobby data (`ship`) and joiners load that scene. Today there is one, `courier`
(`main.tscn`).

### Dev mode (no Steam)

`godot --path godot -- --dev[=ADDRESS[:PORT]]` skips Steam: `SteamState` does not initialise it and
`SteamNetwork` makes an ENet peer. The menu is the same one: **Create** hosts on the port, **Search** lists the
one address, **Connect** joins it. `--dev-host[=PORT]` and `--dev-join[=ADDRESS[:PORT]]` do the same and press
those buttons once at start. Gameplay code is unchanged — it only talks to Godot's `multiplayer` API. Lobby
chat is local only in this mode. A dev host stays reachable after the session starts (Steam closes the lobby
instead); a late joiner is refused when it asks for a character (`main.gd`, `_request_spawn`).

### When hosting or joining fails

`SteamNetwork.fail(reason)` leaves the session, stores the reason in `SteamNetwork.notice` and returns to the
main menu, where `notice_label.gd` shows it. Used for: port busy (dev), connection failed, lobby create or
join refused by Steam, and a spawn request refused by the host. A loading screen that is abandoned frees the
scene it had half entered.

### Unused / legacy scripts

Not attached to any scene; do not extend them, and prefer deleting over fixing:

- `scripts/rustified/{character,door,logging}.gd` — GDScript originals of what is now Rust.
- `scripts/main_menu/menu_menu.gd` — older monolithic menu script (superseded by `lobby_selection.gd` + button scripts).
- `scripts/main/simple_main.gd`, `scripts/main/simple_player_spawner.gd` — manual RPC-based spawner experiment
  (note: it claims `class_name PlayerSpawner`).
- `scripts/lobby_control.gd` — empty.

## Multiplayer model

- Lobby and transport (`steam_network.gd`): the lobby is created/joined with `Steam.createLobby` /
  `Steam.joinLobby`. On `Steam.lobby_joined` (fires for the creator too) `_init_peer(lobby_id)` makes a
  `SteamMultiplayerPeer` and binds it with `host_with_lobby` (lobby owner) or `connect_to_lobby` (everyone else).
  Lobby metadata is set in `Steam.lobby_created`. The lobby owner is the server (peer id 1).
- The peer is attached to the scene tree only after `main.tscn` has asked for it
  (`SteamNetwork.tree_multiplayer_peer_setup()` in `main.gd::_ready`) *and* the peer exists — whichever comes
  last — so nothing replicates before the ship scene is in the tree. Because the join is asynchronous,
  `multiplayer.is_server()` is only meaningful from `main.gd::_on_scene_ready` onward.
- Spawning: server-only. Each peer asks with `_request_spawn` (the host calls it locally). The host identifies
  the caller by sender id and refuses a second character, a request after the session started, and anything
  over the template's player limit; then the peer waits in a queue until a pod is free and the host calls
  `player_spawner.spawn([owner_id, position])`. `MultiplayerSpawner` replicates `character_body.tscn` under
  `Characters`; `_spawn_player` sets multiplayer authority to the owning peer.
- Session: `Lobby` (players join and sleep in their pods) → `Play` (the host presses "Wake the crew") →
  `Lost` (every player is down). When it starts the host closes the lobby: no joining a session in progress.
- Ship state (`Ship`, authority: host). The host holds `rules::ShipState` and sends, by reliable RPC: door
  states to everyone (`sync_links`), the session state (`sync_session`), who is down and who carries whom
  (`sync_actor`), and — to its owner only — each player's own place (`sync_place`), HUD notices
  (`sync_notice`) and a forced position (`sync_position`, on revival). A peer that connects gets a snapshot.
  Players ask through one RPC, `request_interact(target, action, arg)` (`lock`, `carry`, `drop`, `revive`);
  the host checks the sender, that they stand, and that they are within reach. `report_sneak` tells the host
  a player sneaks.
- Creatures: bodies are added by the host under `Creatures` and replicated by `CreatureSpawner` and their
  synchronizer; decisions (`rules::creature`) run on the host only. On disconnect the host drops the peer
  from the state and releases anyone they carried.
- Movement: each client has authority over its own `Player`, computes navigation locally, and the
  `MultiplayerSynchronizer` replicates `position` to everyone. Nothing is validated by the server.
- Doors: host-owned, see "Ship state" above. Each peer moves its local door leaf from the state it was sent.
- Disconnects: server frees the leaving peer's players; a client that loses the server leaves the lobby and
  returns to the main menu (deferred — dropping the peer inside the multiplayer poll crashes the engine).
- Chat: Steam lobby chat (`Steam.sendLobbyChatMsg` / `lobby_message`), not Godot RPC.

### Decision: listen server (2026-11-15)

**Decided by the owner:** keep the current model — a player-hosted listen server over Steam's relay — and do not
build a dedicated/central server now.

| | Listen server (chosen) | Dedicated server (deferred) |
|---|---|---|
| Cost and operations | None; Steam relay is free | Servers to pay for and run, or player-run servers |
| Cheating by clients | Preventable when the host validates every request | Same |
| Cheating by the host | Not preventable — the host holds all state, including other players' hidden information, and runs the threat's AI (it could steer or spare creatures) | Prevented; no player holds the truth |
| Host leaves | Session ends (no host migration) | Unaffected |
| IP exposure / DoS | Hidden behind Steam relay | The server is the target |
| Effort | Already working | Headless build of game + Rust library, deployment, Steam game-server auth, matchmaking (GodotSteam Server) |

**Revisit when** any of these becomes true:

- Public matchmaking with strangers is a real goal *and* the design relies on hidden information (private
  objectives, traitor roles) that a cheating host would ruin.
- Sessions need to survive the host leaving, or need persistence between sessions.
- Ranked/competitive play or anything with real stakes.

Cheaper intermediate steps to consider first: host migration, friends-only/invite-only lobbies by default,
vote-kick, and letting players run their own dedicated server.

**Rules that keep a later move cheap** (cost little now; breaking them is what makes a pivot painful):

1. The server decides everything; clients send requests that the server validates. Known exception to remove:
   client-authoritative movement, which also covers a player's own position and sneaking as the rules see
   them (`doc/PROGRESS.md` issue 9).
2. Game rules live in Rust types that do not depend on UI or rendering, so a headless process can run them.
3. Do not assume the host is a player. Today `main.gd` always spawns a player for peer 1; keep "host also
   plays" in one isolated branch, never spread through gameplay code.
4. Steam stays behind `SteamNetwork` / `SteamState`. Gameplay code talks only to Godot's `multiplayer` API, so
   the transport can be swapped (ENet, WebSocket, GodotSteam Server).
5. Hidden information is sent only to its owner (`rpc_id` / synchronizer visibility), never replicated to all
   peers — even though the host can still see it today.

## Assets

`godot/assets/` holds two Kenney hexagon packs (CC0, license files included, also the original zips), the
Ethnocentric font (Typodermic desktop EULA in the folder), `tres/main_theme.tres` and `tres/tile_set.tres`.
The hex tiles are only used by the unfinished `map_control.tscn`.
