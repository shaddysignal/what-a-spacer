use crate::creature::Creature;
use crate::door::Door;
use crate::logging::{Level, Log};
use crate::player::Player;
use crate::room::Room;
use crate::rules::creature::{AttackTimer, CreatureBrain, CreatureParams, Intent};
use crate::rules::graph::{LinkKind, PlaceId, ShipGraph};
use crate::rules::noise::{entry_makes_noise, noise_check, NoiseOutcome, NoiseParams};
use crate::rules::rng::Rng;
use crate::rules::state::{ActorId, LinkState, Session, ShipState};
use godot::classes::{Node, PackedScene, Time};
use godot::prelude::*;
use std::collections::BTreeMap;

struct CreatureSlot {
    id: u32,
    node: Gd<Creature>,
    brain: CreatureBrain,
    attack: AttackTimer,
    place: PlaceId,
}

/// The ship's rules, bound to the scene. One per ship scene, in group `ship`.
///
/// On the host it owns the truth (`rules::ShipState`), runs doors, noise and the creatures, and
/// validates every player request. On the other peers it only holds what the host sent: door
/// states, the session state, who is down, and the peer's own place.
///
/// Authority: the host (peer 1). Replication: reliable RPCs from the host (`sync_*`), a snapshot
/// to each peer when it connects; creature bodies through `MultiplayerSpawner`/`Synchronizer`.
#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct Ship {
    /// Template id, as published in the lobby data.
    #[export]
    template_id: GString,
    /// Parent of the `Room` nodes.
    #[export]
    places_root: NodePath,
    /// Parent of the `Door` nodes.
    #[export]
    doors_root: NodePath,
    /// Where creature bodies are added (the spawn path of the creature spawner).
    #[export]
    creatures_root: NodePath,
    #[export]
    creature_scene: Option<Gd<PackedScene>>,
    #[export]
    #[init(val = 4)]
    max_creatures: i32,
    /// How close a player must be to a console, a pod or a body to use it.
    #[export]
    #[init(val = 60.0)]
    interact_range: f32,
    #[export]
    #[init(val = 22.0)]
    attack_reach: f32,
    /// Seed of the session's random source; 0 takes one from the clock. Logged at start.
    #[export]
    seed: i64,

    graph: ShipGraph,
    #[init(val = ShipState::new(&ShipGraph::new()))]
    state: ShipState,
    #[init(val = Rng::new(0))]
    rng: Rng,
    noise: NoiseParams,
    creature_params: CreatureParams,
    doors: Vec<Gd<Door>>,
    centres: Vec<Vector2>,
    creatures: Vec<CreatureSlot>,
    next_creature: u32,

    // What every peer knows.
    session: i32,
    link_bytes: Vec<u8>,
    /// peer -> (down, carrier peer or 0)
    statuses: BTreeMap<i64, (bool, i64)>,
    /// Host only: where each player was on the previous physics frame, to tell walking from standing.
    last_positions: BTreeMap<i64, Vector2>,
    #[init(val = -1)]
    my_place: i32,
    active: bool,
    server: bool,

    #[init(val = OnReady::manual())]
    log_ref: OnReady<Gd<Log>>,
    base: Base<Node>,
}

#[godot_api]
impl INode for Ship {
    fn ready(&mut self) {
        self.log_ref.init(Log::create(Level::Trace, self.base().get_path()));
        self.base_mut().add_to_group("ship");
        self.build_graph();
    }

    fn physics_process(&mut self, delta: f64) {
        if !self.active || !self.server {
            return;
        }
        let dt = delta as f32;
        let playing = self.state.session == Session::Play;
        let mut links_dirty = false;

        links_dirty |= self.track_players(playing);

        for (i, door) in self.doors.iter().enumerate() {
            links_dirty |= self.state.set_door_presence(i, door.bind().something_near(), dt);
        }

        if playing {
            links_dirty |= self.state.tick(dt);
            self.run_creatures(dt);
        }

        if links_dirty {
            self.push_links();
        }
    }
}

#[godot_api]
impl Ship {
    #[signal]
    fn session_changed(code: i32);
    #[signal]
    fn place_changed(place: i32);
    #[signal]
    fn links_changed();
    #[signal]
    fn actor_changed(peer: i64);
    #[signal]
    fn notice(text: GString);

    /// Called by the ship scene once the multiplayer peer is attached and the scene is current.
    #[func]
    fn begin(&mut self) {
        let Some(mut mp) = self.base().get_multiplayer() else {
            self.log_ref.bind().error("no multiplayer api".to_string());
            return;
        };
        self.server = mp.is_server();
        self.active = true;
        if self.server {
            let seed = if self.seed != 0 { self.seed as u64 } else { Time::singleton().get_ticks_usec() ^ 0x5EED };
            self.rng = Rng::new(seed);
            self.log_ref.bind().info(format!(
                "ship '{}' hosting: {} places, {} links, seed {seed}",
                self.template_id,
                self.graph.places().len(),
                self.graph.links().len()
            ));
            mp.connect("peer_connected", &self.base().callable("on_peer_connected"));
            mp.connect("peer_disconnected", &self.base().callable("on_peer_disconnected"));
        }
        let code = self.session;
        self.apply_session(code);
    }

    // ---- host -> peers -------------------------------------------------------------------

    #[rpc(authority, reliable)]
    fn sync_links(&mut self, bytes: PackedByteArray) {
        self.apply_links(bytes.to_vec());
    }

    #[rpc(authority, reliable)]
    fn sync_session(&mut self, code: i32) {
        self.apply_session(code);
    }

    /// Sent to one peer only: the place its own character is in.
    #[rpc(authority, reliable)]
    fn sync_place(&mut self, place: i32) {
        self.apply_place(place);
    }

    #[rpc(authority, reliable)]
    fn sync_actor(&mut self, peer: i64, down: bool, carrier: i64) {
        self.apply_actor(peer, down, carrier);
    }

    /// A player left: forget what was known about them (a body being carried, for instance).
    #[rpc(authority, reliable)]
    fn sync_actor_gone(&mut self, peer: i64) {
        self.apply_actor_gone(peer);
    }

    /// Sent to one peer only: put your character here (its movement is owner-driven).
    #[rpc(authority, reliable)]
    fn sync_position(&mut self, position: Vector2) {
        self.apply_position(position);
    }

    /// Sent to one peer only: a line for the HUD.
    #[rpc(authority, reliable)]
    fn sync_notice(&mut self, text: GString) {
        self.base_mut().emit_signal("notice", &[text.to_variant()]);
    }

    // ---- peers -> host -------------------------------------------------------------------

    /// The single entry point for "a player does something to something".
    /// Actions: `lock` (target: a door console, arg: link index), `carry` (arg: peer id of a downed
    /// player), `drop`, `revive` (target: a pod, while carrying). The host checks who asks, that
    /// they are standing, and that they are close enough.
    #[rpc(any_peer, reliable, call_local)]
    fn request_interact(&mut self, target: NodePath, action: GString, arg: i64) {
        if !self.server || self.state.session != Session::Play {
            return;
        }
        let peer = self.sender();
        let id = ActorId::Player(peer);
        if self.state.actor(id).is_none() || self.state.is_down(id) {
            return;
        }
        let Some(here) = self.player_position(peer) else { return };
        let action = action.to_string();
        let ok = match action.as_str() {
            "lock" => self.near_node(&target, "door_consoles", here).is_some() && self.do_lock(arg),
            "carry" => self.do_carry(peer, arg, here),
            "drop" => self.do_drop(peer),
            "revive" => match self.near_node(&target, "life_support", here) {
                Some(pod) => self.do_revive(peer, pod),
                None => false,
            },
            _ => false,
        };
        self.log_ref.bind().trace(format!("interact {action} arg={arg} by peer {peer}: {}", if ok { "done" } else { "refused" }));
    }

    #[rpc(any_peer, reliable, call_local)]
    fn report_sneak(&mut self, sneaking: bool) {
        if self.server {
            let peer = self.sender();
            self.state.set_sneaking(ActorId::Player(peer), sneaking);
        }
    }

    /// Host only: wake the crew. The lobby stops taking players (the scene script closes it).
    #[func]
    fn start_session(&mut self) {
        if self.active && self.server && self.state.session == Session::Lobby {
            self.set_session(Session::Play);
        }
    }

    #[func]
    fn on_peer_connected(&mut self, peer: i64) {
        if !self.server {
            return;
        }
        let bytes = PackedByteArray::from(self.link_bytes.as_slice());
        self.base_mut().rpc_id(peer, "sync_links", &[bytes.to_variant()]);
        let code = self.session;
        self.base_mut().rpc_id(peer, "sync_session", &[code.to_variant()]);
        for (who, (down, carrier)) in self.statuses.clone() {
            self.base_mut().rpc_id(peer, "sync_actor", &[who.to_variant(), down.to_variant(), carrier.to_variant()]);
        }
    }

    #[func]
    fn on_peer_disconnected(&mut self, peer: i64) {
        if !self.server {
            return;
        }
        if let Some(carried) = self.carried_by(peer) {
            self.statuses.insert(carried, (true, 0));
            self.push_actor(carried);
        }
        self.state.remove(ActorId::Player(peer));
        self.last_positions.remove(&peer);
        self.apply_actor_gone(peer);
        self.base_mut().rpc("sync_actor_gone", &[peer.to_variant()]);
        if self.state.session == Session::Play && self.state.all_players_down() {
            self.set_session(Session::Lost);
        }
    }

    /// A player node appeared: give it the session state and its status.
    #[func]
    fn refresh_player(&mut self, peer: i64) {
        let Some(mut player) = self.player_node(peer) else { return };
        let awake = self.session == Session::Play.code();
        let (down, carrier) = self.statuses.get(&peer).copied().unwrap_or((false, 0));
        let mut p = player.bind_mut();
        p.set_awake(awake);
        p.set_status(down, carrier);
    }

    // ---- what the HUD and tests read ------------------------------------------------------

    #[func]
    fn get_session(&self) -> i32 {
        self.session
    }

    #[func]
    fn is_host(&self) -> bool {
        self.active && self.server
    }

    #[func]
    fn my_place(&self) -> i32 {
        self.my_place
    }

    #[func]
    fn place_name(&self, place: i32) -> GString {
        usize::try_from(place).ok().and_then(|p| self.graph.place(p)).map(|p| GString::from(p.key.as_str())).unwrap_or_default()
    }

    #[func]
    fn place_function(&self, place: i32) -> GString {
        usize::try_from(place)
            .ok()
            .and_then(|p| self.graph.place(p))
            .map(|p| GString::from(p.function.as_str()))
            .unwrap_or_default()
    }

    #[func]
    fn place_count(&self) -> i32 {
        self.graph.places().len() as i32
    }

    #[func]
    fn link_count(&self) -> i32 {
        self.graph.links().len() as i32
    }

    #[func]
    fn link_label(&self, link: i32) -> GString {
        let Some(l) = usize::try_from(link).ok().and_then(|l| self.graph.link(l)) else { return GString::new() };
        let name = |p: PlaceId| self.graph.place(p).map(|p| p.key.clone()).unwrap_or_default();
        GString::from(format!("{} — {}", name(l.a), name(l.b)).as_str())
    }

    #[func]
    fn link_open(&self, link: i32) -> bool {
        self.link_flags(link).0
    }

    #[func]
    fn link_locked(&self, link: i32) -> bool {
        self.link_flags(link).1
    }

    #[func]
    fn link_trace(&self, link: i32) -> bool {
        self.link_flags(link).2
    }

    #[func]
    fn actor_down(&self, peer: i64) -> bool {
        self.statuses.get(&peer).is_some_and(|s| s.0)
    }

    #[func]
    fn actor_carrier(&self, peer: i64) -> i64 {
        self.statuses.get(&peer).map(|s| s.1).unwrap_or(0)
    }

    /// Peer id of the downed player `peer` is carrying, or 0.
    #[func]
    fn carrying(&self, peer: i64) -> i64 {
        self.carried_by(peer).unwrap_or(0)
    }

    /// Host only (0 elsewhere): creatures aboard.
    #[func]
    fn creature_count(&self) -> i32 {
        self.creatures.len() as i32
    }

    /// Host only, for tests and tools: place of a player as the rules see it, -1 if unknown.
    #[func]
    fn host_place_of(&self, peer: i64) -> i32 {
        self.state.place_of(ActorId::Player(peer)).map(|p| p as i32).unwrap_or(-1)
    }

    /// Host only, for tests and tools: remove every creature.
    #[func]
    fn debug_clear_creatures(&mut self) {
        if !self.server {
            return;
        }
        for slot in self.creatures.drain(..) {
            self.state.remove(ActorId::Creature(slot.id));
            let mut node = slot.node;
            if node.is_instance_valid() {
                node.queue_free();
            }
        }
    }

    /// Host only, for tests and tools: how loud walking and sneaking are (0..=1), and the chances
    /// of a trace and of danger per check. Lets a test make noise certain or silence it.
    #[func]
    fn debug_set_noise(&mut self, walk_loudness: f32, sneak_loudness: f32, trace_chance: f32, danger_chance: f32) {
        if !self.server {
            return;
        }
        self.noise.walk_loudness = walk_loudness;
        self.noise.sneak_loudness = sneak_loudness;
        self.noise.trace_chance = trace_chance;
        self.noise.danger_chance = danger_chance;
    }

    /// Host only, for tests and tools: bring a creature aboard in the given place.
    #[func]
    fn debug_spawn_creature(&mut self, place: i32) -> bool {
        match usize::try_from(place) {
            Ok(p) if self.server && p < self.graph.places().len() => self.spawn_creature(p),
            _ => false,
        }
    }
}

impl Ship {
    fn build_graph(&mut self) {
        let mut graph = ShipGraph::new();
        let mut doors = Vec::new();
        let base = self.base().clone();

        match base.get_node_or_null(&self.places_root) {
            Some(root) => {
                for child in root.get_children().iter_shared() {
                    if let Ok(room) = child.try_cast::<Room>() {
                        graph.add_place(room.bind().to_place());
                    }
                }
            }
            None => self.log_ref.bind().error(format!("places_root '{}' not found", self.places_root)),
        }
        match base.get_node_or_null(&self.doors_root) {
            Some(root) => {
                for child in root.get_children().iter_shared() {
                    let Ok(door) = child.try_cast::<Door>() else { continue };
                    let (a, b) = door.bind().place_keys();
                    let at = door.get_global_position();
                    match graph.add_link(&a, &b, LinkKind::Door, [at.x, at.y]) {
                        Ok(_) => doors.push(door),
                        Err(e) => self.log_ref.bind().error(format!("door {}: {e}", door.get_name())),
                    }
                }
            }
            None => self.log_ref.bind().error(format!("doors_root '{}' not found", self.doors_root)),
        }
        for problem in graph.validate() {
            self.log_ref.bind().error(format!("ship template: {problem}"));
        }

        self.centres = (0..graph.places().len())
            .map(|p| graph.interior_point(p).map(|[x, y]| Vector2::new(x, y)).unwrap_or(Vector2::ZERO))
            .collect();
        self.state = ShipState::new(&graph);
        self.link_bytes = self.state.encode_links();
        self.graph = graph;
        self.doors = doors;
    }

    fn sender(&self) -> i64 {
        match self.base().get_multiplayer() {
            Some(mp) => match mp.get_remote_sender_id() {
                0 => mp.get_unique_id() as i64, // local call on the host
                id => id as i64,
            },
            None => 0,
        }
    }

    fn my_peer(&self) -> i64 {
        self.base().get_multiplayer().map(|mp| mp.get_unique_id() as i64).unwrap_or(0)
    }

    fn players(&self) -> Vec<(i64, Gd<Player>)> {
        let mut out = Vec::new();
        for node in self.base().get_tree().get_nodes_in_group("players").iter_shared() {
            let peer = node.get_multiplayer_authority() as i64;
            if let Ok(player) = node.try_cast::<Player>() {
                out.push((peer, player));
            }
        }
        out
    }

    fn player_node(&self, peer: i64) -> Option<Gd<Player>> {
        self.players().into_iter().find(|(p, _)| *p == peer).map(|(_, n)| n)
    }

    fn player_position(&self, peer: i64) -> Option<Vector2> {
        self.player_node(peer).map(|n| n.get_global_position())
    }

    /// The node at `path` if it is in `group`, within interaction range of `from`, and not in
    /// another place (no reaching through a wall).
    fn near_node(&self, path: &NodePath, group: &str, from: Vector2) -> Option<Gd<Node2D>> {
        let node = self.base().get_node_or_null(path)?;
        if !node.is_in_group(group) {
            return None;
        }
        let node = node.try_cast::<Node2D>().ok()?;
        let at = node.get_global_position();
        if let (Some(a), Some(b)) = (self.graph.locate([at.x, at.y]), self.graph.locate([from.x, from.y])) {
            if a != b {
                return None;
            }
        }
        (at.distance_to(from) <= self.interact_range).then_some(node)
    }

    fn carried_by(&self, carrier: i64) -> Option<i64> {
        self.statuses.iter().find(|(_, s)| s.0 && s.1 == carrier).map(|(p, _)| *p)
    }

    fn link_flags(&self, link: i32) -> (bool, bool, bool) {
        usize::try_from(link)
            .ok()
            .and_then(|l| self.link_bytes.get(l))
            .map(|b| LinkState::decode(*b))
            .unwrap_or((false, false, false))
    }

    // ---- host: simulation -----------------------------------------------------------------

    /// Places every player, tells each their own place, and makes the noise checks. True when
    /// links changed.
    fn track_players(&mut self, playing: bool) -> bool {
        let mut links_dirty = false;
        for (peer, node) in self.players() {
            let at = node.get_global_position();
            let id = ActorId::Player(peer);
            let moved = self.last_positions.insert(peer, at).is_some_and(|before| before.distance_to(at) > 0.2);
            self.state.set_moving(id, moved);
            let Some(place) = self.graph.locate([at.x, at.y]) else { continue };
            let known = self.state.actor(id).is_some();
            if !self.state.enter(id, place) {
                continue;
            }
            self.send_place(peer, place);
            if !(playing && known) || self.state.is_down(id) || !entry_makes_noise(&self.state, id, place) {
                continue;
            }
            let sneaking = self.state.actor(id).is_some_and(|a| a.sneaking);
            let loudness = if sneaking { self.noise.sneak_loudness } else { self.noise.walk_loudness };
            let can_arrive = (self.creatures.len() as i32) < self.max_creatures;
            let outcome = noise_check(&self.graph, &mut self.state, &mut self.rng, place, loudness, can_arrive, &self.noise);
            self.log_ref.bind().debug(format!("noise by peer {peer} in place {place}: {outcome:?}"));
            match outcome {
                NoiseOutcome::Quiet => {}
                NoiseOutcome::Trace(_) => {
                    links_dirty = true;
                    self.send_notice(peer, "Something shifts behind the bulkhead.");
                }
                NoiseOutcome::Arrival { from, .. } => {
                    links_dirty = true;
                    self.spawn_creature(from);
                    self.send_notice(peer, "It heard you. Something is aboard, close by.");
                }
                NoiseOutcome::Danger { place, .. } => {
                    links_dirty = true;
                    for slot in &mut self.creatures {
                        if self.graph.distance(slot.place, place, |_| true).is_some_and(|d| d <= 2) {
                            slot.brain.alert(place);
                        }
                    }
                    self.send_notice(peer, "The sound carries through the whole section.");
                }
            }
        }
        links_dirty
    }

    fn spawn_creature(&mut self, place: PlaceId) -> bool {
        let Some(scene) = self.creature_scene.clone() else {
            self.log_ref.bind().error("no creature scene set".to_string());
            return false;
        };
        let Some(mut root) = self.base().get_node_or_null(&self.creatures_root) else {
            self.log_ref.bind().error("creatures_root not found".to_string());
            return false;
        };
        let Some(node) = scene.instantiate().and_then(|n| n.try_cast::<Creature>().ok()) else {
            self.log_ref.bind().error("creature scene root is not a Creature".to_string());
            return false;
        };
        let mut node = node;
        node.set_position(self.centres.get(place).copied().unwrap_or(Vector2::ZERO));
        root.add_child_ex(&node).force_readable_name(true).done();
        let id = self.next_creature;
        self.next_creature += 1;
        self.state.enter(ActorId::Creature(id), place);
        self.creatures.push(CreatureSlot { id, node, brain: CreatureBrain::new(), attack: AttackTimer::default(), place });
        self.log_ref.bind().info(format!("creature {id} aboard in place {place}"));
        true
    }

    fn run_creatures(&mut self, dt: f32) {
        let positions: BTreeMap<i64, Vector2> =
            self.players().into_iter().map(|(peer, node)| (peer, node.get_global_position())).collect();
        let mut hits = Vec::new();
        for slot in &mut self.creatures {
            if !slot.node.is_instance_valid() {
                continue;
            }
            let at = slot.node.get_global_position();
            if let Some(place) = self.graph.locate([at.x, at.y]) {
                slot.place = place;
            }
            self.state.enter(ActorId::Creature(slot.id), slot.place);
            let here = self.state.standing_players_in(slot.place);
            let by_distance = |a: &(i64, f32), b: &(i64, f32)| a.1.total_cmp(&b.1);
            let nearest = here
                .iter()
                .filter_map(|peer| positions.get(peer).map(|p| (*peer, at.distance_to(*p))))
                .min_by(by_distance)
                .map(|(peer, _)| peer);
            // A doorway is in neither room: a standing player close enough to touch is a target
            // even when counted in the next place. Otherwise standing in a door would be safe.
            let touching = positions
                .iter()
                .map(|(peer, p)| (*peer, at.distance_to(*p)))
                .filter(|(peer, d)| *d <= self.attack_reach * 1.5 && !self.state.is_down(ActorId::Player(*peer)))
                .min_by(by_distance)
                .map(|(peer, _)| peer);
            let intent = match touching {
                Some(peer) if !here.contains(&peer) => slot.brain.engage(peer),
                _ => slot.brain.think(dt, slot.place, nearest, &self.graph, &self.state, &mut self.rng, &self.creature_params),
            };
            let mut in_reach = None;
            match intent {
                Intent::Stay => slot.node.bind_mut().stop(),
                Intent::GoTo(place) => {
                    if let Some(&centre) = self.centres.get(place) {
                        slot.node.bind_mut().go_to(centre);
                    }
                }
                Intent::Chase(peer) => {
                    if let Some(&target) = positions.get(&peer) {
                        slot.node.bind_mut().go_to(target);
                        if at.distance_to(target) <= self.attack_reach {
                            in_reach = Some(peer);
                        }
                    }
                }
            }
            if slot.attack.advance(dt, in_reach, &self.creature_params) {
                if let Intent::Chase(peer) = intent {
                    hits.push(peer);
                }
            }
        }
        for peer in hits {
            self.bring_down(peer);
        }
    }

    fn bring_down(&mut self, peer: i64) {
        if !self.state.set_down(ActorId::Player(peer), true) {
            return;
        }
        self.log_ref.bind().info(format!("peer {peer} is down"));
        if let Some(carried) = self.carried_by(peer) {
            self.statuses.insert(carried, (true, 0));
            self.push_actor(carried);
        }
        self.statuses.insert(peer, (true, 0));
        self.push_actor(peer);
        self.send_notice(peer, "You are down. Someone has to carry you to a pod.");
        if self.state.all_players_down() {
            self.set_session(Session::Lost);
        }
    }

    // ---- host: requests -------------------------------------------------------------------

    fn do_lock(&mut self, link: i64) -> bool {
        let Ok(link) = usize::try_from(link) else { return false };
        if self.state.toggle_lock(link).is_none() {
            return false;
        }
        self.push_links();
        true
    }

    fn do_carry(&mut self, carrier: i64, body: i64, here: Vector2) -> bool {
        let free = self.statuses.get(&body).is_some_and(|s| s.0 && s.1 == 0);
        if body == carrier || !free || self.carried_by(carrier).is_some() {
            return false;
        }
        match self.player_position(body) {
            Some(at) if at.distance_to(here) <= self.interact_range => {}
            _ => return false,
        }
        self.statuses.insert(body, (true, carrier));
        self.push_actor(body);
        true
    }

    fn do_drop(&mut self, carrier: i64) -> bool {
        let Some(body) = self.carried_by(carrier) else { return false };
        self.statuses.insert(body, (true, 0));
        self.push_actor(body);
        true
    }

    fn do_revive(&mut self, carrier: i64, pod: Gd<Node2D>) -> bool {
        let Some(body) = self.carried_by(carrier) else { return false };
        self.state.set_down(ActorId::Player(body), false);
        self.statuses.insert(body, (false, 0));
        self.push_actor(body);
        let at = pod.get_global_position();
        if body == self.my_peer() {
            self.apply_position(at);
        } else {
            self.base_mut().rpc_id(body, "sync_position", &[at.to_variant()]);
        }
        self.send_notice(body, "The pod brings you back.");
        true
    }

    // ---- host: sending ---------------------------------------------------------------------

    fn set_session(&mut self, session: Session) {
        self.state.session = session;
        let code = session.code();
        self.log_ref.bind().info(format!("session is now {session:?}"));
        if session == Session::Lost {
            for slot in &mut self.creatures {
                if slot.node.is_instance_valid() {
                    slot.node.bind_mut().stop();
                }
            }
        }
        self.apply_session(code);
        self.base_mut().rpc("sync_session", &[code.to_variant()]);
    }

    fn push_links(&mut self) {
        let bytes = self.state.encode_links();
        let packed = PackedByteArray::from(bytes.as_slice());
        self.apply_links(bytes);
        self.base_mut().rpc("sync_links", &[packed.to_variant()]);
    }

    fn push_actor(&mut self, peer: i64) {
        let (down, carrier) = self.statuses.get(&peer).copied().unwrap_or((false, 0));
        self.apply_actor(peer, down, carrier);
        self.base_mut().rpc("sync_actor", &[peer.to_variant(), down.to_variant(), carrier.to_variant()]);
    }

    fn send_place(&mut self, peer: i64, place: PlaceId) {
        let place = place as i32;
        if peer == self.my_peer() {
            self.apply_place(place);
        } else {
            self.base_mut().rpc_id(peer, "sync_place", &[place.to_variant()]);
        }
    }

    fn send_notice(&mut self, peer: i64, text: &str) {
        let text = GString::from(text);
        if peer == self.my_peer() {
            self.base_mut().emit_signal("notice", &[text.to_variant()]);
        } else {
            self.base_mut().rpc_id(peer, "sync_notice", &[text.to_variant()]);
        }
    }

    // ---- every peer: applying ---------------------------------------------------------------

    fn apply_links(&mut self, bytes: Vec<u8>) {
        for (door, byte) in self.doors.iter_mut().zip(bytes.iter()) {
            let (open, locked, trace) = LinkState::decode(*byte);
            door.bind_mut().apply_state(open, locked, trace);
        }
        self.link_bytes = bytes;
        self.base_mut().emit_signal("links_changed", &[]);
    }

    fn apply_session(&mut self, code: i32) {
        self.session = code;
        let awake = code == Session::Play.code();
        for (_, mut player) in self.players() {
            player.bind_mut().set_awake(awake);
        }
        self.base_mut().emit_signal("session_changed", &[code.to_variant()]);
    }

    fn apply_place(&mut self, place: i32) {
        self.my_place = place;
        self.base_mut().emit_signal("place_changed", &[place.to_variant()]);
    }

    fn apply_actor(&mut self, peer: i64, down: bool, carrier: i64) {
        self.statuses.insert(peer, (down, carrier));
        if let Some(mut player) = self.player_node(peer) {
            player.bind_mut().set_status(down, carrier);
        }
        self.base_mut().emit_signal("actor_changed", &[peer.to_variant()]);
    }

    fn apply_actor_gone(&mut self, peer: i64) {
        self.statuses.remove(&peer);
        self.base_mut().emit_signal("actor_changed", &[peer.to_variant()]);
    }

    fn apply_position(&mut self, position: Vector2) {
        let me = self.my_peer();
        if let Some(mut player) = self.player_node(me) {
            player.bind_mut().place_at(position);
        }
    }
}
