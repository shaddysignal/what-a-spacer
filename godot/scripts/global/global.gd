extends Node

const log_level = "Trace"

# Dev mode: play without Steam over a direct ENet connection (same machine or LAN).
#   godot --path godot -- --dev[=ADDRESS[:PORT]]        menu as usual: Create hosts, Search lists the address
#   godot --path godot -- --dev-host[=PORT]             the same, and presses Create for you
#   godot --path godot -- --dev-join[=ADDRESS[:PORT]]   the same, and presses Search + Connect for you
# Steam is not initialised in dev mode; lobby chat is local only.
const DEV_DEFAULT_PORT: int = 24565

var dev_enabled: bool = false
var dev_role: String = "" # what to press automatically at the first menu: "", "host" or "join"
var dev_address: String = "127.0.0.1"
var dev_port: int = DEV_DEFAULT_PORT

func _ready() -> void:
    Log.global_level_update(log_level)
    _read_dev_args()

func is_dev() -> bool:
    return dev_enabled

func _read_dev_args() -> void:
    for arg in OS.get_cmdline_user_args():
        if arg == "--dev-host" or arg.begins_with("--dev-host="):
            dev_enabled = true
            dev_role = "host"
            var value = arg.trim_prefix("--dev-host").trim_prefix("=")
            if value.is_valid_int():
                dev_port = int(value)
        elif arg == "--dev-join" or arg.begins_with("--dev-join="):
            dev_enabled = true
            dev_role = "join"
            _read_dev_address(arg.trim_prefix("--dev-join").trim_prefix("="))
        elif arg == "--dev" or arg.begins_with("--dev="):
            dev_enabled = true
            _read_dev_address(arg.trim_prefix("--dev").trim_prefix("="))

func _read_dev_address(value: String) -> void:
    if value == "":
        return
    var parts = value.split(":")
    dev_address = parts[0]
    if parts.size() > 1 and parts[1].is_valid_int():
        dev_port = int(parts[1])

func queue_free_children(node: Node) -> void:
    for child in node.get_children():
        child.queue_free()

func await_sec(sec: float):
    await get_tree().create_timer(sec).timeout
