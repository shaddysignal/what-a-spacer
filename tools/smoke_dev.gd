extends SceneTree
# Full-path smoke test without Steam (dev mode, ENet on localhost): two game windows, each played
# from the first menu to the exit button through input events only. Run through tools/smoke_dev.sh:
#   godot --path godot -s "$PWD/tools/smoke_dev.gd" -- --dev=127.0.0.1:PORT --smoke=host
#   godot --path godot -s "$PWD/tools/smoke_dev.gd" -- --dev=127.0.0.1:PORT --smoke=join
#
# What is played (mouse clicks, key presses, typed text; nothing is called directly):
#   menu -> Create / Search + Connect -> pods -> chat -> Wake the crew -> walk through doors ->
#   door console (E, lock, unlock, a locked door stops you) -> sneak (Shift) -> walking noise leaves
#   a trace and brings a creature -> down -> carried (E), dropped, carried to a pod and revived ->
#   whole crew down (lost) -> Leave -> join refused (session started) -> Exit; host: Leave ->
#   Create again (fresh session) -> Quit.
# Also: hosting on a busy port is refused with a message on the menu.
#
# Only these are not played, and each is marked "(hook)" or "(hostile)" where it happens:
#   - the host silences / forces the noise rules and clears or adds a creature through Ship.debug_*,
#     so that the random part of the game cannot change the order of the script;
#   - one request sent as a cheating client would send it (lock a door from far away).
# Expectations read the game state and the texts on screen. Screenshots of every stage go to
# --smoke-out=DIR (windowed runs only). Last line: "SMOKE <role> PASS" or "SMOKE <role> FAIL: ...".

const MENU := "res://scenes/main_menu.tscn"
const DOOR_CABIN_CONTROL: int = 0
const DOOR_LS_WEAPONSARY: int = 6
const CONSOLE_STAND := Vector2(610, 185)
const CONTROL_POINT := Vector2(600, 215)
const CABIN_POINT := Vector2(690, 95)
const TOTAL_TIMEOUT: float = 240.0

var _role: String = ""
var _out: String = ""
var _failures: Array = []
var _shots: int = 0
var _done: bool = false
var _ship: Node
var _me: Node2D
var _aboard: bool = false

# ---------------------------------------------------------------- reporting

func _say(text: String) -> void:
	print("SMOKE %s %s" % [_role, text])

func _expect(ok: bool, what: String) -> bool:
	_say(("ok: " if ok else "EXPECTATION FAILED: ") + what)
	if not ok:
		_failures.append(what)
		await _shot("failed")
	return ok

func _result() -> void:
	if _done:
		return
	_done = true
	if _failures.is_empty():
		_say("PASS")
	else:
		_say("FAIL: " + "; ".join(_failures))

# The game is left through its own exit button, so the verdict is printed on the way out.
func _finalize() -> void:
	_result()

func _shot(name: String) -> void:
	if _out == "" or DisplayServer.get_name() == "headless":
		return
	# a window that is covered or minimised is not drawn: no picture then, but the test goes on
	var drawn: Array = [false]
	var mark := func(): drawn[0] = true
	RenderingServer.frame_post_draw.connect(mark, CONNECT_ONE_SHOT)
	for i in 30:
		await process_frame
		if drawn[0]:
			break
	if not drawn[0]:
		RenderingServer.frame_post_draw.disconnect(mark)
		_say("no screenshot '%s': the window is not being drawn (covered?)" % name)
		return
	_shots += 1
	root.get_texture().get_image().save_png("%s/%s-%02d-%s.png" % [_out, _role, _shots, name])

# ---------------------------------------------------------------- waiting

func _wait(sec: float) -> void:
	await create_timer(sec).timeout

func _until(condition: Callable, timeout: float) -> bool:
	var left: float = timeout
	while left > 0.0:
		await _still_aboard()
		if condition.call():
			return true
		await create_timer(0.1).timeout
		left -= 0.1
	await _still_aboard()
	return condition.call()

# The script expects to be in the ship from _enter_ship until it clicks Leave. Thrown out earlier
# (the other side went away), there is nothing left to play: stop here.
func _still_aboard() -> void:
	if _aboard and not (is_instance_valid(_ship) and is_instance_valid(_me) and _in_ship()):
		_aboard = false
		_failures.append("thrown out of the ship in the middle of the test")
		quit(1)
		await create_timer(60.0).timeout

# ---------------------------------------------------------------- input: the only way the test acts

func _send(event: InputEvent) -> void:
	Input.parse_input_event(event)
	Input.flush_buffered_events()

func _move_mouse(at: Vector2) -> void:
	var motion := InputEventMouseMotion.new()
	motion.position = at
	motion.global_position = at
	_send(motion)
	await process_frame

func _click_at(at: Vector2) -> void:
	await _move_mouse(at)
	for pressed in [true, false]:
		var button := InputEventMouseButton.new()
		button.button_index = MOUSE_BUTTON_LEFT
		button.pressed = pressed
		button.position = at
		button.global_position = at
		_send(button)
		await process_frame
		await process_frame

func _window_point_of(control: Control) -> Vector2:
	return root.get_final_transform() * (control.get_global_transform_with_canvas() * (control.size / 2.0))

# Clicks a control the way a player would: it has to be visible, inside the window and not covered.
func _click(control: Control, what: String) -> bool:
	if control == null or not control.is_visible_in_tree():
		await _expect(false, "%s is on screen to be clicked" % what)
		return false
	var at: Vector2 = _window_point_of(control)
	if not Rect2(Vector2.ZERO, Vector2(root.size)).has_point(at):
		await _expect(false, "%s is inside the window (it is at %s, window %s)" % [what, at, root.size])
		return false
	await _move_mouse(at)
	var hovered: Control = root.gui_get_hovered_control()
	if hovered != control and (hovered == null or not control.is_ancestor_of(hovered)):
		await _expect(false, "%s is not covered (the pointer is over %s)" % [what, hovered.get_path() if hovered else "nothing"])
		return false
	await _click_at(at)
	return true

func _key(keycode: Key, pressed: bool, unicode: int = 0) -> void:
	var key := InputEventKey.new()
	key.keycode = keycode
	key.physical_keycode = keycode
	key.unicode = unicode
	key.pressed = pressed
	_send(key)
	await process_frame

func _tap(keycode: Key, unicode: int = 0) -> void:
	await _key(keycode, true, unicode)
	await _key(keycode, false)
	await process_frame

func _type(text: String) -> void:
	for i in text.length():
		var code: int = text.unicode_at(i)
		var keycode: Key = KEY_SPACE if code == 32 else (OS.find_keycode_from_string(text[i].to_upper()) as Key)
		await _tap(keycode, code)

# ---------------------------------------------------------------- reading the screen and the state

func _in_menu() -> bool:
	return current_scene != null and current_scene.scene_file_path == MENU

func _in_ship() -> bool:
	return current_scene != null and current_scene.name == "ShipRoot" and root.multiplayer.has_multiplayer_peer() \
		and _player_of(_my_id()) != null

func _my_id() -> int:
	return root.multiplayer.get_unique_id()

func _players() -> Array:
	return get_nodes_in_group("players")

func _player_of(peer: int) -> Node2D:
	for p in _players():
		if p.get_multiplayer_authority() == peer:
			return p
	return null

func _place(name: String) -> int:
	for i in _ship.place_count():
		if _ship.place_name(i) == name:
			return i
	return -1

func _find(node: Node, type: String, text_part: String) -> Control:
	if node is Control and node.is_class(type) and node.is_visible_in_tree() and str(node.get("text")).containsn(text_part):
		return node
	for child in node.get_children():
		var found: Control = _find(child, type, text_part)
		if found != null:
			return found
	return null

func _button(text_part: String) -> Button:
	return _find(root, "Button", text_part) as Button

# Text of every visible label under `under`, joined: what a player can read there.
func _texts(under: Node, into: Array = []) -> String:
	if under is Label and under.is_visible_in_tree() and under.text != "":
		into.append(under.text)
	for child in under.get_children():
		_texts(child, into)
	return " | ".join(into)

func _hud() -> String:
	return _texts(current_scene.get_node("UI/Hud"))

func _chat() -> String:
	return _texts(current_scene.get_node("UI/LobbyControl/BoxContainer/LobbyChat/ScrollContainer/Chat"))

func _menu_notice() -> String:
	var label: Label = current_scene.get_node_or_null("MenuContainer/ButtonsContainer/Notice")
	return label.text if label != null and label.is_visible_in_tree() else ""

func _any_trace() -> bool:
	for link in _ship.link_count():
		if _ship.link_trace(link):
			return true
	return false

# ---------------------------------------------------------------- walking by clicking the floor

# Part of the window where a click lands on the floor and not on the chat, the buttons or the HUD.
func _floor_rect() -> Rect2:
	var size := Vector2(root.size)
	return Rect2(330, 90, size.x - 330 - 40, size.y - 90 - 60)

func _to_window(world: Vector2) -> Vector2:
	return root.get_final_transform() * (root.get_canvas_transform() * world)

# The farthest point of the way to `target` that is on screen now.
func _next_click(target: Vector2) -> Vector2:
	var map: RID = root.get_world_2d().navigation_map
	var path: PackedVector2Array = NavigationServer2D.map_get_path(map, _me.global_position, target, true)
	var rect: Rect2 = _floor_rect()
	var best: Vector2 = _me.global_position
	for i in range(1, path.size()):
		var steps: int = 8
		for s in range(1, steps + 1):
			var point: Vector2 = path[i - 1].lerp(path[i], float(s) / steps)
			if not rect.has_point(_to_window(point)):
				return best
			best = point
	return best

# Clicks along the way until the character stands within `radius` of `target`. `watch` is called
# while walking (to notice things that only last a moment); walking ends early when `stop` says so.
# False when `timeout` runs out or `stop` ended it.
func _walk_to(target: Vector2, radius: float = 12.0, timeout: float = 25.0, watch: Callable = Callable(), stop: Callable = Callable()) -> bool:
	var left: float = timeout
	var last_click: Vector2 = Vector2.INF
	var since_click: float = 0.0
	while left > 0.0:
		await _still_aboard()
		if _me.global_position.distance_to(target) <= radius:
			return true
		var aim: Vector2 = _next_click(target)
		if aim.distance_to(last_click) > 4.0 or since_click > 1.5:
			await _click_at(_to_window(aim))
			last_click = aim
			since_click = 0.0
		if watch.is_valid():
			watch.call()
		if stop.is_valid() and stop.call():
			return false
		await create_timer(0.1).timeout
		left -= 0.1
		since_click += 0.1
	return _me.global_position.distance_to(target) <= radius

# ---------------------------------------------------------------- start

func _initialize() -> void:
	_run()

func _run() -> void:
	await process_frame # autoloads are ready only after the first frame
	for arg in OS.get_cmdline_user_args():
		if arg.begins_with("--smoke="):
			_role = arg.trim_prefix("--smoke=")
		elif arg.begins_with("--smoke-out="):
			_out = arg.trim_prefix("--smoke-out=")
	if _role not in ["host", "join"] or not root.get_node("Global").is_dev():
		_role = "?"
		_failures.append("start with -- --dev=ADDRESS:PORT --smoke=host|join (got %s)" % [OS.get_cmdline_user_args()])
		quit(1)
		return
	_watchdog()
	# what the engine does on a normal start
	change_scene_to_file(ProjectSettings.get_setting("application/run/main_scene"))
	await _expect(await _until(_in_menu, 10.0), "the game starts in the main menu")
	await _wait(0.5)
	await _shot("menu")
	if _role == "host":
		await _host()
	else:
		await _client()
	await _exit_game()

func _watchdog() -> void:
	await create_timer(TOTAL_TIMEOUT).timeout
	_failures.append("the test did not finish in %s s" % TOTAL_TIMEOUT)
	await _shot("timeout")
	quit(1)

# The last click of both roles: the game's own way out. The verdict is printed in _finalize.
func _exit_game() -> void:
	var button: Button
	if _in_menu():
		button = current_scene.get_node_or_null("MenuContainer/ButtonsContainer/Exit")
	elif current_scene != null:
		button = current_scene.get_node_or_null("UI/LobbyControl/QuitButton")
	if not _failures.is_empty():
		quit(1) # no point in testing the exit of a failed run
		return
	_say("leaving through the %s button" % (button.text if button else "?"))
	await _click(button, "the exit button")
	await _wait(5.0)
	_failures.append("the game did not exit after its exit button was clicked")
	quit(1)

# Both roles, once in the ship.
func _enter_ship(how: String) -> bool:
	if not await _expect(await _until(_in_ship, 20.0), "in the ship with an own character (%s)" % how):
		return false
	_ship = get_first_node_in_group("ship")
	_me = _player_of(_my_id())
	_aboard = true
	_say("peer id %s, is_server %s, window %s" % [_my_id(), root.multiplayer.is_server(), root.size])
	return true

func _leave_ship() -> void:
	_aboard = false
	await _click(current_scene.get_node("UI/LobbyControl/LeaveButton"), "the Leave button")

func _asleep_checks(is_host: bool) -> void:
	await _expect(_ship.get_session() == 0 and not _me.is_awake(), "asleep before the start")
	await _expect(_hud().containsn("asleep"), "the HUD says the crew is asleep (%s)" % _hud())
	await _expect((_button("Wake the crew") != null) == is_host, "only the host is offered 'Wake the crew'")
	await _expect(_chat() == "", "the chat starts empty (%s)" % _chat())
	var start: Vector2 = _me.global_position
	await _click_at(_to_window(start + Vector2(40, 30)))
	await _wait(0.8)
	await _expect(_me.global_position.distance_to(start) < 1.0, "a click does not move a sleeping character")

# ---------------------------------------------------------------- host

func _host() -> void:
	await _click(current_scene.get_node("MenuContainer/ButtonsContainer/Create"), "the Create button")
	if not await _enter_ship("Create"):
		return
	_say("hosting") # tools/smoke_dev.sh starts the second window on this line
	await _shot("hosting-alone")

	if not await _expect(await _until(func(): return _players().size() == 2, 40.0), "two characters on the host (got %s)" % _players().size()):
		return
	await _wait(0.5)
	var other: int = 0
	for p in _players():
		if p.get_multiplayer_authority() != 1:
			other = p.get_multiplayer_authority()
	var pods: int = _place("Life Support")
	await _expect(_ship.host_place_of(1) == pods and _ship.host_place_of(other) == pods, "host places both players in Life Support")
	await _expect(_players()[0].global_position.distance_to(_players()[1].global_position) > 10.0, "players are in different pods")
	await _asleep_checks(true)
	await _shot("two-asleep")
	await _wait(6.0) # the client checks that it is asleep and writes in the chat meanwhile

	_ship.debug_set_noise(0.0, 0.0, 1.0, 0.0) # (hook) silent until the noise part
	await _click(_button("Wake the crew"), "the 'Wake the crew' button")
	await _expect(await _until(func(): return _ship.get_session() == 1 and _me.is_awake(), 3.0), "the session starts when the host clicks 'Wake the crew'")
	await _expect(_button("Wake the crew") == null, "the 'Wake the crew' button is gone")
	await _expect(_hud().contains("Life Support"), "the HUD names the room (%s)" % _hud())

	# (hostile) a lock request from far away, as a cheating client would send it
	var console: Node2D = get_nodes_in_group("door_consoles")[0]
	_ship.rpc_id(1, "request_interact", console.get_path(), "lock", DOOR_CABIN_CONTROL)
	await _wait(0.3)
	await _expect(not _ship.link_locked(DOOR_CABIN_CONTROL), "lock refused away from the console")

	# walk to the console: three doors on the way
	var seen_open: Dictionary = {}
	var watch_doors := func():
		for link in _ship.link_count():
			if _ship.link_open(link):
				seen_open[link] = true
	await _expect(await _walk_to(CONSOLE_STAND, 12.0, 30.0, watch_doors), "the host walks to the door console by clicking (at %s)" % _me.global_position)
	await _expect(seen_open.size() >= 3 and seen_open.has(DOOR_LS_WEAPONSARY), "doors opened on the way (%s)" % [seen_open.keys()])
	await _expect(await _until(func(): return _ship.my_place() == _place("Control"), 3.0), "the host is told it is in Control")
	await _expect(await _until(func(): return not _ship.link_open(DOOR_LS_WEAPONSARY), 5.0), "the door closed behind")
	await _expect(_hud().contains("Control"), "the HUD names the new room (%s)" % _hud())

	# the console: E opens it, a click locks a door, a locked door stops the walker
	await _expect(await _until(func(): return _hud().contains("[E] Door console"), 2.0), "the HUD offers the console (%s)" % _hud())
	await _tap(KEY_E, 101)
	var door_name: String = _ship.link_label(DOOR_CABIN_CONTROL)
	await _expect(await _until(func(): return _button(door_name) != null, 2.0), "E opens the door console with a button for '%s'" % door_name)
	await _shot("console")
	await _click(_button(door_name), "the console button of the Cabin door")
	await _expect(await _until(func(): return _ship.link_locked(DOOR_CABIN_CONTROL), 2.0), "a click on the console locks the door")
	await _expect(_button(door_name) != null and _button(door_name).text.contains("LOCKED"), "the console shows the door as locked")
	await _walk_to(CABIN_POINT, 12.0, 4.0)
	await _expect(_ship.my_place() == _place("Control") and not _ship.link_open(DOOR_CABIN_CONTROL), "a locked door stays shut and stops the walker")
	await _expect(_button(door_name) == null, "the console closes when you walk away")
	await _expect(await _walk_to(CONSOLE_STAND, 12.0, 10.0), "back at the console")
	await _tap(KEY_E, 101)
	await _until(func(): return _button(door_name) != null, 2.0)
	await _click(_button(door_name), "the console button of the Cabin door")
	await _expect(await _until(func(): return not _ship.link_locked(DOOR_CABIN_CONTROL), 2.0), "a second click releases the door")
	await _tap(KEY_E, 101)
	await _expect(await _until(func(): return _button(door_name) == null, 2.0), "E closes the console")

	# sneaking is silent, walking is not: (hook) walking always heard, sneaking never, always a trace
	_ship.debug_set_noise(1.0, 0.0, 1.0, 0.0)
	await _key(KEY_SHIFT, true)
	await _expect(await _walk_to(CABIN_POINT, 12.0, 15.0), "the host sneaks into the Cabin (Shift held)")
	await _expect(_me.is_sneaking() and _hud().contains("(sneaking)"), "the HUD shows sneaking (%s)" % _hud())
	await _expect(_ship.my_place() == _place("Cabin") and not _any_trace() and _ship.creature_count() == 0, "sneaking in left no trace")
	await _key(KEY_SHIFT, false)
	await _wait(0.3)
	await _expect(not _me.is_sneaking(), "sneaking ends when Shift is released")

	# walking between two rooms: a trace first, then something comes through a traced door
	var crossings: int = 0
	var to_cabin: bool = false
	var traced: bool = false
	var arrived := func(): return _ship.creature_count() > 0
	while _ship.creature_count() == 0 and crossings < 8:
		await _walk_to(CABIN_POINT if to_cabin else CONTROL_POINT, 12.0, 15.0, Callable(), arrived)
		await _wait(0.3)
		crossings += 1
		to_cabin = not to_cabin
		if not traced and _any_trace():
			traced = true
			await _expect(_chat().contains("bulkhead"), "the walker is told about the noise in the chat (%s)" % _chat())
			await _shot("trace")
	await _expect(traced, "walking left a trace on a door")
	await _expect(_ship.creature_count() == 1, "a creature came aboard through a traced door after %s crossings" % crossings)
	await _expect(_chat().contains("heard you"), "the walker is told something is aboard")

	# it finds the walker and brings them down
	var creature: Node2D = get_nodes_in_group("creatures")[0]
	var left: float = 40.0
	while not _ship.actor_down(1) and left > 0.0:
		await _click_at(_to_window(_next_click(creature.global_position)))
		await _wait(0.3)
		left -= 0.3
	await _expect(_ship.actor_down(1), "the creature brings the host down")
	await _shot("down")
	await _expect(_hud().contains("You are down"), "the HUD says so (%s)" % _hud())
	await _expect(_ship.get_session() == 1, "session goes on while the other player stands")
	var before: Vector2 = _me.global_position
	await _click_at(_to_window(before + Vector2(-40, 20)))
	await _wait(0.6)
	await _expect(_me.global_position.distance_to(before) < 2.0, "a downed player cannot walk")
	_ship.debug_clear_creatures() # (hook) the way is made safe and silent for the rescuer
	_ship.debug_set_noise(0.0, 0.0, 1.0, 0.0)

	# the client carries the body to a pod
	await _expect(await _until(func(): return not _ship.actor_down(1), 90.0), "host is revived by the client")
	var nearest: float = 9999.0
	for pod in get_nodes_in_group("life_support"):
		nearest = min(nearest, pod.global_position.distance_to(_me.global_position))
	await _expect(nearest < 5.0, "host wakes inside a pod (distance %.1f)" % nearest)
	await _wait(0.5)
	await _expect(_hud().contains("Life Support"), "the HUD is back to the room (%s)" % _hud())
	await _shot("revived")
	var start: Vector2 = _me.global_position
	await _walk_to(start + Vector2(0, -25), 6.0, 5.0)
	await _expect(_me.global_position.distance_to(start) > 10.0, "a revived player walks again")

	# both in one room with a creature: the whole crew goes down
	await _wait(1.0)
	_ship.debug_spawn_creature(pods) # (hook)
	await _expect(await _until(func(): return _ship.get_session() == 2, 40.0), "the session is lost when everyone is down")
	await _wait(0.5)
	await _expect(_hud().contains("whole crew is down"), "the HUD says the session is lost (%s)" % _hud())
	await _shot("lost")

	# the client leaves, tries to come back and is refused
	await _expect(await _until(func(): return _players().size() == 1, 30.0), "the client's character is gone when it leaves")
	await _wait(12.0)
	await _expect(_players().size() == 1, "nobody joined the session in progress")

	# leave, host again: a fresh session
	await _leave_ship()
	await _expect(await _until(_in_menu, 10.0), "Leave returns the host to the menu")
	await _expect(not root.get_node("SteamNetwork").in_session(), "no session after leaving")
	await _wait(0.5)
	await _click(current_scene.get_node("MenuContainer/ButtonsContainer/Create"), "the Create button (second time)")
	if not await _enter_ship("Create again"):
		return
	await _wait(1.0)
	var clean: bool = _ship.get_session() == 0 and _players().size() == 1 and _ship.creature_count() == 0 and not _any_trace() \
		and get_nodes_in_group("creatures").is_empty() and not _ship.actor_down(1)
	await _expect(clean, "hosting again starts a fresh session")
	await _expect(_button("Wake the crew") != null and _hud().containsn("asleep"), "and it waits for 'Wake the crew' again (%s)" % _hud())
	await _shot("hosting-again")

# ---------------------------------------------------------------- client

func _client() -> void:
	# hosting on a port that is taken: refused, with the reason on the menu
	await _click(current_scene.get_node("MenuContainer/ButtonsContainer/Create"), "the Create button")
	await _wait(1.0)
	await _expect(_in_menu() and not root.get_node("SteamNetwork").in_session(), "hosting on a busy port leaves you in the menu")
	await _expect(_menu_notice().contains("port"), "and the menu says why (%s)" % _menu_notice())
	await _shot("port-busy")

	# search, connect
	var list: Node = current_scene.get_node("MenuContainer/LeftContainer/ScrollContainer/LobbiesContainer")
	await _expect(list.get_child_count() == 0, "the lobby list starts empty (%s rows)" % list.get_child_count())
	await _click(current_scene.get_node("MenuContainer/LeftContainer/LobbyFilterSearch/Search"), "the Search button")
	await _wait(0.5)
	await _expect(list.get_child_count() == 1, "Search lists the host (%s rows)" % list.get_child_count())
	await _shot("search")
	await _click(_button("connect"), "the Connect button")
	if not await _enter_ship("Search + Connect"):
		return
	await _expect(not root.multiplayer.is_server(), "client is not the server")
	await _expect(await _until(func(): return _players().size() == 2, 20.0), "two characters on the client (got %s)" % _players().size())
	await _asleep_checks(false)

	# chat (local only in dev mode), typed
	var chat_input: LineEdit = current_scene.get_node("UI/LobbyControl/BoxContainer/LobbyChat/Input/InputEdit")
	await _click(chat_input, "the chat input")
	await _type("hello crew")
	await _tap(KEY_ENTER)
	await _expect(await _until(func(): return _chat().contains("hello crew"), 2.0), "a typed chat line appears (%s)" % _chat())
	await _expect(chat_input.text == "", "the chat input is cleared")
	await _shot("asleep-chat")

	await _expect(await _until(func(): return _ship.get_session() == 1 and _me.is_awake(), 30.0), "client sees the session start")
	await _expect(_ship.place_name(_ship.my_place()) == "Life Support" and _hud().contains("Life Support"), "client is told its own place (%s)" % _hud())

	# what the host does is visible here
	await _expect(await _until(func(): return _ship.link_open(DOOR_LS_WEAPONSARY), 10.0), "client sees the door open for the host")
	await _expect(current_scene.get_node("Doors/Door07").is_open(), "the door node on the client is opening")
	await _expect(await _until(func(): return _ship.link_locked(DOOR_CABIN_CONTROL), 30.0), "client sees the door locked from the console")
	await _expect(await _until(_any_trace, 60.0), "client sees the trace on a door")
	await _shot("trace-seen")
	await _expect(await _until(func(): return get_nodes_in_group("creatures").size() > 0, 60.0), "client sees the creature")
	var body: Node2D = _player_of(1)
	var down: bool = await _until(func(): return _ship.actor_down(1), 60.0)
	if not await _expect(down and body != null and body.is_down(), "client sees the host go down"):
		return
	await _expect(await _until(func(): return get_nodes_in_group("creatures").size() == 0, 5.0), "client sees the creature gone")

	# walk to the body (the chat was used before: keys must reach the game again), carry it
	await _expect(await _walk_to(body.global_position, 35.0, 40.0), "client walks to the body by clicking (at %s, body at %s)" % [_me.global_position, body.global_position])
	await _expect(await _until(func(): return _hud().contains("[E] Carry the body"), 2.0), "the HUD offers to carry the body (%s)" % _hud())
	await _shot("at-the-body")
	await _tap(KEY_E, 101)
	await _expect(await _until(func(): return _ship.carrying(_my_id()) == 1, 3.0), "E picks the body up")
	await _expect(await _until(func(): return _hud().contains("[E] Put the body down"), 2.0), "the HUD offers to put it down (%s)" % _hud())
	await _tap(KEY_E, 101)
	await _expect(await _until(func(): return _ship.carrying(_my_id()) == 0, 3.0), "E puts the body down")
	await _wait(0.3)
	await _tap(KEY_E, 101)
	await _expect(await _until(func(): return _ship.carrying(_my_id()) == 1, 3.0), "E picks it up again")

	# to a pod
	var pod: Node2D = get_nodes_in_group("life_support")[0]
	await _expect(await _walk_to(pod.global_position, 40.0, 40.0), "client carries the body to a pod (at %s)" % _me.global_position)
	await _expect(body.global_position.distance_to(_me.global_position) < 30.0, "the body follows its carrier")
	await _expect(await _until(func(): return _hud().contains("[E] Put the body in the pod"), 2.0), "the HUD offers the pod (%s)" % _hud())
	await _shot("at-the-pod")
	await _tap(KEY_E, 101)
	await _expect(await _until(func(): return not _ship.actor_down(1) and _ship.carrying(_my_id()) == 0, 3.0), "E at the pod revives the host")

	# everyone down
	await _expect(await _until(func(): return _ship.get_session() == 2, 60.0), "client sees the session lost")
	await _wait(0.5)
	await _expect(_me.is_down() and _hud().contains("whole crew is down"), "the HUD says the session is lost (%s)" % _hud())
	await _shot("lost")

	# leave; a session in progress cannot be joined
	await _leave_ship()
	await _expect(await _until(_in_menu, 10.0), "Leave returns the client to the menu")
	await _expect(not root.get_node("SteamNetwork").in_session() and _menu_notice() == "", "no session and nothing to report after leaving")
	await _wait(0.5)
	await _click(current_scene.get_node("MenuContainer/LeftContainer/LobbyFilterSearch/Search"), "the Search button (second time)")
	await _wait(0.5)
	await _click(_button("connect"), "the Connect button (second time)")
	await _wait(1.0)
	var back: bool = await _until(func(): return _in_menu() and _menu_notice() != "", 10.0)
	await _expect(back and _menu_notice().contains("already started"), "joining a session in progress ends in the menu with the reason (%s)" % (_menu_notice() if _in_menu() else "not in the menu"))
	await _expect(get_nodes_in_group("ship").is_empty() and get_nodes_in_group("players").is_empty(), "nothing of the ship is left behind")
	await _shot("refused")
