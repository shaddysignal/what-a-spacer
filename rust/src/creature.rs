use godot::classes::{CharacterBody2D, ICharacterBody2D, NavigationAgent2D};
use godot::obj::WithBaseField;
use godot::prelude::*;

/// Body of a creature. It only walks where the host's `Ship` tells it to; the decisions are in
/// `rules::creature`. Position reaches the other peers through the scene's synchronizer.
#[derive(GodotClass)]
#[class(init, base=CharacterBody2D)]
pub struct Creature {
    #[export]
    #[init(val = 95f32)]
    speed: f32,
    #[init(node = "NavigationAgent")]
    navigation_agent: OnReady<Gd<NavigationAgent2D>>,
    moving: bool,

    base: Base<CharacterBody2D>,
}

#[godot_api]
impl ICharacterBody2D for Creature {
    fn ready(&mut self) {
        self.navigation_agent.set_path_desired_distance(4.0);
        self.navigation_agent.set_target_desired_distance(6.0);
    }

    fn physics_process(&mut self, _delta: f64) {
        if !self.moving || !self.base().is_multiplayer_authority() || self.navigation_agent.is_navigation_finished() {
            return;
        }
        let here = self.base().get_global_position();
        let next = self.navigation_agent.get_next_path_position();
        let step = next - here;
        if step.length_squared() < 0.0001 {
            return; // already on the next path point; direction_to() panics on equal vectors
        }
        let velocity = self.speed * step.normalized();
        self.base_mut().set_velocity(velocity);
        self.base_mut().move_and_slide();
    }
}

impl Creature {
    pub fn go_to(&mut self, target: Vector2) {
        self.moving = true;
        if self.navigation_agent.get_target_position().distance_to(target) > 2.0 {
            self.navigation_agent.set_target_position(target);
        }
    }

    pub fn stop(&mut self) {
        self.moving = false;
    }
}
