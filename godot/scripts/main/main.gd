extends Node2D

@onready var ui_layer = $UI
@onready var player_spawner = $PlayerSpawner
@onready var ship = $ShipModel

@onready var log_ref = Log.create("Trace", get_path())

# Host only.
var _hosting: bool = false
var _spawned: Dictionary = {}    # peer id -> Player
var _waiting: Array[int] = []    # peers queued for a free pod, oldest first
var _reserved: Dictionary = {}   # pod -> ticks (msec) until which it is held for a player just spawned
var _leaving: bool = false

func _ready() -> void:
    player_spawner.spawned.connect(_on_player_spawned)
    player_spawner.despawned.connect(func(_node: Node): log_ref.trace("DESPAWNED: event fired"))
    
    SteamNetwork.tree_multiplayer_peer_setup()

    get_tree().current_scene.loading_done.connect(_on_scene_ready)

func _on_player_spawned(p: Player):
    if p.is_multiplayer_authority():
        log_ref.trace("setup camera for player %s (%s)" % [p.get_path(), p.get_multiplayer_authority()])
        p.camera_setup()

func _on_scene_ready():
    ui_layer.visible = true

    # Only here is the peer guaranteed to be attached (lobby join is async), so is_server() is meaningful
    ship.begin()
    ship.notice.connect(func(text: String): SignalBus.game_message.emit("ship", text))

    if multiplayer.is_server():
        _hosting = true
        multiplayer.peer_disconnected.connect(_on_peer_disconnect)
        ship.session_changed.connect(_on_session_changed)
        # The host also plays. This call is the only place that assumes so.
        _request_spawn()
    else:
        multiplayer.server_disconnected.connect(_on_server_disconnect) # Never called?
        multiplayer.peer_disconnected.connect(func(id: int): if id == 1: _on_server_disconnect())
        _request_spawn.rpc_id(1)

func _physics_process(_delta: float) -> void:
    if _hosting and not _waiting.is_empty():
        _serve_queue()

func _on_session_changed(code: int) -> void:
    # No joining a session in progress
    if code != 0:
        SteamNetwork.set_joinable(false)

func _on_server_disconnect():
    if _leaving:
        return
    _leaving = true
    # Deferred: this runs inside the multiplayer poll, and dropping the peer there crashes the engine
    _leave_to_menu.call_deferred()

func _leave_to_menu() -> void:
    SteamNetwork.leave_lobby()
    SceneAuthority.with_path("res://scenes/main_menu.tscn")

func _on_peer_disconnect(id: int):
    _waiting.erase(id)
    _spawned.erase(id)
    var players = get_tree().get_nodes_in_group("players")
    var to_delete = players.filter(func(p: Node): return p.get_multiplayer_authority() == id)
    for p in to_delete:
        p.queue_free()

# A peer asks for its character. The host decides: one per peer, only before the session starts,
# only up to the ship's player limit. The caller is identified by the sender id, never by an argument.
@rpc("any_peer", "call_remote", "reliable")
func _request_spawn() -> void:
    if not multiplayer.is_server():
        return
    var id: int = multiplayer.get_remote_sender_id()
    if id == 0:
        id = multiplayer.get_unique_id() # local call by the host

    if _spawned.has(id) or _waiting.has(id):
        log_ref.warn("Peer %s asked for a second character; refused" % id)
        return
    var refusal: String = ""
    if ship.get_session() != 0:
        refusal = "The session has already started."
    elif _spawned.size() + _waiting.size() >= ShipTemplates.max_players(SteamNetwork.ship_id):
        refusal = "The ship is full."
    if refusal != "":
        log_ref.warn("Peer %s refused: %s" % [id, refusal])
        if id != multiplayer.get_unique_id():
            _spawn_refused.rpc_id(id, refusal)
            # it should leave by itself now; a peer that stays is dropped
            get_tree().create_timer(2.0).timeout.connect(_drop_peer.bind(id))
        return

    _waiting.append(id)
    _serve_queue()

func _drop_peer(id: int) -> void:
    if multiplayer.has_multiplayer_peer() and id in multiplayer.get_peers() and not _spawned.has(id):
        log_ref.warn("Peer %s was refused and did not leave; dropping it" % id)
        multiplayer.multiplayer_peer.disconnect_peer(id)

# Host -> one client: you get no character here. The client goes back to the menu.
@rpc("authority", "call_remote", "reliable")
func _spawn_refused(reason: String) -> void:
    log_ref.warn("Not joining: %s" % reason)
    SteamNetwork.set_notice("The host did not let you in: %s" % reason)
    _on_server_disconnect()

# Give waiting peers a pod each while free pods last; the rest wait for one to be left.
func _serve_queue() -> void:
    while not _waiting.is_empty():
        var pod = _free_pod()
        if pod == null:
            return
        var id: int = _waiting.pop_front()
        # the pod's occupancy area only notices the new body on a later physics frame
        _reserved[pod] = Time.get_ticks_msec() + 1000

        var ch = player_spawner.spawn([id, pod.get_node("Marker").global_position])
        _spawned[id] = ch
        log_ref.trace("Player spawn with authority %s" % ch.get_multiplayer_authority())
        if id == multiplayer.get_unique_id():
            ch.camera_setup()

func _free_pod() -> Node:
    var pods = get_tree().get_nodes_in_group("life_support")
    pods.shuffle()
    var now: int = Time.get_ticks_msec()
    for pod in pods:
        if _reserved.get(pod, 0) > now:
            continue
        if pod.get_node("PodArea").has_overlapping_bodies():
            continue
        return pod
    return null
