class_name ShipTemplates
# The ships a session can be played on. A template is this description plus its scene; the rules
# (Rust `Ship`) read rooms and doors from the scene and know nothing about a particular ship.
# The id is published in the lobby data ("ship") so every peer loads the same one.

const DEFAULT: String = "courier"

const TEMPLATES: Dictionary = {
	"courier": {
		"name": "Courier",
		"scene": "res://scenes/main.tscn",
		"min_players": 1,
		# The crew sleeps until the host starts the session, so every player needs a pod.
		"max_players": 6,
	},
}

static func has(id: String) -> bool:
	return TEMPLATES.has(id)

static func scene_of(id: String) -> String:
	return TEMPLATES.get(id, TEMPLATES[DEFAULT])["scene"]

static func max_players(id: String) -> int:
	return TEMPLATES.get(id, TEMPLATES[DEFAULT])["max_players"]
