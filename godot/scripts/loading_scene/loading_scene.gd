extends Control
class_name LoadingScene

enum State {
    LOAD, WAIT, DONE
}

signal loading_done

var target_scene_path
var signal_handle = null
var message = null

var target_scene_node

var loading_status: int
var progress: Array[float]
var current_state = State.LOAD
var signal_reached = false

@onready var log_ref = Log.create("Trace", get_path())

@onready var progress_bar: ProgressBar = $LoadingPanel/Control/WaitingContainer/LoadingBar
@onready var label: Label = $LoadingPanel/Control/WaitingContainer/MessageLabel

func _ready() -> void:
    if signal_handle:
        signal_handle.connect(_on_signal_reached)
        label.text = message

    ResourceLoader.load_threaded_request(target_scene_path)
    
func _process(_delta: float) -> void:
    # TODO: fucking hate this match shit
    match current_state:
        State.LOAD:
            _on_load_state()
        State.WAIT:
            _on_wait_state()
        State.DONE:
            _on_done_state()

func _on_load_state():
    loading_status = ResourceLoader.load_threaded_get_status(target_scene_path, progress)
    
    match loading_status:
        ResourceLoader.THREAD_LOAD_IN_PROGRESS:
            progress_bar.value = progress[0] * 100
        ResourceLoader.THREAD_LOAD_LOADED:
            current_state = State.WAIT
            progress_bar.value = 100

            target_scene_node = SceneAuthority.init_packed_scene(ResourceLoader.load_threaded_get(target_scene_path), {})

            get_tree().root.add_child(target_scene_node)
            get_tree().root.move_child(target_scene_node, 0)
        ResourceLoader.THREAD_LOAD_FAILED:
            log_ref.error("Could not load %s" % target_scene_path)
            SceneAuthority.with_path("res://scenes/main_menu.tscn")

func _on_wait_state():
    # TODO: every frame is okay?
    label.visible = true

    if !signal_handle || signal_reached:
        current_state = State.DONE

func _on_done_state():
    log_ref.trace("loading screen done with %s" % target_scene_path)
    loading_done.emit()
    set_process(false)

    get_tree().current_scene.queue_free()
    get_tree().current_scene = target_scene_node

# Abandoned before it finished (e.g. the connection failed): the half-entered scene goes too.
func _exit_tree() -> void:
    if current_state != State.DONE and target_scene_node != null and is_instance_valid(target_scene_node):
        target_scene_node.queue_free()

func _on_signal_reached():
    signal_reached = true
