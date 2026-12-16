extends Label
# Why the last attempt to host or join did not work (see SteamNetwork.notice). Hidden when empty.

func _ready() -> void:
	SteamNetwork.notice_changed.connect(_show)
	_show()

func _show() -> void:
	text = SteamNetwork.notice
	visible = text != ""
