use crate::logging::{Level, Log};
use godot::classes::{Area2D, PathFollow2D, Polygon2D};
use godot::global::{maxf, minf};
use godot::obj::WithBaseField;
use godot::prelude::*;

/// A door between two places. The host decides whether it is open (`Ship` asks `something_near`
/// and applies the rules); every peer only animates the state it is given through `apply_state`.
#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Door {
    #[export]
    #[init(val = 3f64)]
    speed: f64,
    /// Keys (node names) of the two places this door joins.
    #[export]
    place_a: GString,
    #[export]
    place_b: GString,
    #[init(node = "DoorPath/DoorPosition")]
    door_position: OnReady<Gd<PathFollow2D>>,
    #[init(node = "DetectionArea")]
    trigger_area: OnReady<Gd<Area2D>>,
    #[init(node = "Passage")]
    passage: OnReady<Gd<Polygon2D>>,
    #[init(node = "DoorPath/DoorPosition/DoorBody/DoorForm")]
    door_form: OnReady<Gd<Polygon2D>>,
    #[init(val = OnReady::manual())]
    log_ref: OnReady<Gd<Log>>,
    opening: bool,
    locked: bool,
    trace: bool,

    base: Base<Node2D>,
}

const PASSAGE_CLEAR: Color = Color::from_rgb(1.0, 1.0, 1.0);
const PASSAGE_TRACE: Color = Color::from_rgb(1.0, 0.55, 0.1);
const FORM_AUTO: Color = Color::from_rgb(0.539, 0.124, 0.164);
const FORM_LOCKED: Color = Color::from_rgb(0.15, 0.2, 0.55);

#[godot_api]
impl INode2D for Door {
    fn physics_process(&mut self, delta: f64) {
        let progress = self.door_position.get_progress_ratio() as f64;

        if self.opening && progress != 1.0 {
            self.door_position.set_progress_ratio(minf(progress + self.speed * delta, 1.0f64) as f32)
        } else if !self.opening && progress != 0.0 {
            self.door_position.set_progress_ratio(maxf(progress - self.speed * delta, 0.0f64) as f32)
        }
    }

    fn ready(&mut self) {
        self.log_ref.init(Log::create(Level::Trace, self.base().get_path()));
    }
}

#[godot_api]
impl Door {
    /// State decided by the host. Shown by every peer: the leaf slides, a locked door turns blue,
    /// a trace tints the passage orange.
    #[func]
    pub fn apply_state(&mut self, open: bool, locked: bool, trace: bool) {
        if self.locked != locked || self.trace != trace || self.opening != open {
            self.log_ref.bind().trace(format!("door state open={open} locked={locked} trace={trace}"));
        }
        self.opening = open;
        self.locked = locked;
        self.trace = trace;
        self.passage.set_color(if trace { PASSAGE_TRACE } else { PASSAGE_CLEAR });
        self.door_form.set_color(if locked { FORM_LOCKED } else { FORM_AUTO });
    }

    #[func]
    pub fn is_open(&self) -> bool {
        self.opening
    }

    #[func]
    pub fn is_locked(&self) -> bool {
        self.locked
    }

    #[func]
    pub fn has_trace(&self) -> bool {
        self.trace
    }
}

impl Door {
    /// Host only: is any body (player or creature) inside the detection area?
    pub fn something_near(&self) -> bool {
        self.trigger_area.has_overlapping_bodies()
    }

    pub fn place_keys(&self) -> (String, String) {
        (self.place_a.to_string(), self.place_b.to_string())
    }
}
