//! How one creature decides what to do. Movement itself belongs to the engine; this only says where
//! to go and whom to chase, working on places, not coordinates.

use super::graph::{PlaceId, ShipGraph};
use super::rng::Rng;
use super::state::{ActorId, ShipState};

#[derive(Debug, Clone, Copy)]
pub struct CreatureParams {
    /// Seconds a creature keeps after a target it cannot see.
    pub give_up_seconds: f32,
    pub idle_min_seconds: f32,
    pub idle_max_seconds: f32,
    /// Seconds a creature must stay within reach of a standing player to bring them down.
    pub attack_seconds: f32,
    /// Whether it hears walking (not sneaking) players through a passable link.
    pub hears_next_door: bool,
}

impl Default for CreatureParams {
    fn default() -> Self {
        CreatureParams {
            give_up_seconds: 12.0,
            idle_min_seconds: 3.0,
            idle_max_seconds: 8.0,
            attack_seconds: 1.0,
            hears_next_door: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Idle { left: f32 },
    Roam { to: PlaceId },
    Investigate { to: PlaceId },
    Hunt { target: i64, unseen_for: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Stay,
    /// Walk to a neighbouring place.
    GoTo(PlaceId),
    /// The target is in the same place: close in on this player.
    Chase(i64),
}

#[derive(Debug, Clone)]
pub struct CreatureBrain {
    mode: Mode,
}

impl Default for CreatureBrain {
    fn default() -> Self {
        Self::new()
    }
}

impl CreatureBrain {
    pub fn new() -> Self {
        CreatureBrain { mode: Mode::Idle { left: 0.0 } }
    }

    pub fn is_hunting(&self) -> bool {
        matches!(self.mode, Mode::Hunt { .. })
    }

    /// Something loud happened in `place`; go and look unless already after someone.
    pub fn alert(&mut self, place: PlaceId) {
        if !self.is_hunting() {
            self.mode = Mode::Investigate { to: place };
        }
    }

    /// A standing player is within arm's reach, whatever place they are counted in (a doorway
    /// belongs to neither room, so two bodies can touch across it): that player is the target now.
    pub fn engage(&mut self, peer: i64) -> Intent {
        self.mode = Mode::Hunt { target: peer, unseen_for: 0.0 };
        Intent::Chase(peer)
    }

    /// One decision. `here` is the place the creature is in now. `nearest` is the standing player
    /// closest to it, when the caller knows distances; without it a new target is picked at random.
    #[allow(clippy::too_many_arguments)]
    pub fn think(
        &mut self,
        dt: f32,
        here: PlaceId,
        nearest: Option<i64>,
        graph: &ShipGraph,
        state: &ShipState,
        rng: &mut Rng,
        params: &CreatureParams,
    ) -> Intent {
        // 1. Anyone standing in the same place is seen, sneaking or not.
        let visible = state.standing_players_in(here);
        if !visible.is_empty() {
            let target = match self.mode {
                Mode::Hunt { target, .. } if visible.contains(&target) => target,
                _ => match nearest {
                    Some(peer) if visible.contains(&peer) => peer,
                    _ => visible[rng.below(visible.len())],
                },
            };
            self.mode = Mode::Hunt { target, unseen_for: 0.0 };
            return Intent::Chase(target);
        }

        // 2. Keep after a target that left the room, for a while.
        if let Mode::Hunt { target, unseen_for } = self.mode {
            let unseen_for = unseen_for + dt;
            let target_place = state.actor(ActorId::Player(target)).filter(|a| !a.down).map(|a| a.place);
            match target_place {
                Some(place) if unseen_for <= params.give_up_seconds => {
                    self.mode = Mode::Hunt { target, unseen_for };
                    return match graph.path(here, place, |l| state.passable(l)) {
                        Some(route) if !route.is_empty() => Intent::GoTo(route[0]),
                        _ => Intent::Stay,
                    };
                }
                _ => self.mode = Mode::Idle { left: 0.0 },
            }
        }

        // 3. Walking next door can be heard.
        if params.hears_next_door {
            for (link, next) in graph.neighbours(here) {
                if !state.passable(link) {
                    continue;
                }
                let loud = state
                    .standing_players_in(next)
                    .into_iter()
                    .any(|p| state.actor(ActorId::Player(p)).is_some_and(|a| a.moving && !a.sneaking));
                if loud {
                    self.mode = Mode::Investigate { to: next };
                    break;
                }
            }
        }

        match self.mode {
            Mode::Investigate { to } | Mode::Roam { to } if to == here => {
                self.mode = Mode::Idle { left: rng.between(params.idle_min_seconds, params.idle_max_seconds) };
                Intent::Stay
            }
            Mode::Investigate { to } | Mode::Roam { to } => match graph.path(here, to, |l| state.passable(l)) {
                Some(route) if !route.is_empty() => Intent::GoTo(route[0]),
                _ => {
                    self.mode = Mode::Idle { left: rng.between(params.idle_min_seconds, params.idle_max_seconds) };
                    Intent::Stay
                }
            },
            Mode::Idle { left } => {
                let left = left - dt;
                if left > 0.0 {
                    self.mode = Mode::Idle { left };
                    return Intent::Stay;
                }
                let exits: Vec<PlaceId> =
                    graph.neighbours(here).into_iter().filter(|(l, _)| state.passable(*l)).map(|(_, p)| p).collect();
                match rng.pick(&exits) {
                    Some(&to) => {
                        self.mode = Mode::Roam { to };
                        Intent::GoTo(to)
                    }
                    None => {
                        self.mode = Mode::Idle { left: params.idle_min_seconds };
                        Intent::Stay
                    }
                }
            }
            Mode::Hunt { .. } => Intent::Stay,
        }
    }
}

/// Time a creature has spent within reach of one target; reaching `attack_seconds` is a hit.
#[derive(Debug, Clone, Copy, Default)]
pub struct AttackTimer {
    held: f32,
    target: Option<i64>,
}

impl AttackTimer {
    /// Advance by `dt` with the player currently in reach, if any. Returns true once, when the hit
    /// lands; leaving reach or turning to another player starts over.
    pub fn advance(&mut self, dt: f32, in_reach: Option<i64>, params: &CreatureParams) -> bool {
        if in_reach != self.target {
            self.held = 0.0;
            self.target = in_reach;
        }
        if in_reach.is_none() {
            return false;
        }
        self.held += dt;
        if self.held >= params.attack_seconds {
            self.held = 0.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::fixtures;

    fn setup() -> (ShipGraph, ShipState, Rng, CreatureParams) {
        let g = fixtures::courier();
        let s = ShipState::new(&g);
        (g, s, Rng::new(4), CreatureParams::default())
    }

    #[test]
    fn a_player_within_reach_is_attacked_across_a_doorway() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        let mut rng = Rng::new(3);
        let p = CreatureParams::default();
        let cabin = g.place_by_key("Cabin").unwrap();
        let control = g.place_by_key("Control").unwrap();
        s.enter(ActorId::Player(7), control);
        let mut brain = CreatureBrain::new();
        // in different places the player is not seen...
        assert!(!matches!(brain.think(0.1, cabin, None, &g, &s, &mut rng, &p), Intent::Chase(_)));
        // ...but touching is enough, and the hunt goes on from there
        assert_eq!(brain.engage(7), Intent::Chase(7));
        assert_eq!(brain.think(0.1, cabin, None, &g, &s, &mut rng, &p), Intent::GoTo(control));
    }

    #[test]
    fn chases_a_player_in_the_same_place_even_when_sneaking() {
        let (g, mut s, mut rng, p) = setup();
        let storage = g.place_by_key("Storage").unwrap();
        s.enter(ActorId::Player(5), storage);
        s.set_sneaking(ActorId::Player(5), true);
        let mut brain = CreatureBrain::new();
        assert_eq!(brain.think(0.1, storage, None, &g, &s, &mut rng, &p), Intent::Chase(5));
        assert!(brain.is_hunting());
    }

    #[test]
    fn follows_a_fleeing_target_then_gives_up() {
        let (g, mut s, mut rng, p) = setup();
        let storage = g.place_by_key("Storage").unwrap();
        let armory = g.place_by_key("Armory").unwrap();
        let player = ActorId::Player(5);
        s.enter(player, storage);
        s.set_sneaking(player, true);
        let mut brain = CreatureBrain::new();
        brain.think(0.1, storage, None, &g, &s, &mut rng, &p);
        s.enter(player, armory);
        assert_eq!(brain.think(1.0, storage, None, &g, &s, &mut rng, &p), Intent::GoTo(armory));
        // the door between them gets locked: it cannot follow and eventually stops hunting
        s.toggle_lock(g.link_between(storage, armory).unwrap());
        assert_eq!(brain.think(1.0, storage, None, &g, &s, &mut rng, &p), Intent::Stay);
        brain.think(p.give_up_seconds, storage, None, &g, &s, &mut rng, &p);
        assert!(!brain.is_hunting());
    }

    #[test]
    fn ignores_downed_players() {
        let (g, mut s, mut rng, p) = setup();
        let storage = g.place_by_key("Storage").unwrap();
        s.enter(ActorId::Player(5), storage);
        s.set_down(ActorId::Player(5), true);
        let mut brain = CreatureBrain::new();
        assert_ne!(brain.think(0.1, storage, None, &g, &s, &mut rng, &p), Intent::Chase(5));
        assert!(!brain.is_hunting());
    }

    #[test]
    fn hears_walking_next_door_but_not_sneaking_or_standing() {
        let (g, mut s, mut rng, p) = setup();
        let storage = g.place_by_key("Storage").unwrap();
        let armory = g.place_by_key("Armory").unwrap();
        s.enter(ActorId::Player(5), armory);
        let mut still = CreatureBrain::new();
        still.mode = Mode::Idle { left: 100.0 };
        assert_eq!(still.think(0.1, storage, None, &g, &s, &mut rng, &p), Intent::Stay, "standing still is silent");
        s.set_moving(ActorId::Player(5), true);
        let mut brain = CreatureBrain::new();
        assert_eq!(brain.think(0.1, storage, None, &g, &s, &mut rng, &p), Intent::GoTo(armory));

        s.set_sneaking(ActorId::Player(5), true);
        let mut quiet = CreatureBrain::new();
        quiet.mode = Mode::Idle { left: 100.0 };
        assert_eq!(quiet.think(0.1, storage, None, &g, &s, &mut rng, &p), Intent::Stay);
    }

    #[test]
    fn roams_through_passable_links_only() {
        let (g, mut s, mut rng, p) = setup();
        let cabin = g.place_by_key("Cabin").unwrap();
        let control = g.place_by_key("Control").unwrap();
        let mut brain = CreatureBrain::new();
        assert_eq!(brain.think(0.1, cabin, None, &g, &s, &mut rng, &p), Intent::GoTo(control));
        s.toggle_lock(g.link_between(cabin, control).unwrap());
        let mut shut_in = CreatureBrain::new();
        assert_eq!(shut_in.think(0.1, cabin, None, &g, &s, &mut rng, &p), Intent::Stay);
    }

    #[test]
    fn alert_sends_it_to_investigate_unless_hunting() {
        let (g, mut s, mut rng, p) = setup();
        let cabin = g.place_by_key("Cabin").unwrap();
        let control = g.place_by_key("Control").unwrap();
        let storage = g.place_by_key("Storage").unwrap();
        let mut brain = CreatureBrain::new();
        brain.alert(storage);
        assert_eq!(brain.think(0.1, cabin, None, &g, &s, &mut rng, &p), Intent::GoTo(control));
        assert_eq!(brain.think(0.1, control, None, &g, &s, &mut rng, &p), Intent::GoTo(storage));
        assert_eq!(brain.think(0.1, storage, None, &g, &s, &mut rng, &p), Intent::Stay);

        s.enter(ActorId::Player(2), storage);
        brain.think(0.1, storage, None, &g, &s, &mut rng, &p);
        brain.alert(cabin);
        assert!(brain.is_hunting());
    }

    #[test]
    fn prefers_the_nearest_visible_player() {
        let (g, mut s, mut rng, p) = setup();
        let storage = g.place_by_key("Storage").unwrap();
        s.enter(ActorId::Player(1), storage);
        s.enter(ActorId::Player(9), storage);
        let mut brain = CreatureBrain::new();
        assert_eq!(brain.think(0.1, storage, Some(9), &g, &s, &mut rng, &p), Intent::Chase(9));
        // it sticks with its target even when another comes closer
        assert_eq!(brain.think(0.1, storage, Some(1), &g, &s, &mut rng, &p), Intent::Chase(9));
        // a "nearest" that is not in the room is ignored
        let mut other = CreatureBrain::new();
        assert!(matches!(other.think(0.1, storage, Some(77), &g, &s, &mut rng, &p), Intent::Chase(1 | 9)));
    }

    #[test]
    fn attack_needs_uninterrupted_time_in_reach() {
        let p = CreatureParams { attack_seconds: 1.0, ..CreatureParams::default() };
        let mut t = AttackTimer::default();
        assert!(!t.advance(0.6, Some(1), &p));
        assert!(!t.advance(0.1, None, &p), "leaving reach resets");
        assert!(!t.advance(0.6, Some(1), &p));
        assert!(!t.advance(0.3, Some(2), &p), "another target starts over");
        assert!(!t.advance(0.6, Some(2), &p));
        assert!(t.advance(0.2, Some(2), &p));
        assert!(!t.advance(0.1, Some(2), &p), "timer restarts after a hit");
    }
}
