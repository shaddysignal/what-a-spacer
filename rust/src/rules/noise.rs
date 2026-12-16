//! Noise: activity that may leave a trace on a link, and a trace that may bring a creature.
//!
//! Starting values follow `doc/design/ADAPTATION_PLAN.md` §5 and are meant to be tuned.

use super::graph::{LinkId, PlaceId, ShipGraph};
use super::rng::Rng;
use super::state::{ActorId, ShipState};

#[derive(Debug, Clone, Copy)]
pub struct NoiseParams {
    /// Chance that a check leaves a trace on one random link of the place.
    pub trace_chance: f32,
    /// Chance that a check traces every link of the place and alerts creatures nearby.
    pub danger_chance: f32,
    /// How loud walking into a place is; a check only happens with this probability.
    pub walk_loudness: f32,
    pub sneak_loudness: f32,
    /// Seconds before an unanswered trace fades.
    pub trace_seconds: f32,
    /// Seconds without checks in a place after something arrived there.
    pub grace_seconds: f32,
}

impl Default for NoiseParams {
    fn default() -> Self {
        NoiseParams {
            trace_chance: 0.8,
            danger_chance: 0.1,
            // First calibration with `cargo run --bin sim` (2026-11-18): at loudness 1.0 the first
            // creature came aboard about 35 s into a session on the 8-room courier.
            walk_loudness: 0.3,
            sneak_loudness: 0.08,
            trace_seconds: 60.0,
            grace_seconds: 20.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoiseOutcome {
    Quiet,
    /// A new trace on this link.
    Trace(LinkId),
    /// The link already had a trace: something comes through it from the place `from`.
    Arrival { link: LinkId, from: PlaceId },
    /// Every link of the place is traced; creatures nearby should be alerted to `place`.
    Danger { place: PlaceId, traced: Vec<LinkId> },
}

/// Walking into a place makes noise only when nobody else is there: no other standing player and
/// no creature (a creature in the room is its own problem).
pub fn entry_makes_noise(state: &ShipState, who: ActorId, place: PlaceId) -> bool {
    let others = state.standing_players_in(place).into_iter().any(|p| ActorId::Player(p) != who);
    !others && state.creatures_in(place) == 0 && state.grace_left(place) <= 0.0
}

/// One noise check in `place` at the given loudness (0..=1). Updates traces and grace in `state`.
/// `can_arrive` is false when no more creatures may come aboard; a traced link is then only refreshed.
pub fn noise_check(
    graph: &ShipGraph,
    state: &mut ShipState,
    rng: &mut Rng,
    place: PlaceId,
    loudness: f32,
    can_arrive: bool,
    params: &NoiseParams,
) -> NoiseOutcome {
    let links = graph.links_of(place);
    if links.is_empty() || !rng.chance(loudness.clamp(0.0, 1.0)) {
        return NoiseOutcome::Quiet;
    }
    let roll = rng.unit();
    if roll < params.trace_chance {
        let link = links[rng.below(links.len())];
        let traced = state.link(link).is_some_and(|l| l.has_trace());
        if traced && can_arrive && state.passable(link) {
            state.set_trace(link, 0.0);
            state.set_grace(place, params.grace_seconds);
            let from = graph.link(link).map(|l| l.other(place)).unwrap_or(place);
            return NoiseOutcome::Arrival { link, from };
        }
        state.set_trace(link, params.trace_seconds);
        NoiseOutcome::Trace(link)
    } else if roll < params.trace_chance + params.danger_chance {
        for &link in &links {
            state.set_trace(link, params.trace_seconds);
        }
        NoiseOutcome::Danger { place, traced: links }
    } else {
        NoiseOutcome::Quiet
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::fixtures;

    fn always_trace() -> NoiseParams {
        NoiseParams { trace_chance: 1.0, danger_chance: 0.0, ..NoiseParams::default() }
    }

    #[test]
    fn second_trace_on_a_link_is_an_arrival() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        let mut rng = Rng::new(1);
        let cabin = g.place_by_key("Cabin").unwrap(); // one link only
        let p = always_trace();
        let first = noise_check(&g, &mut s, &mut rng, cabin, 1.0, true, &p);
        let NoiseOutcome::Trace(link) = first else { panic!("{first:?}") };
        assert!(s.link(link).unwrap().has_trace());
        let second = noise_check(&g, &mut s, &mut rng, cabin, 1.0, true, &p);
        assert_eq!(second, NoiseOutcome::Arrival { link, from: g.place_by_key("Control").unwrap() });
        assert!(!s.link(link).unwrap().has_trace(), "arrival uses the trace up");
        assert!(s.grace_left(cabin) > 0.0);
    }

    #[test]
    fn no_arrival_when_full_or_through_a_locked_door() {
        let g = fixtures::courier();
        let cabin = g.place_by_key("Cabin").unwrap();
        let p = always_trace();

        let mut s = ShipState::new(&g);
        let mut rng = Rng::new(1);
        noise_check(&g, &mut s, &mut rng, cabin, 1.0, false, &p);
        assert!(matches!(noise_check(&g, &mut s, &mut rng, cabin, 1.0, false, &p), NoiseOutcome::Trace(_)));

        let mut s = ShipState::new(&g);
        let link = g.links_of(cabin)[0];
        s.toggle_lock(link);
        noise_check(&g, &mut s, &mut rng, cabin, 1.0, true, &p);
        assert!(matches!(noise_check(&g, &mut s, &mut rng, cabin, 1.0, true, &p), NoiseOutcome::Trace(_)));
    }

    #[test]
    fn silence_and_danger() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        let mut rng = Rng::new(5);
        let storage = g.place_by_key("Storage").unwrap();
        assert_eq!(noise_check(&g, &mut s, &mut rng, storage, 0.0, true, &always_trace()), NoiseOutcome::Quiet);

        let danger = NoiseParams { trace_chance: 0.0, danger_chance: 1.0, ..NoiseParams::default() };
        let out = noise_check(&g, &mut s, &mut rng, storage, 1.0, true, &danger);
        let NoiseOutcome::Danger { place, traced } = out else { panic!("{out:?}") };
        assert_eq!(place, storage);
        assert_eq!(traced.len(), 3);
        assert!(traced.iter().all(|&l| s.link(l).unwrap().has_trace()));
    }

    #[test]
    fn entry_is_quiet_with_company_or_during_grace() {
        let g = fixtures::courier();
        let mut s = ShipState::new(&g);
        let (me, other) = (ActorId::Player(1), ActorId::Player(2));
        s.enter(me, 0);
        assert!(entry_makes_noise(&s, me, 0));
        s.enter(other, 0);
        assert!(!entry_makes_noise(&s, me, 0));
        s.set_down(other, true);
        assert!(entry_makes_noise(&s, me, 0), "a downed player is not company");
        s.enter(ActorId::Creature(0), 0);
        assert!(!entry_makes_noise(&s, me, 0));
        s.remove(ActorId::Creature(0));
        s.set_grace(0, 5.0);
        assert!(!entry_makes_noise(&s, me, 0));
    }

    #[test]
    fn outcome_rates_match_the_parameters() {
        let g = fixtures::courier();
        let mut rng = Rng::new(11);
        let p = NoiseParams::default();
        let storage = g.place_by_key("Storage").unwrap();
        let (mut quiet, mut danger, n) = (0, 0, 20_000);
        for _ in 0..n {
            let mut s = ShipState::new(&g);
            match noise_check(&g, &mut s, &mut rng, storage, 1.0, true, &p) {
                NoiseOutcome::Quiet => quiet += 1,
                NoiseOutcome::Danger { .. } => danger += 1,
                _ => {}
            }
        }
        let (q, d) = (quiet as f32 / n as f32, danger as f32 / n as f32);
        assert!((0.08..0.12).contains(&q), "quiet {q}");
        assert!((0.08..0.12).contains(&d), "danger {d}");
    }
}
