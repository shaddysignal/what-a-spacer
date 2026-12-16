//! What changes during a session: doors, traces, who is where, who is down.
//! Owned by the host; clients only ever see what the host sends them.

use super::graph::{LinkId, PlaceId, ShipGraph};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ActorId {
    /// Multiplayer peer id of the owning player.
    Player(i64),
    Creature(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorMode {
    /// Opens for anything that comes near (the ship treats all movement as legitimate).
    Auto,
    /// Held shut from the door console.
    Locked,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkState {
    pub mode: DoorMode,
    pub open: bool,
    /// Seconds until the trace on this link fades; 0 means no trace.
    pub trace_left: f32,
    /// Seconds an automatic door still stays open after the last body was near it.
    pub hold_left: f32,
}

impl LinkState {
    /// An automatic door closes this long after nothing is near it any more. Without it a body
    /// at the very edge of the sensor makes the door flap every frame.
    pub const HOLD_SECONDS: f32 = 0.4;

    const OPEN: u8 = 1;
    const LOCKED: u8 = 2;
    const TRACE: u8 = 4;

    pub fn passable(&self) -> bool {
        self.mode != DoorMode::Locked
    }

    pub fn has_trace(&self) -> bool {
        self.trace_left > 0.0
    }

    /// One byte for the network: what every peer may know about a link.
    pub fn encode(&self) -> u8 {
        (if self.open { Self::OPEN } else { 0 })
            | (if self.mode == DoorMode::Locked { Self::LOCKED } else { 0 })
            | (if self.has_trace() { Self::TRACE } else { 0 })
    }

    /// `(open, locked, trace)` from [`LinkState::encode`].
    pub fn decode(byte: u8) -> (bool, bool, bool) {
        (byte & Self::OPEN != 0, byte & Self::LOCKED != 0, byte & Self::TRACE != 0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorState {
    pub place: PlaceId,
    pub down: bool,
    pub sneaking: bool,
    /// Walking right now (as opposed to standing still). Only movement can be heard next door.
    pub moving: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    /// Players are joining and still asleep in their pods.
    Lobby,
    Play,
    /// Every player is down.
    Lost,
}

impl Session {
    pub fn code(self) -> i32 {
        match self {
            Session::Lobby => 0,
            Session::Play => 1,
            Session::Lost => 2,
        }
    }

    pub fn from_code(code: i32) -> Session {
        match code {
            1 => Session::Play,
            2 => Session::Lost,
            _ => Session::Lobby,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShipState {
    pub session: Session,
    links: Vec<LinkState>,
    /// Seconds during which a place makes no new noise checks (after an arrival there).
    grace: Vec<f32>,
    actors: BTreeMap<ActorId, ActorState>,
}

impl ShipState {
    pub fn new(graph: &ShipGraph) -> Self {
        ShipState {
            session: Session::Lobby,
            links: vec![LinkState { mode: DoorMode::Auto, open: false, trace_left: 0.0, hold_left: 0.0 }; graph.links().len()],
            grace: vec![0.0; graph.places().len()],
            actors: BTreeMap::new(),
        }
    }

    pub fn links(&self) -> &[LinkState] {
        &self.links
    }

    pub fn link(&self, id: LinkId) -> Option<&LinkState> {
        self.links.get(id)
    }

    pub fn passable(&self, id: LinkId) -> bool {
        self.links.get(id).is_some_and(|l| l.passable())
    }

    pub fn encode_links(&self) -> Vec<u8> {
        self.links.iter().map(LinkState::encode).collect()
    }

    /// Server-side automatic door: open while something is near and for a moment after, unless
    /// locked. Called every step with the step length in seconds. True when it opened or closed.
    pub fn set_door_presence(&mut self, id: LinkId, something_near: bool, dt: f32) -> bool {
        let Some(link) = self.links.get_mut(id) else { return false };
        link.hold_left = if something_near { LinkState::HOLD_SECONDS } else { (link.hold_left - dt).max(0.0) };
        let open = link.hold_left > 0.0 && link.mode == DoorMode::Auto;
        let changed = link.open != open;
        link.open = open;
        changed
    }

    /// Door console: lock or release a door. Returns the new mode.
    pub fn toggle_lock(&mut self, id: LinkId) -> Option<DoorMode> {
        let link = self.links.get_mut(id)?;
        link.mode = match link.mode {
            DoorMode::Auto => DoorMode::Locked,
            DoorMode::Locked => DoorMode::Auto,
        };
        if link.mode == DoorMode::Locked {
            link.open = false;
        }
        Some(link.mode)
    }

    pub fn set_trace(&mut self, id: LinkId, seconds: f32) {
        if let Some(link) = self.links.get_mut(id) {
            link.trace_left = seconds.max(0.0);
        }
    }

    pub fn grace_left(&self, place: PlaceId) -> f32 {
        self.grace.get(place).copied().unwrap_or(0.0)
    }

    pub fn set_grace(&mut self, place: PlaceId, seconds: f32) {
        if let Some(g) = self.grace.get_mut(place) {
            *g = seconds.max(0.0);
        }
    }

    /// Advances trace and grace timers. True when a trace faded (peers need to be told).
    pub fn tick(&mut self, dt: f32) -> bool {
        let mut faded = false;
        for link in &mut self.links {
            if link.trace_left > 0.0 {
                link.trace_left = (link.trace_left - dt).max(0.0);
                faded |= link.trace_left == 0.0;
            }
        }
        for g in &mut self.grace {
            *g = (*g - dt).max(0.0);
        }
        faded
    }

    /// Records where an actor is. True when that is a new actor or a different place.
    pub fn enter(&mut self, id: ActorId, place: PlaceId) -> bool {
        match self.actors.get_mut(&id) {
            Some(actor) if actor.place == place => false,
            Some(actor) => {
                actor.place = place;
                true
            }
            None => {
                self.actors.insert(id, ActorState { place, down: false, sneaking: false, moving: false });
                true
            }
        }
    }

    pub fn remove(&mut self, id: ActorId) {
        self.actors.remove(&id);
    }

    pub fn actor(&self, id: ActorId) -> Option<&ActorState> {
        self.actors.get(&id)
    }

    pub fn place_of(&self, id: ActorId) -> Option<PlaceId> {
        self.actors.get(&id).map(|a| a.place)
    }

    pub fn is_down(&self, id: ActorId) -> bool {
        self.actors.get(&id).is_some_and(|a| a.down)
    }

    /// True when the value changed.
    pub fn set_down(&mut self, id: ActorId, down: bool) -> bool {
        match self.actors.get_mut(&id) {
            Some(actor) if actor.down != down => {
                actor.down = down;
                true
            }
            _ => false,
        }
    }

    pub fn set_sneaking(&mut self, id: ActorId, sneaking: bool) {
        if let Some(actor) = self.actors.get_mut(&id) {
            actor.sneaking = sneaking;
        }
    }

    pub fn set_moving(&mut self, id: ActorId, moving: bool) {
        if let Some(actor) = self.actors.get_mut(&id) {
            actor.moving = moving;
        }
    }

    /// Peer ids of players, in id order.
    pub fn players(&self) -> Vec<i64> {
        self.actors.keys().filter_map(|id| if let ActorId::Player(p) = id { Some(*p) } else { None }).collect()
    }

    /// Players on their feet in `place`, in id order.
    pub fn standing_players_in(&self, place: PlaceId) -> Vec<i64> {
        self.actors
            .iter()
            .filter_map(|(id, a)| match id {
                ActorId::Player(p) if a.place == place && !a.down => Some(*p),
                _ => None,
            })
            .collect()
    }

    pub fn creatures_in(&self, place: PlaceId) -> usize {
        self.actors.iter().filter(|(id, a)| matches!(id, ActorId::Creature(_)) && a.place == place).count()
    }

    pub fn creature_count(&self) -> usize {
        self.actors.keys().filter(|id| matches!(id, ActorId::Creature(_))).count()
    }

    /// True when there is at least one player and none is standing.
    pub fn all_players_down(&self) -> bool {
        let mut any = false;
        for (id, a) in &self.actors {
            if matches!(id, ActorId::Player(_)) {
                any = true;
                if !a.down {
                    return false;
                }
            }
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::fixtures;

    #[test]
    fn link_byte_round_trips() {
        let l = LinkState { mode: DoorMode::Locked, open: false, trace_left: 3.0, hold_left: 0.0 };
        assert_eq!(LinkState::decode(l.encode()), (false, true, true));
        let l = LinkState { mode: DoorMode::Auto, open: true, trace_left: 0.0, hold_left: 0.0 };
        assert_eq!(LinkState::decode(l.encode()), (true, false, false));
    }

    #[test]
    fn auto_door_follows_presence_and_lock_holds_it_shut() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        assert!(s.set_door_presence(0, true, 0.1));
        assert!(!s.set_door_presence(0, true, 0.1), "no change reported twice");
        assert!(s.link(0).unwrap().open);
        assert_eq!(s.toggle_lock(0), Some(DoorMode::Locked));
        assert!(!s.link(0).unwrap().open, "locking shuts the door");
        assert!(!s.set_door_presence(0, true, 0.1), "locked door ignores presence");
        assert!(!s.passable(0));
        assert_eq!(s.toggle_lock(0), Some(DoorMode::Auto));
        assert!(s.set_door_presence(0, true, 0.1));
        assert_eq!(s.toggle_lock(99), None);
    }

    #[test]
    fn auto_door_stays_open_for_a_moment_after_the_last_body() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        assert!(s.set_door_presence(0, true, 0.1));
        // a body flickering in and out of the sensor does not flap the door
        for _ in 0..5 {
            assert!(!s.set_door_presence(0, false, 0.016));
            assert!(!s.set_door_presence(0, true, 0.016));
        }
        // nothing near any more: still open within the hold, shut after it
        assert!(!s.set_door_presence(0, false, LinkState::HOLD_SECONDS * 0.5));
        assert!(s.link(0).unwrap().open);
        assert!(s.set_door_presence(0, false, LinkState::HOLD_SECONDS));
        assert!(!s.link(0).unwrap().open);
    }

    #[test]
    fn traces_fade() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        s.set_trace(2, 1.0);
        assert!(s.link(2).unwrap().has_trace());
        assert!(!s.tick(0.5));
        assert!(s.tick(0.6), "reports the moment it fades");
        assert!(!s.link(2).unwrap().has_trace());
        assert!(!s.tick(1.0));
    }

    #[test]
    fn actors_enter_and_go_down() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        let (a, b) = (ActorId::Player(1), ActorId::Player(7));
        assert!(s.enter(a, 0));
        assert!(!s.enter(a, 0));
        assert!(s.enter(a, 1));
        assert!(s.enter(b, 1));
        assert!(s.enter(ActorId::Creature(0), 1));
        assert_eq!(s.standing_players_in(1), vec![1, 7]);
        assert_eq!(s.creatures_in(1), 1);
        assert!(!s.all_players_down());
        assert!(s.set_down(a, true));
        assert!(!s.set_down(a, true));
        assert_eq!(s.standing_players_in(1), vec![7]);
        s.set_down(b, true);
        assert!(s.all_players_down());
        s.remove(a);
        s.remove(b);
        assert!(!s.all_players_down(), "no players is not a loss");
    }

    #[test]
    fn session_codes_round_trip() {
        for s in [Session::Lobby, Session::Play, Session::Lost] {
            assert_eq!(Session::from_code(s.code()), s);
        }
    }
}
