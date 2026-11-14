# Loads every script and scene of the project headless and prints CHECK ok/FAIL per file.
# Run from the repo root:  godot --headless --path godot -s "$PWD/tools/check_godot.gd"
# Steam does not need to be running (expect "Steam may not be initialized" noise from the autoloads).
extends SceneTree
func _walk(dir: String, out: Array) -> void:
	for d in DirAccess.get_directories_at(dir):
		_walk(dir.path_join(d), out)
	for f in DirAccess.get_files_at(dir):
		if f.ends_with(".gd") or f.ends_with(".tscn"):
			out.append(dir.path_join(f))
func _initialize() -> void:
	var files: Array = []
	_walk("res://scripts", files)
	_walk("res://scenes", files)
	for f in files:
		var r = ResourceLoader.load(f)
		print("CHECK ", "ok  " if r != null else "FAIL", " ", f)
		if r is PackedScene:
			var n = r.instantiate()
			if n == null: print("CHECK FAIL instantiate ", f)
			else: n.free()
	quit()
