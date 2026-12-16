extends Node

# Steam variables
var is_on_steam_deck: bool = false
var is_online: bool = false
var is_owned: bool = false
var steam_app_id: int = 480
var steam_id: int = 0
var steam_username: String = ""

@onready var log_ref = Log.create("Trace", get_path())

func _init() -> void:
    pass
    
func _ready() -> void:
    if Global.is_dev():
        # Dev mode: no Steam at all (see global.gd). The transport is ENet, set up by SteamNetwork.
        steam_username = "dev-%s" % OS.get_process_id()
        log_ref.info("Dev mode (%s): Steam is not initialised" % (Global.dev_role if Global.dev_role != "" else "menu"))
        set_process(false)
        return
    initialize_steam()


func _process(_delta: float) -> void:
    Steam.run_callbacks()


func initialize_steam() -> void:
    var initialize_response: Dictionary = Steam.steamInitEx(steam_app_id, false) # callbacks are run manually in _process
    log_ref.info("Did Steam initialize?: %s" % initialize_response)

    if initialize_response['status'] > 0:
        log_ref.error("Failed to initialize Steam. Shutting down. %s" % initialize_response)
        get_tree().quit()
        return

    # Gather additional data
    is_on_steam_deck = OS.has_feature("steamdeck") # Steam.isSteamRunningOnSteamDeck() is gone in GodotSteam 4.24
    is_online = Steam.loggedOn()
    is_owned = Steam.isSubscribed()
    steam_id = Steam.getSteamID()
    steam_username = Steam.getPersonaName()

    # Check if account owns the game
    if is_owned == false:
        log_ref.warn("User does not own this game")
