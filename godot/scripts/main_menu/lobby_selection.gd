extends VBoxContainer

@onready var search_button = $LobbyFilterSearch/Search
@onready var lobby_name_input = $LobbyFilterSearch/LobbyFilter
@onready var lobby_container = $ScrollContainer/LobbiesContainer
@onready var waiting_node = $ScrollContainer/WaitingNode

@onready var log_ref = Log.create("Trace", get_path())

# load(), not preload(): a preload in a script that the loading screen loads on a thread leaves
# two engine objects behind at exit ("ObjectDB instances were leaked")
var lobby_item_scene: PackedScene = load("res://scenes/lobby_item.tscn")

func _ready() -> void:
    # the scene keeps sample rows for the editor; they are not lobbies
    Global.queue_free_children(lobby_container)
    Steam.lobby_match_list.connect(_on_lobby_match_find)
    # Started with --dev-join: search and connect once (see global.gd)
    if Global.dev_role == "join" and not SteamNetwork.dev_auto_done:
        SteamNetwork.dev_auto_done = true
        _on_dev_connect.call_deferred()

func _on_lobby_list_request() -> void:
    log_ref.debug("Requesting lobby list")
    if Global.is_dev():
        _list_dev_address()
        return
    waiting_node.visible = true

    Steam.addRequestLobbyListDistanceFilter(Steam.LOBBY_DISTANCE_FILTER_WORLDWIDE)
    Steam.addRequestLobbyListStringFilter("mode", "GodotStream Spacers Game Test", Steam.LOBBY_COMPARISON_EQUAL)
    # TODO: password protected?

    Steam.requestLobbyList()

func _on_lobby_match_find(these_lobbies: Array) -> void:
    Global.queue_free_children(lobby_container)

    var lobby_name_partial = lobby_name_input.text
    waiting_node.visible = false

    # TODO: There will be all the lobbies, all possible billion of them. What should be there?
    for this_lobby in these_lobbies:
        var lobby_name = Steam.getLobbyData(this_lobby, "name")

        log_ref.trace("Found lobby info (%s, %s, %s)" % [this_lobby, lobby_name, Steam.getLobbyData(this_lobby, "mode")])

        var lobby_num_members = Steam.getNumLobbyMembers(this_lobby)
        var lobby_max_num_members = Steam.getLobbyMemberLimit(this_lobby)

        var lobby_item = lobby_item_scene.instantiate()
        var lobby_item_name: Label = lobby_item.get_node("Name")
        var lobby_item_availability: Label = lobby_item.get_node("Availability")
        var lobby_item_connect: Button = lobby_item.get_node("Connect")
        
        lobby_item_name.text = "%s (%s)" % [lobby_name, this_lobby]
        lobby_item_availability.text = "%s/%s" % [lobby_num_members, lobby_max_num_members]
        lobby_item_connect.connect("pressed", _on_connect.bind(this_lobby))

        # Add the new lobby to the list
        lobby_container.add_child(lobby_item)

    filter_lobby_list(lobby_name_partial)

# Dev mode has no lobby list: the one entry is the address given on the command line.
func _list_dev_address() -> void:
    Global.queue_free_children(lobby_container)
    var lobby_item = lobby_item_scene.instantiate()
    lobby_item.get_node("Name").text = "Direct connection %s:%s" % [Global.dev_address, Global.dev_port]
    lobby_item.get_node("Availability").text = ""
    lobby_item.get_node("Connect").pressed.connect(_on_dev_connect)
    lobby_container.add_child(lobby_item)
    filter_lobby_list(lobby_name_input.text)

func _on_dev_connect() -> void:
    if SteamNetwork.in_session() or not SteamNetwork.dev_join():
        return
    SceneAuthority.with_path(ShipTemplates.scene_of(SteamNetwork.ship_id), {
        "signal_handle": multiplayer.connected_to_server,
        "message": "Connecting to %s:%s..." % [Global.dev_address, Global.dev_port]
    })

func _on_connect(this_lobby: int):
    # Every peer must load the ship the host chose; lobbies without the key predate templates
    var ship: String = Steam.getLobbyData(this_lobby, "ship")
    if ship == "":
        ship = ShipTemplates.DEFAULT
    if not ShipTemplates.has(ship):
        log_ref.error("Lobby %s uses ship '%s', which this build does not have" % [this_lobby, ship])
        return
    SteamNetwork.ship_id = ship
    SteamNetwork.join_lobby_request(this_lobby)
    
    SceneAuthority.with_path(
        ShipTemplates.scene_of(ship),
        {
            "signal_handle": multiplayer.connected_to_server,
            "message": "Waiting for connection..."
        }
    )

func _on_lobby_filter_submitted(_lobby_name: String) -> void:
    _on_lobby_list_request()

func _on_lobby_filter_changed(lobby_filter: String) -> void:
    filter_lobby_list(lobby_filter)

func filter_lobby_list(lobby_name: String):
    for lobby_item in lobby_container.get_children():
        lobby_item.visible = true

        var text: String = lobby_item.get_node("Name").text
        if !text.to_upper().begins_with(lobby_name.to_upper()):
            lobby_item.visible = false
