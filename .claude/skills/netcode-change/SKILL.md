---
name: netcode-change
description: Checklist for any change that touches multiplayer in Spacers — new networked entity or state, `@rpc` functions, MultiplayerSpawner/Synchronizer config, authority, Steam lobby flow, spawn/disconnect handling. Use before designing and before finishing such a change, and when reviewing one.
---

# Changing anything networked

Read the "Multiplayer model" section of `doc/ARCHITECTURE.md` first. The model in one line: lobby host is the
server (peer 1); the server spawns; each client owns its `Player`; everything else should be server-owned.

The game is a player-hosted listen server by owner decision (2026-11-15); a dedicated server is deferred, not
ruled out. Every change must respect the five "keep a later move cheap" rules in `doc/ARCHITECTURE.md` →
"Decision: listen server". Remember the host can read all state: do not promise secrecy from the host.

## 1. Answer these before writing code

Put the answers in the task/PR description — they are the review checklist later.

| Question | Guidance |
|---|---|
| Who has authority over the new state? | Server, unless it is the local player's own input/movement |
| How does it reach other peers? | State → `MultiplayerSynchronizer` property or spawner; event → RPC |
| Who is allowed to see it? | Hidden information must not be put in a synchronizer visible to all; send it with `rpc_id` to the one peer, or use synchronizer visibility filters |
| What does a late joiner get? | Spawner + synchronizer `spawn = true` properties arrive automatically; RPC-only state does not — add an explicit sync-on-join |
| What happens when a client leaves? When the host leaves? | Server cleans up the peer's nodes (`main.gd` `_on_peer_disconnect`); clients return to the menu on server loss |
| What can a hostile or buggy client do with it? | Every client→server call is a request to validate |

## 2. Patterns to use

**Client request, server decides**

```gdscript
# client
request_use.rpc_id(1, target_path)

@rpc("any_peer", "call_remote", "reliable")
func request_use(target_path: NodePath) -> void:
	if not multiplayer.is_server():
		return
	var sender := multiplayer.get_remote_sender_id()   # never take the id as an argument
	# validate: sender owns a player, player is in range, target exists, state allows it
	...
```

If the host must be able to call it for itself too, use `"call_local"` and treat
`get_remote_sender_id() == 0` as the local peer (id 1).

**Server → everyone event**: `@rpc("authority", "call_local", "reliable")`, called with `.rpc()` on the server.

**Spawned entities**: add the scene to a `MultiplayerSpawner` (`_spawnable_scenes` or a `spawn_function` like
`player_spawner.gd`), spawn only on the server, set authority inside the spawn function so it is identical on
every peer.

**Continuous state**: a `MultiplayerSynchronizer` on the entity; list properties in its
`SceneReplicationConfig` (see `character_body.tscn`). Its authority must be the peer that simulates the node.

**Reliability**: `reliable` for anything that changes game state; `unreliable_ordered` only for high-rate
values where the next update supersedes the last.

## 3. Traps already in this codebase

- `main.gd::_init_player` trusts its `id` argument and can be called by anyone, repeatedly
  (`doc/PROGRESS.md` issue 3). Do not copy it; fix it when you are nearby.
- `_find_pod` awaits and retries forever when no pod is free (issue 4). Any wait on world state needs a bound.
- The loading screen waits on a signal with no timeout (issue 7). New flows that gate on a network signal must
  also handle `connection_failed` / lobby failure and return to the menu.
- Doors run per peer from replicated positions (issue 8): fine for cosmetic motion, not for anything a rule
  depends on. Server-owned door state is on the roadmap (M1).
- Per the owner's code comments, `multiplayer.server_disconnected` may never fire with the Steam peer;
  `main.gd` also watches `peer_disconnected` with id 1. Keep both.
- `SteamNetwork.peer` is created asynchronously in `Steam.lobby_joined` (`host_with_lobby` /
  `connect_to_lobby`) and attached to the tree only once `main.tscn` has also asked for it. Before
  `main.gd::_on_scene_ready` there may be no peer: `multiplayer.is_server()` then answers `true` on a client
  (offline peer). Do role checks from `_on_scene_ready` onward.
- In GodotSteam 4.17+ `SteamMultiplayerPeer` has no lobby functions or signals of its own (`create_lobby`,
  `connect_lobby`, `lobby_created`… are gone). Look up the real API with the class-doc dump described in the
  `run-game` skill instead of guessing.
- RPC on Rust classes is untested here (commented-out attempt in `player.rs`). Keep the RPC surface in GDScript
  unless you have confirmed how gdext 0.5 supports it.
- GodotSteam call names vary by version. Prefer calls already used in `steam_network.gd`; mark new ones as
  unverified.

## 4. Before calling it done

- [ ] The six questions in step 1 are answered in writing.
- [ ] No `any_peer` handler trusts an id or path without checking the sender.
- [ ] Nothing awaits a network event without a failure/timeout path.
- [ ] Late join and both disconnect directions are handled or explicitly declared out of scope.
- [ ] A host + client manual test plan is written (`run-game` skill, "Two-peer test") — and it is stated
      whether anyone actually ran it.
- [ ] `doc/ARCHITECTURE.md` "Multiplayer model" updated if the model changed; `track-progress` done.
