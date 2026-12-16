---
name: run-game
description: How to check, launch and manually test the Spacers game (Godot 4.7.2 + GodotSteam GDExtension + Steam + built Rust library) — headless load check, GodotSteam API lookup, smoke test and two-peer multiplayer checks. Use when asked to run, start or verify the game in-engine, after editing scripts or scenes, or when writing a manual test plan.
---

# Run the game

## What it needs

1. **Godot 4.7.2** (stock; `godot` on PATH). The Rust library targets the 4.7 API and will not load in older editors.
2. **GodotSteam 4.24 GDExtension** in `godot/addons/godotsteam/`. It is git-ignored: on a fresh clone it must be
   installed first (steps in `README.md`). If the folder is missing, every script using `Steam` fails to load. It provides the `Steam` singleton and
   `SteamMultiplayerPeer`.
3. **The Rust library built**: `cargo build` in `rust/` (see the `rust-build` skill).
4. **To actually play: a running, logged-in Steam client.** `SteamState` calls `Steam.steamInitEx(480, false)`
   at startup and quits the game if it fails. Multiplayer needs a second Steam account.

Agent sessions have 1–3; 4 only when the owner has started Steam on this machine (`pgrep -x steam`). Without
Steam, run the load check and the dev-mode two-peer test; with it, also the host smoke test. Two-peer play over
Steam, and anything visual, always goes to humans as a test plan.

## Headless load check (no Steam needed)

From the repo root, after `cargo build`:

```sh
godot --headless --path godot -s "$PWD/tools/check_godot.gd" 2>&1 | grep -E 'CHECK|SCRIPT ERROR|Parse Error|ERROR: .*(res://|class)'
```

It loads every `.gd` and `.tscn` under `godot/scripts` and `godot/scenes` with autoloads and both extensions
active, instantiates each scene, and prints `CHECK ok` / `CHECK FAIL` per file. It catches GDScript parse and
compile errors, calls to engine/GodotSteam methods that do not exist, missing Rust classes, and broken scene
references. It does not run `_ready` logic, signals, networking or anything Steam does.

Without Steam running the output also contains `[S_API]` lines and "Steam may not be initialized" errors from
the autoloads — expected, ignore them. The first line should read
`Initialize godot-rust (API v4.7…, runtime v4.7.2…)`; if it is missing the Rust library did not load.

Never run `--doctool` with `--path godot` from inside the repo without moving its output: it writes a
`doc_classes/` folder into the project.

## Host smoke test (needs Steam running, no window)

```sh
godot --headless --path godot -s "$PWD/tools/smoke_host.gd" 2>&1 | grep SMOKE
```

Drives the real scenes as the host: main menu → Create → loading screen → ship → spawn in a pod → camera →
click-to-move → lobby appears in the public search → Leave → main menu. Ends with `SMOKE PASS` (exit 0) or
`SMOKE FAIL: …` (exit 1); takes 15–30 s. It creates a real public lobby on Steam under the logged-in account
for those seconds, so only run it when the owner has said Steam is up for testing. If Steam is not running it
fails at once with a clear message.

Run it after any change to `steam_network.gd`, `steam_state.gd`, `main.gd`, the spawner, the loading scene,
`Player`, or scene flow. Extend it when you add host-side behaviour. It cannot cover a joining client, and it
does not look at doors, chat or rendering.

When writing such scripts: never leave a lambda connected to a `Steam` signal — GodotSteam aborts the process
at exit. Connect a method and disconnect it.

## Look up the GodotSteam API

Method, signal and constant names differ between GodotSteam versions. Dump what is installed and grep it:

```sh
D="$CLAUDE_JOB_DIR/tmp/gddocs"; mkdir -p "$D"
godot --headless --path godot --doctool . --gdextension-docs >/dev/null 2>&1
mv godot/doc_classes/* "$D"/ && rmdir godot/doc_classes      # keep the project clean
grep -n -A6 'method name="joinLobby"' "$D/Steam.xml"
grep -n -E '<method name|<signal name|<member name' "$D/SteamMultiplayerPeer.xml"
```

`Steam.xml`, `SteamMultiplayerPeer.xml`, `SteamPacketPeer.xml` (and `Player.xml`, `Door.xml`, `Log.xml` for the
Rust classes) list the exact signatures.

## Launch

```sh
(cd rust && cargo build)
godot --path godot --editor        # open the project in the editor, then press F5
godot --path godot                 # or run the main scene directly
godot --path godot +connect_lobby <lobby_id>   # join a lobby straight from the command line
```

Main scene is `res://scenes/main_menu.tscn`. Logs go to the Godot output and, since file logging is enabled, to
`user://logs/` (on Linux: `~/.local/share/godot/app_userdata/Spacers/logs/`). Lines look like
`2026-11-14 12:00:00,000 TRACE [/root/SteamNetwork] message`.

## Smoke test (one machine)

1. Main menu shows; log has `Did Steam initialize?` with status 0.
2. **Create** → loading screen "Waiting for steam..." → ship appears, chat overlay visible, one player in a
   life pod with the camera on it.
3. Left-click on the floor → the player walks there; walking up to a door opens it, walking away closes it.
4. Type in chat → the line appears with your Steam name.
5. **Leave** → back to main menu. **Create** again works (lobby id was reset).
6. Close the window → the game leaves the lobby and exits.

## Two peers without Steam (dev mode)

Dev mode replaces the Steam transport with ENet, so host and client run on one machine with no Steam client:

```sh
tools/smoke_dev.sh                                  # two windows played start to exit; ends with "SMOKE ALL PASS"
SMOKE_SHOW=1 tools/smoke_dev.sh                     # the same inside one visible window (Xephyr), to watch it
godot --path godot -- --dev                         # a window with the usual menu: Create hosts, Search + Connect joins
godot --path godot -- --dev-host                    # the same, pressing Create for you (optional =PORT, default 24565)
godot --path godot -- --dev-join                    # the same, pressing Search + Connect (optional =ADDRESS[:PORT])
```

`tools/smoke_dev.sh` is the full-path test. It takes about two minutes and runs two game windows on a virtual
display (Xvfb), so nothing appears on the desktop and both windows are always drawn. Each window is played
from the first menu to the exit button **through mouse and keyboard events only**: Create / Search + Connect,
chat, Wake the crew, walking through doors by clicking, the door console (E, lock, unlock), sneaking (Shift),
noise leaving a trace and bringing a creature, going down, carrying (E) and reviving in a pod, the whole crew
down, Leave, a refused late join, Exit / Quit. It fails on any failed expectation, on a window that did not
leave through the game's own exit button, and on **any** error or warning line in either log other than the
two it provokes on purpose. Logs and a screenshot of every stage are in `$TMPDIR/spacers-smoke/` — look at
the pictures before saying something works on screen.

The few things it does not do through input are marked `(hook)` or `(hostile)` in `tools/smoke_dev.gd`: the
host forces or silences the noise rules and adds or clears a creature with `Ship.debug_*` so that chance
cannot reorder the script, and one cheating request is sent directly.

Rules for changing the game:
- A feature is not done until `tools/smoke_dev.gd` plays it through input. Do not call game functions from the
  test to make something happen; if the test cannot do it with a click or a key, neither can a player.
- Run it for any change to scripts, scenes, netcode or rules. It does not cover the Steam lobby and join.

## Two-peer test over Steam (needed when the Steam lobby or join flow changes)

Plan for two Steam accounts — usually two machines, each with Godot 4.7.2 and the same build of the
Rust library. Steam identifies peers by account, so two instances under one account are not a valid test.

0. This path has **not** been played since the move to GodotSteam 4.24 (`doc/PROGRESS.md` issue 17) — watch B's
   loading screen in particular.
1. A creates a lobby. B presses Search, sees "Testing Lobby (<id>)", presses Connect.
2. B gets "Waiting for connection...", then the ship. Each side sees two players, each camera follows its own.
3. Each moves; the other sees the movement. Each walks through a door; it opens on both screens.
4. Chat both ways.
5. B leaves → B's player disappears for A. B rejoins → spawns again.
6. A (host) leaves or quits → B returns to the main menu.

Known rough edges to expect are listed under "Known issues" in `doc/PROGRESS.md` (stuck loading screen on
failures, spawn waiting forever when all six pods are occupied, …). Do not report those as new.

## Reporting

Say who ran what: "headless load check: 35/35 ok", "owner ran smoke test steps 1–6, all passed", or "play test
not run — no Steam client in this session; test plan above". Record it in the `doc/PROGRESS.md` log line for the change.
