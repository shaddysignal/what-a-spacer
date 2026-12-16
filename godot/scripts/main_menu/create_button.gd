extends Button

@onready var log_ref = Log.create("Trace", get_path())

func _ready() -> void:
    # Started with --dev-host: press this button once (see global.gd)
    if Global.dev_role == "host" and not SteamNetwork.dev_auto_done:
        SteamNetwork.dev_auto_done = true
        _on_pressed.call_deferred()

func _on_pressed() -> void:
    if Global.is_dev():
        # no Steam in dev mode: host directly; a failure is shown by the menu notice
        if not SteamNetwork.in_session() and SteamNetwork.dev_host():
            SceneAuthority.with_path(ShipTemplates.scene_of(SteamNetwork.ship_id))
    elif not SteamNetwork.in_session():
        SteamNetwork.create_lobby(Steam.LOBBY_TYPE_PUBLIC, ShipTemplates.DEFAULT)

        # TODO: Is it ugly? Move params into another special method?
        SceneAuthority.with_path(
            ShipTemplates.scene_of(SteamNetwork.ship_id),
            {
                "signal_handle": SteamNetwork.lobby_ready,
                "message": "Waiting for steam..."
            }
        )
    else:
        log_ref.error("Lobby already exist")
