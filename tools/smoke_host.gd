extends SceneTree
# Host-only smoke test, no window needed. Needs a running, logged-in Steam client.
# Drives the real scenes: main menu -> Create -> loading screen -> ship -> spawn -> start session -> move -> lobby list -> Leave.
# It creates a real public lobby on Steam for a few seconds under the logged-in account.
# Run from the repo root:  godot --headless --path godot -s "$PWD/tools/smoke_host.gd" 2>&1 | grep SMOKE
# Last line is "SMOKE PASS" or "SMOKE FAIL: ..."; exit code 0 / 1.
# A second peer cannot be simulated here: joining over Steam needs another Steam account.
# For host + client without Steam see tools/smoke_dev.sh.

var _lobbies: Array = []
var _lobbies_answered: bool = false
var _failures: Array = []

# Not a lambda on purpose: a lambda left connected to a Steam signal crashes GodotSteam at exit.
func _on_lobby_list(lobbies: Array) -> void:
	_lobbies = lobbies
	_lobbies_answered = true

func _expect(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)
		print("SMOKE expectation failed: ", what)

func _initialize() -> void:
	_run()

func _wait(sec: float) -> void:
	await create_timer(sec).timeout

func _state(tag: String) -> void:
	var sn = root.get_node("SteamNetwork")
	var cs = current_scene
	var players = get_nodes_in_group("players")
	var pos = players[0].global_position if players.size() > 0 else null
	print("SMOKE %s | scene=%s lobby=%s peer=%s members=%s is_server=%s uid=%s players=%s pos=%s" % [
		tag, cs.name if cs else "<none>", sn.lobby_id, sn.peer != null, sn.lobby_members.size(),
		root.multiplayer.is_server() if root.multiplayer.has_multiplayer_peer() else "-",
		root.multiplayer.get_unique_id() if root.multiplayer.has_multiplayer_peer() else "-", players.size(), pos])

func _run() -> void:
	await process_frame
	var ss = root.get_node("SteamState")
	print("SMOKE steam id set=%s online=%s name set=%s" % [ss.steam_id != 0, ss.is_online, ss.steam_username != ""])
	if ss.steam_id == 0:
		print("SMOKE FAIL: Steam did not initialize (is the Steam client running and logged in?)")
		quit(1)
		return
	var menu = load("res://scenes/main_menu.tscn").instantiate()
	root.add_child(menu)
	current_scene = menu
	await _wait(0.5)
	_state("menu")
	menu.get_node("MenuContainer/ButtonsContainer/Create")._on_pressed()
	for i in 16:
		await _wait(0.5)
		_state("t+%.1f" % ((i + 1) * 0.5))
		if get_nodes_in_group("players").size() > 0:
			break
	var players = get_nodes_in_group("players")
	_expect(current_scene != null and current_scene.name == "ShipRoot", "ship scene became current")
	_expect(root.get_node("SteamNetwork").lobby_id != 0, "lobby created")
	_expect(players.size() == 1, "exactly one player spawned (got %s)" % players.size())
	if players.size() > 0:
		var p = players[0]
		print("SMOKE player authority=%s camera_current=%s" % [p.get_multiplayer_authority(), p.get_node("Camera2D").is_current()])
		# the crew sleeps until the host starts the session
		var ship = current_scene.get_node("ShipModel")
		_expect(ship.get_session() == 0 and not p.is_awake(), "asleep before the session starts")
		ship.start_session()
		await _wait(0.3)
		_expect(ship.get_session() == 1 and p.is_awake(), "session started, player awake")
		var start: Vector2 = p.global_position
		p.set_movement_target(start + Vector2(60, 0))
		await _wait(2.0)
		print("SMOKE moved from %s to %s" % [start, p.global_position])
		_expect(p.get_multiplayer_authority() == 1, "host player has authority 1")
		_expect(p.get_node("Camera2D").is_current(), "player camera is current")
		_expect(p.global_position.distance_to(start) > 20.0, "player moved towards click target")
		var doors = current_scene.get_node("Doors").get_children()
		print("SMOKE doors=%s first door progress=%s" % [doors.size(), doors[0].get_node("DoorPath/DoorPosition").progress_ratio])
	# search lobby list: should contain our lobby
	Steam.lobby_match_list.connect(_on_lobby_list)
	var sn = root.get_node("SteamNetwork")
	var listed := false
	# Steam's lobby search lags behind lobby creation, so ask a few times. Not finding it is a warning only.
	for attempt in 4:
		_lobbies_answered = false
		Steam.addRequestLobbyListDistanceFilter(Steam.LOBBY_DISTANCE_FILTER_WORLDWIDE)
		Steam.addRequestLobbyListStringFilter("mode", "GodotStream Spacers Game Test", Steam.LOBBY_COMPARISON_EQUAL)
		Steam.requestLobbyList()
		for i in 10:
			await _wait(0.5)
			if _lobbies_answered:
				break
		listed = _lobbies.has(sn.lobby_id)
		print("SMOKE lobby list try %s: answered=%s count=%s contains ours=%s" % [attempt + 1, _lobbies_answered, _lobbies.size(), listed])
		if listed:
			break
		await _wait(1.5)
	Steam.lobby_match_list.disconnect(_on_lobby_list)
	if not listed:
		print("SMOKE WARNING: our lobby did not show up in the public lobby search (Steam search can lag)")
	# leave
	var leave = current_scene.get_node_or_null("UI/LobbyControl/LeaveButton")
	if leave:
		leave._on_pressed()
		await _wait(2.5)
		_state("after leave")
		_expect(sn.lobby_id == 0 and sn.peer == null, "lobby left and peer released")
		_expect(current_scene != null and current_scene.name == "CenterContainer", "back on the main menu")
		_expect(get_nodes_in_group("players").size() == 0, "players removed")
	else:
		_expect(false, "Leave button found")
		sn.leave_lobby()
	if _failures.is_empty():
		print("SMOKE PASS")
		quit(0)
	else:
		print("SMOKE FAIL: ", "; ".join(_failures))
		quit(1)
