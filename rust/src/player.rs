use crate::logging::Level;
use crate::logging::Log;
use godot::classes::{Camera2D, CharacterBody2D, ICharacterBody2D, Input, InputEvent, InputEventMouseButton, NavigationAgent2D, Sprite2D};
use godot::obj::{OnReady, WithBaseField};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base=CharacterBody2D)]
pub struct Player {
    #[export]
    #[init(val = 25f32)]
    speed: f32,
    /// Speed while the `sneak` action is held: slower, and much quieter for the noise rules.
    #[export]
    #[init(val = 50f32)]
    sneak_speed: f32,
    #[init(node = "NavigationAgent")]
    navigation_agent: OnReady<Gd<NavigationAgent2D>>,
    #[init(node = "Camera2D")]
    camera: OnReady<Gd<Camera2D>>,
    #[init(node = "Sprite2D")]
    sprite: OnReady<Gd<Sprite2D>>,
    #[init(val = OnReady::manual())]
    log_ref: OnReady<Gd<Log>>,

    /// Set by `Ship` on every peer: the session is running, so the character may move.
    awake: bool,
    /// Set by `Ship` on every peer from what the host decided.
    down: bool,
    /// Peer id of the player carrying this (downed) one; 0 for nobody.
    carrier: i64,
    sneaking: bool,
    /// Collision layers of a standing character, kept while a downed one has none.
    solid_layers: u32,

    base: Base<CharacterBody2D>,
}

#[godot_api]
impl ICharacterBody2D for Player {
    fn physics_process(&mut self, _delta: f64) {
        if !self.base().is_multiplayer_authority() {
            return;
        }
        if self.down {
            self.follow_carrier();
            return;
        }
        self.update_sneak();
        if !self.awake || self.navigation_agent.is_navigation_finished() {
            return;
        }

        let current_agent_position = self.base().get_global_position();
        let next_path_position = self.navigation_agent.get_next_path_position();
        let step = next_path_position - current_agent_position;
        if step.length_squared() < 0.0001 {
            return; // already on the next path point; direction_to() panics on equal vectors
        }
        let speed = if self.sneaking { self.sneak_speed } else { self.speed };
        let new_velocity = speed * step.normalized();

        self.base_mut().set_velocity(new_velocity);

        self.base_mut().move_and_slide();
    }

    fn enter_tree(&mut self) {
        Log::global_info(Level::Trace, "ENTER_TREE: player enter tree".to_string());
    }

    fn exit_tree(&mut self) {
        Log::global_info(Level::Trace, "EXIT_TREE: player exit tree".to_string());
    }

    fn ready(&mut self) {
        self.log_ref.init(Log::create(Level::Trace, self.base().get_path()));

        self.solid_layers = self.base().get_collision_layer();
        self.navigation_agent.set_path_desired_distance(4.0f32);
        self.navigation_agent.set_target_desired_distance(4.0f32);

        // A player can spawn after the ship already told everyone the session state and who is down.
        let peer = self.base().get_multiplayer_authority();
        if let Some(mut ship) = self.ship() {
            ship.call_deferred("refresh_player", &[peer.to_variant()]);
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if event.is_action_pressed("ui_mouse") && self.base().is_multiplayer_authority() && self.awake && !self.down {
            // Where the click itself happened, not where the pointer is by now.
            let Ok(click) = event.try_cast::<InputEventMouseButton>() else { return };
            let to_world = self.base().get_canvas_transform().affine_inverse();
            self.set_movement_target(to_world * click.get_position());
        }
    }
}

#[godot_api]
impl Player {
    #[func]
    pub fn set_movement_target(&mut self, movement_target: Vector2) {
        self.navigation_agent.set_target_position(movement_target);
    }

    #[func]
    pub fn camera_setup(&mut self) {
        self.camera.set_enabled(true);
        self.camera.make_current();
    }

    /// Called by `Ship` on every peer.
    #[func]
    pub fn set_awake(&mut self, awake: bool) {
        if awake != self.awake {
            // nothing ordered while asleep (or before a stop) carries over
            let here = self.base().get_global_position();
            self.navigation_agent.set_target_position(here);
        }
        self.awake = awake;
    }

    /// Called by `Ship` on every peer with what the host decided.
    #[func]
    pub fn set_status(&mut self, down: bool, carrier: i64) {
        if down && !self.down {
            let here = self.base().get_global_position();
            self.navigation_agent.set_target_position(here);
        }
        self.down = down;
        self.carrier = carrier;
        // A body on the floor is not an obstacle: it must not block a corridor, hold a door open
        // or stand in the way of the one who carries it.
        let layers = if down { 0 } else { self.solid_layers };
        self.base_mut().set_collision_layer(layers);
        let colour = if down { Color::from_rgb(0.35, 0.35, 0.4) } else { Color::from_rgb(1.0, 1.0, 1.0) };
        self.sprite.set_modulate(colour);
        self.sprite.set_rotation(if down { std::f32::consts::FRAC_PI_2 } else { 0.0 });
    }

    /// Move the character somewhere at once (the owner's peer applies it; movement is owner-driven).
    #[func]
    pub fn place_at(&mut self, position: Vector2) {
        self.base_mut().set_global_position(position);
        self.navigation_agent.set_target_position(position);
    }

    #[func]
    pub fn is_down(&self) -> bool {
        self.down
    }

    #[func]
    pub fn is_awake(&self) -> bool {
        self.awake
    }

    #[func]
    pub fn is_sneaking(&self) -> bool {
        self.sneaking
    }

    #[func]
    pub fn get_carrier(&self) -> i64 {
        self.carrier
    }

    fn ship(&self) -> Option<Gd<Node>> {
        self.base().get_tree().get_first_node_in_group("ship")
    }

    /// A downed character is moved by its own peer to stay with whoever carries it.
    fn follow_carrier(&mut self) {
        if self.carrier == 0 {
            return;
        }
        let players = self.base().get_tree().get_nodes_in_group("players");
        for node in players.iter_shared() {
            if node.get_multiplayer_authority() as i64 == self.carrier {
                if let Ok(carrier) = node.try_cast::<Node2D>() {
                    let target = carrier.get_global_position() + Vector2::new(0.0, 10.0);
                    self.base_mut().set_global_position(target);
                }
                return;
            }
        }
    }

    fn update_sneak(&mut self) {
        let sneaking = Input::singleton().is_action_pressed("sneak");
        if sneaking == self.sneaking {
            return;
        }
        self.sneaking = sneaking;
        if let Some(mut ship) = self.ship() {
            ship.rpc_id(1, "report_sneak", &[sneaking.to_variant()]);
        }
    }
}
