Building
---------------

Requirements: [Godot](https://godotengine.org/download) 4.7.2 or newer (stock editor), Rust 1.94 or newer, a Steam client.

1. **Install the GodotSteam plugin.** It is not kept in this repository.
   - Download the GDExtension plugin, version 4.24 or newer, from the
     [GodotSteam releases](https://codeberg.org/godotsteam/godotsteam/releases)
     (the release tagged `v4.24-gde`, file `godotsteam-4.24-gdextension-plugin-4.4.zip`).
     It is also available in the editor's Asset Library as "GodotSteam GDExtension 4.4+".
   - Unpack it into `./godot`, so that `./godot/addons/godotsteam/godotsteam.gdextension` exists.
   - Nothing needs to be enabled in Project Settings; the extension is picked up on its own.
     The "GodotSteam GDExtension Updater" editor plugin that comes with it is optional.
2. **Build the Rust library:** `cd rust && cargo build`.
   (On Windows, either build with `--target x86_64-pc-windows-msvc` or change the `windows.*.x86_64` lines in
   `./godot/Spacers.gdextension` to point at your `spacers.dll`.)
3. **Open the project:** run the Godot editor and import `./godot`. If the editor was already open while
   installing the plugin or building, reload the project.
4. **Start Steam** and log in before running the game; it quits at startup if Steam is not available.

To check the setup without Steam, run from the repository root:

```sh
godot --headless --path godot -s "$PWD/tools/check_godot.gd"
```

Every line should read `CHECK ok`. Messages about Steam not being initialized are expected here.

Playing
---------------

Create a lobby from the main menu (or join one from the list). Everyone sleeps in a pod until the host presses
**Wake the crew**; after that nobody else can join.

- Left click: walk there. Hold **Shift** to sneak: slower and much quieter.
- **E**: use what is next to you — the door console in Control, a downed crew member (carry), a pod (put the
  body in to bring them back).
- Walking into an empty room can leave an orange mark on one of its doors. A second mark on the same door
  brings something aboard. Locked doors (blue) stop it, and you.

To try it without Steam, on one machine or a LAN, start two instances in dev mode:

```sh
godot --path godot -- --dev          # the menu as usual: Create hosts on port 24565, Search lists 127.0.0.1
godot --path godot -- --dev-host     # the same, and presses Create for you (--dev-host=PORT)
godot --path godot -- --dev-join     # the same, and presses Search + Connect (--dev-join=ADDRESS[:PORT])
```

If hosting or joining does not work, the menu says why under its buttons. `tools/smoke_dev.sh` plays the whole
game through in two windows by itself (`SMOKE_SHOW=1 tools/smoke_dev.sh` to watch it).
