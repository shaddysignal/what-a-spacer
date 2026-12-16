extends Control
# In-ship HUD, built in code: where you are, what you can do here, the host's Start button and the
# door console panel. It only reads what the host sent to this peer and sends requests back
# through Ship.request_interact; it decides nothing.

const SESSION_LOBBY: int = 0
const SESSION_PLAY: int = 1
const SESSION_LOST: int = 2

var ship: Node
var _status: Label
var _hint: Label
var _start: Button
var _console: PanelContainer
var _console_rows: VBoxContainer
var _console_node: Node2D = null
var _available: Dictionary = {}

@onready var log_ref = Log.create("Trace", get_path())

func _ready() -> void:
	ship = get_tree().get_first_node_in_group("ship")
	if ship == null:
		log_ref.error("No ship in the scene; HUD disabled")
		set_process(false)
		set_process_unhandled_input(false)
		return
	_build()
	ship.session_changed.connect(func(_code: int): _refresh())
	ship.place_changed.connect(func(_place: int): _refresh())
	ship.actor_changed.connect(func(_peer: int): _refresh())
	ship.links_changed.connect(_fill_console)
	_refresh()

func _build() -> void:
	_status = Label.new()
	_status.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	_status.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_status.offset_top = 8
	_status.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(_status)

	_start = Button.new()
	_start.text = "Wake the crew"
	_start.set_anchors_and_offsets_preset(Control.PRESET_CENTER_TOP)
	_start.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_start.offset_top = 40
	_start.pressed.connect(func(): ship.start_session())
	add_child(_start)

	_hint = Label.new()
	_hint.set_anchors_and_offsets_preset(Control.PRESET_CENTER_BOTTOM)
	_hint.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_hint.grow_vertical = Control.GROW_DIRECTION_BEGIN
	_hint.offset_bottom = -24
	_hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(_hint)

	_console = PanelContainer.new()
	_console.set_anchors_and_offsets_preset(Control.PRESET_CENTER)
	_console.grow_horizontal = Control.GROW_DIRECTION_BOTH
	_console.grow_vertical = Control.GROW_DIRECTION_BOTH
	_console.visible = false
	_console_rows = VBoxContainer.new()
	_console.add_child(_console_rows)
	add_child(_console)

func _my_player() -> Node2D:
	if not multiplayer.has_multiplayer_peer():
		return null
	var me: int = multiplayer.get_unique_id()
	for p in get_tree().get_nodes_in_group("players"):
		if p.get_multiplayer_authority() == me:
			return p
	return null

func _refresh() -> void:
	var session: int = ship.get_session()
	var me = _my_player()
	_start.visible = session == SESSION_LOBBY and ship.is_host()
	if session == SESSION_LOBBY:
		_status.text = "Asleep in the pod. Waiting for the host to wake the crew."
	elif session == SESSION_LOST:
		_status.text = "The whole crew is down. The ship flies on without you. (Leave to return to the menu.)"
	elif me != null and me.is_down():
		_status.text = "You are down." if me.get_carrier() == 0 else "You are being carried."
	else:
		var place: int = ship.my_place()
		var text: String = ship.place_name(place)
		var function: String = ship.place_function(place)
		if function != "":
			text += " (%s)" % function
		_status.text = text

func _nearest(group: String, from: Vector2) -> Node2D:
	var best: Node2D = null
	var best_distance: float = ship.interact_range
	for node in get_tree().get_nodes_in_group(group):
		var d: float = node.global_position.distance_to(from)
		if d <= best_distance:
			best = node
			best_distance = d
	return best

# What the interact key would do right now: {label, action, target, arg}, or {} for nothing.
func _what_is_available() -> Dictionary:
	var me = _my_player()
	if me == null or ship.get_session() != SESSION_PLAY or me.is_down():
		return {}
	var here: Vector2 = me.global_position
	if ship.carrying(multiplayer.get_unique_id()) != 0:
		var pod = _nearest("life_support", here)
		if pod != null:
			return {"label": "[E] Put the body in the pod", "action": "revive", "target": pod.get_path(), "arg": 0}
		return {"label": "[E] Put the body down", "action": "drop", "target": NodePath(), "arg": 0}
	for p in get_tree().get_nodes_in_group("players"):
		if p != me and p.is_down() and p.get_carrier() == 0 and p.global_position.distance_to(here) <= ship.interact_range:
			return {"label": "[E] Carry the body", "action": "carry", "target": NodePath(), "arg": p.get_multiplayer_authority()}
	var console = _nearest("door_consoles", here)
	if console != null:
		return {"label": "[E] Door console", "action": "console", "target": console.get_path(), "arg": 0}
	return {}

func _process(_delta: float) -> void:
	_available = _what_is_available()
	var sneaking: bool = false
	var me = _my_player()
	if me != null:
		sneaking = me.is_sneaking()
	_hint.text = _available.get("label", "") + ("   (sneaking)" if sneaking else "")
	# the console panel closes when you walk away from the console
	if _console.visible and _available.get("action", "") != "console":
		_console.visible = false

func _unhandled_input(event: InputEvent) -> void:
	if not event.is_action_pressed("interact") or _available.is_empty():
		return
	if _available["action"] == "console":
		_console_node = get_node_or_null(_available["target"])
		_console.visible = not _console.visible
		_fill_console()
	else:
		ship.rpc_id(1, "request_interact", _available["target"], _available["action"], _available["arg"])

func _fill_console() -> void:
	if not _console.visible:
		return
	Global.queue_free_children(_console_rows)
	var title := Label.new()
	title.text = "Door control"
	_console_rows.add_child(title)
	for link in ship.link_count():
		var button := Button.new()
		button.text = "%s: %s" % [ship.link_label(link), "LOCKED" if ship.link_locked(link) else "automatic"]
		button.pressed.connect(_on_console_door.bind(link))
		_console_rows.add_child(button)

func _on_console_door(link: int) -> void:
	if _console_node != null:
		ship.rpc_id(1, "request_interact", _console_node.get_path(), "lock", link)
