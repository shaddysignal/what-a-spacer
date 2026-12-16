extends Node

const PACKET_READ_LIMIT: int = 32

signal lobby_ready
signal lobby_leave
signal notice_changed

@onready var log_ref = Log.create("Trace", get_path())

# SteamMultiplayerPeer normally; an ENetMultiplayerPeer in dev mode (see global.gd)
var peer: MultiplayerPeer
# true while a dev-mode (ENet) session is up; lobby_id stays 0 then
var dev_session: bool = false
# --dev-host / --dev-join press the menu button once; after that the menu is used by hand
var dev_auto_done: bool = false
# Why the last attempt to host or join ended; shown by the main menu. "" when there is nothing to say.
var notice: String = ""
# ship template of the current session; published in the lobby data as "ship"
var ship_id: String = ShipTemplates.DEFAULT
# main scene asked for the peer to be attached to the tree; it may not exist yet (lobby join is async)
var _tree_wants_peer: bool = false

var lobby_data
var lobby_id: int = 0
var lobby_members: Array = []
var lobby_vote_kick: bool = false

# GodotSteam 4.17+: the peer no longer creates/joins lobbies itself. The lobby is made with
# Steam.createLobby / Steam.joinLobby, and once we are in it the peer is bound to it here.
func _init_peer(this_lobby_id: int) -> void:
    var steam_peer := SteamMultiplayerPeer.new()
    peer = steam_peer

    var is_host: bool = Steam.getLobbyOwner(this_lobby_id) == SteamState.steam_id
    var result: Error
    if is_host:
        result = steam_peer.host_with_lobby(this_lobby_id)
    else:
        result = steam_peer.connect_to_lobby(this_lobby_id)

    if result != OK:
        # TODO: show error, return to menu
        log_ref.error("Could not %s lobby %s with multiplayer peer: %s" % ["host" if is_host else "connect to", this_lobby_id, error_string(result)])
        return

    log_ref.trace("Multiplayer peer ready for lobby %s as %s" % [this_lobby_id, "host" if is_host else "client"])
    _attach_peer()

# TODO: sometimes network init seems to slow, so fast connect may brake stuff
func _ready() -> void:
    multiplayer.peer_connected.connect(func(id: int): log_ref.trace("PEER_CONNECTED: peer connected %s" % [id]))
    multiplayer.peer_disconnected.connect(func(id: int): log_ref.trace("PEER_DISCONNECTED: peer disconnected %s" % [id]))
    multiplayer.connected_to_server.connect(func(): log_ref.trace("CONNECTED_TO_SERVER: peer connected to server"))
    multiplayer.connection_failed.connect(_on_connection_failed)
    multiplayer.server_disconnected.connect(func(): log_ref.trace("SERVER_DISCONNECTED: peer disconnected from server"))

    Steam.lobby_invite.connect(_on_lobby_invite) # event when in game
    Steam.persona_state_change.connect(_on_persona_change) # some changes to a player
    Steam.join_requested.connect(_on_lobby_join_requested) # request to join from outside

    Steam.lobby_created.connect(_on_lobby_created) # after create request
    Steam.lobby_data_update.connect(_on_lobby_data_update) # presumably metadata update
    Steam.lobby_chat_update.connect(_on_lobby_chat_update)
    Steam.lobby_joined.connect(_on_lobby_joined)

    lobby_leave.connect(_on_lobby_leave)

    # Check for command line arguments
    check_command_line()

func _on_lobby_created(connect_success: int, this_lobby_id: int) -> void:
    if connect_success == 1:
        lobby_id = this_lobby_id
        log_ref.info("Created a lobby: %s" % lobby_id)
        
        Steam.setLobbyJoinable(lobby_id, true)

        var name_set = Steam.setLobbyData(lobby_id, "name", "Testing Lobby") # TODO: name?
        var mode_set = Steam.setLobbyData(lobby_id, "mode", "GodotStream Spacers Game Test")
        Steam.setLobbyData(lobby_id, "ship", ship_id)
        # Steam.setLobbyData(lobby_id, "pswd", "whatever") # TODO: check pass on join?

        if !name_set || !mode_set:
            log_ref.warn("Name or mode set failed (%s, %s)" % [name_set, mode_set])

        var set_relay: bool = Steam.allowP2PPacketRelay(true)
        log_ref.trace("Allowing Steam to be relay backup: %s" % set_relay)
    else:
        fail("Steam could not create the lobby (result %s)." % connect_success)

func _on_lobby_data_update(success: int, this_lobby_id: int, who_changed_id: int):
    if success == 1:
        log_ref.debug("Lobby data updated (%s)" % who_changed_id)
    else:
        log_ref.debug("Lobby data change unsuccessful")
    
    log_ref.trace("Lobby state:")
    log_ref.trace("Name: %s" % Steam.getLobbyData(this_lobby_id, "name"))
    log_ref.trace("Mode: %s" % Steam.getLobbyData(this_lobby_id, "mode"))


func _on_persona_change(this_steam_id: int, _flag: int) -> void:
    if lobby_id > 0:
        log_ref.trace("A user (%s) had information change, updating the lobby list" % this_steam_id)

        populate_lobby_members()

func _on_lobby_chat_update(_this_lobby_id: int, change_id: int, _making_change_id: int, chat_state: int) -> void:
    var changer_name: String = Steam.getFriendPersonaName(change_id)

    if chat_state == Steam.CHAT_MEMBER_STATE_CHANGE_ENTERED:
        log_ref.info("LOBBY_CHAT_UPDATE: %s has joined the lobby." % changer_name)
    elif chat_state == Steam.CHAT_MEMBER_STATE_CHANGE_LEFT:
        log_ref.info("LOBBY_CHAT_UPDATE: %s has left the lobby." % changer_name)
    elif chat_state == Steam.CHAT_MEMBER_STATE_CHANGE_KICKED:
        log_ref.info("LOBBY_CHAT_UPDATE: %s has been kicked from the lobby." % changer_name)
    elif chat_state == Steam.CHAT_MEMBER_STATE_CHANGE_BANNED:
        log_ref.info("LOBBY_CHAT_UPDATE: %s has been banned from the lobby." % changer_name)

    # Else there was some unknown change
    else:
        log_ref.info("LOBBY_CHAT_UPDATE: %s did... something." % changer_name)

    populate_lobby_members()

func _on_lobby_joined(this_lobby_id: int, _permissions: int, _locked: bool, response: int) -> void:
    if response == Steam.CHAT_ROOM_ENTER_RESPONSE_SUCCESS:
        lobby_id = this_lobby_id
        populate_lobby_members()
        _init_peer(this_lobby_id)

        lobby_ready.emit() # signal when to move from waiting to main ???
    else:
        var fail_reason: String

        match response:
            Steam.CHAT_ROOM_ENTER_RESPONSE_DOESNT_EXIST: fail_reason = "This lobby no longer exists."
            Steam.CHAT_ROOM_ENTER_RESPONSE_NOT_ALLOWED: fail_reason = "You don't have permission to join this lobby."
            Steam.CHAT_ROOM_ENTER_RESPONSE_FULL: fail_reason = "The lobby is now full."
            Steam.CHAT_ROOM_ENTER_RESPONSE_ERROR: fail_reason = "Uh... something unexpected happened!"
            Steam.CHAT_ROOM_ENTER_RESPONSE_BANNED: fail_reason = "You are banned from this lobby."
            Steam.CHAT_ROOM_ENTER_RESPONSE_LIMITED: fail_reason = "You cannot join due to having a limited account."
            Steam.CHAT_ROOM_ENTER_RESPONSE_CLAN_DISABLED: fail_reason = "This lobby is locked or disabled."
            Steam.CHAT_ROOM_ENTER_RESPONSE_COMMUNITY_BAN: fail_reason = "This lobby is community locked."
            Steam.CHAT_ROOM_ENTER_RESPONSE_MEMBER_BLOCKED_YOU: fail_reason = "A user in the lobby has blocked you from joining."
            Steam.CHAT_ROOM_ENTER_RESPONSE_YOU_BLOCKED_MEMBER: fail_reason = "A user you have blocked is in the lobby."

        fail("Could not join the lobby: %s" % fail_reason)

func _on_lobby_invite(_inviter_id: int, _that_lobby_id: int, _game_id: int) -> void:
    # popup about joining? then to waiting scene?
    pass

func _on_lobby_leave():
    leave_lobby()

func _on_lobby_join_requested(this_lobby_id: int, friend_id: int) -> void:
    var owner_name: String = Steam.getFriendPersonaName(friend_id)

    log_ref.info("Joining %s's lobby..." % owner_name)

    join_lobby_request(this_lobby_id)

### UTILS
func populate_lobby_members() -> void:
    log_ref.trace("repopulating lobby members for lobby %s" % lobby_id)
    lobby_members.clear()
    var num_of_members: int = Steam.getNumLobbyMembers(lobby_id)

    for this_member in range(0, num_of_members):
        var member_steam_id: int = Steam.getLobbyMemberByIndex(lobby_id, this_member)
        var member_steam_name: String = Steam.getFriendPersonaName(member_steam_id)

        lobby_members.append({"steam_id": member_steam_id, "steam_name": member_steam_name})

# The player limit comes from the ship template.
func create_lobby(type: Steam.LobbyType, this_ship_id: String = ShipTemplates.DEFAULT):
    ship_id = this_ship_id
    var max_members: int = ShipTemplates.max_players(ship_id)
    log_ref.trace("Attempting to create lobby (%s, %s, %s)" % [type, ship_id, max_members])

    Steam.createLobby(type, max_members)

func in_session() -> bool:
    return lobby_id != 0 or dev_session

# Open or close the session to new players. Closed when the host starts the session:
# joining a session in progress is not allowed.
# Steam keeps closed lobbies from being joined. A dev (ENet) host stays reachable: a late joiner
# connects, asks for a character and is told why it gets none (main.gd, _request_spawn).
func set_joinable(joinable: bool) -> void:
    if lobby_id != 0:
        Steam.setLobbyJoinable(lobby_id, joinable)

func set_notice(text: String) -> void:
    notice = text
    notice_changed.emit()

# A failed attempt to host or join: say why and go back to the menu (wherever we are now).
func fail(reason: String) -> void:
    log_ref.error(reason)
    leave_lobby()
    set_notice(reason)
    var current = get_tree().current_scene
    if current == null or current.scene_file_path != "res://scenes/main_menu.tscn":
        SceneAuthority.with_path("res://scenes/main_menu.tscn")

func _on_connection_failed() -> void:
    log_ref.trace("CONNECTION_FAILED: peer not able connected to server")
    if dev_session:
        fail.call_deferred("Could not connect to %s:%s. Nobody is hosting there, or the session has already started." % [Global.dev_address, Global.dev_port])
    else:
        fail.call_deferred("Could not connect to the host.")

### DEV MODE (no Steam): direct ENet connection, see global.gd
# Host a session. False (with a notice for the menu) when the port cannot be opened.
func dev_host() -> bool:
    var enet := ENetMultiplayerPeer.new()
    var result: Error = enet.create_server(Global.dev_port, ShipTemplates.max_players(ship_id) - 1)
    if result != OK:
        log_ref.error("Dev host: cannot listen on port %s: %s" % [Global.dev_port, error_string(result)])
        set_notice("Cannot host on port %s. Is another copy of the game already hosting?" % Global.dev_port)
        return false
    log_ref.info("Dev host listening on port %s" % Global.dev_port)
    set_notice("")
    peer = enet
    dev_session = true
    _attach_peer()
    return true

# Start connecting to the dev address. The result arrives as connected_to_server or connection_failed.
func dev_join() -> bool:
    var enet := ENetMultiplayerPeer.new()
    var result: Error = enet.create_client(Global.dev_address, Global.dev_port)
    if result != OK:
        log_ref.error("Dev join: cannot connect to %s:%s: %s" % [Global.dev_address, Global.dev_port, error_string(result)])
        set_notice("Cannot connect to %s:%s." % [Global.dev_address, Global.dev_port])
        return false
    log_ref.info("Dev join: connecting to %s:%s" % [Global.dev_address, Global.dev_port])
    set_notice("")
    peer = enet
    dev_session = true
    _attach_peer()
    return true

func join_lobby_request(this_lobby_id: int) -> void:
    log_ref.trace("Attempting to join lobby %s" % this_lobby_id)
    lobby_members.clear()

    Steam.joinLobby(this_lobby_id)

# Called by the main scene once it is in the tree, so that nothing is replicated before it exists.
func tree_multiplayer_peer_setup():
    _tree_wants_peer = true
    _attach_peer()

func _attach_peer() -> void:
    if _tree_wants_peer and peer != null:
        get_tree().root.multiplayer.multiplayer_peer = peer

func leave_lobby() -> void:
    if dev_session:
        log_ref.trace("Leaving dev session")
        if peer != null:
            peer.close()
            peer = null
        _tree_wants_peer = false
        get_tree().root.multiplayer.multiplayer_peer = null
        dev_session = false
        return

    if lobby_id != 0:
        log_ref.trace("Attempting to leave current lobby %s" % lobby_id)

        # TODO: clean peer packets?
        if peer != null:
            peer.close()
            peer = null
        _tree_wants_peer = false
        Steam.leaveLobby(lobby_id)
        get_tree().root.multiplayer.multiplayer_peer = null

        lobby_id = 0

        for this_member in lobby_members:
            # Make sure this isn't your Steam ID
            if this_member['steam_id'] != SteamState.steam_id:
                Steam.closeP2PSessionWithUser(this_member['steam_id'])

        lobby_members.clear()

func check_command_line() -> void:
    var these_arguments: Array = OS.get_cmdline_args()

    # There are arguments to process
    if these_arguments.size() > 1:
        # A Steam connection argument exists
        if these_arguments[0] == "+connect_lobby":
            # Lobby invite exists so try to connect to it
            if int(these_arguments[1]) > 0:
                # At this point, you'll probably want to change scenes
                # Something like a loading into lobby screen
                log_ref.info("Command line lobby ID: %s" % these_arguments[1])
                join_lobby_request(int(these_arguments[1]))
