//! Balance simulator, first version: plays many abstract sessions on a ship graph with the same
//! noise and creature rules the game uses, and prints what happened on average.
//!
//!   cargo run --bin sim                 # default: 500 seeds, 45 minutes
//!   cargo run --bin sim -- --seeds 2000 --minutes 30
//!   cargo run --bin sim -- --walk-loudness 0.3 --trace-seconds 60     # try other noise values
//!     (also --sneak-loudness, --trace-chance, --danger-chance, --grace-seconds)
//!
//! It works on places, not coordinates: a move between places takes a fixed time, a creature in
//! the same place as a standing player brings them down after a fixed time. Nobody revives anyone
//! and nobody reacts to creatures yet, so the numbers are a worst case. It measures outcomes, not
//! fun; use it to compare parameter sets and player policies, not to decide a rule.

use spacers::rules::creature::{AttackTimer, CreatureBrain, CreatureParams, Intent};
use spacers::rules::fixtures;
use spacers::rules::graph::{PlaceId, ShipGraph};
use spacers::rules::noise::{entry_makes_noise, noise_check, NoiseOutcome, NoiseParams};
use spacers::rules::rng::Rng;
use spacers::rules::state::{ActorId, Session, ShipState};

#[derive(Clone, Copy)]
enum Policy {
    /// Walks to a random neighbouring place as soon as the last move is done.
    Walk,
    /// The same, sneaking: twice as slow, a quarter as loud.
    Sneak,
}

#[derive(Clone, Copy)]
struct Timing {
    walk_seconds: f32,
    sneak_seconds: f32,
    creature_move_seconds: f32,
    max_creatures: usize,
}

struct SimCreature {
    id: u32,
    brain: CreatureBrain,
    attack: AttackTimer,
    place: PlaceId,
    moving: Option<(PlaceId, f32)>,
}

#[derive(Default)]
struct Outcome {
    first_arrival: Option<f32>,
    first_down: Option<f32>,
    wiped_at: Option<f32>,
    downs: usize,
    creatures: usize,
    checks: usize,
}

#[allow(clippy::too_many_arguments)]
fn play(
    graph: &ShipGraph,
    seed: u64,
    players: usize,
    policy: Policy,
    seconds: f32,
    noise: &NoiseParams,
    creature_params: &CreatureParams,
    timing: &Timing,
) -> Outcome {
    let mut rng = Rng::new(seed);
    let mut state = ShipState::new(graph);
    state.session = Session::Play;
    let start = graph.place_by_key("Life Support").unwrap_or(0);
    let (move_seconds, loudness, sneaking) = match policy {
        Policy::Walk => (timing.walk_seconds, noise.walk_loudness, false),
        Policy::Sneak => (timing.sneak_seconds, noise.sneak_loudness, true),
    };
    let mut next_move: Vec<f32> = Vec::new();
    for p in 0..players {
        let id = ActorId::Player(p as i64 + 1);
        state.enter(id, start);
        state.set_sneaking(id, sneaking);
        state.set_moving(id, true); // these policies never stand still
        // players do not all leave at the same instant
        next_move.push(rng.between(0.0, move_seconds));
    }
    let mut creatures: Vec<SimCreature> = Vec::new();
    let mut out = Outcome::default();
    let dt = 1.0;
    let mut now = 0.0;

    while now < seconds {
        now += dt;
        state.tick(dt);

        for (p, next) in next_move.iter_mut().enumerate() {
            let id = ActorId::Player(p as i64 + 1);
            if state.is_down(id) || now < *next {
                continue;
            }
            *next = now + move_seconds;
            let here = state.place_of(id).unwrap_or(start);
            let exits: Vec<PlaceId> =
                graph.neighbours(here).into_iter().filter(|(l, _)| state.passable(*l)).map(|(_, to)| to).collect();
            let Some(&to) = rng.pick(&exits) else { continue };
            state.enter(id, to);
            if !entry_makes_noise(&state, id, to) {
                continue;
            }
            out.checks += 1;
            let can_arrive = creatures.len() < timing.max_creatures;
            match noise_check(graph, &mut state, &mut rng, to, loudness, can_arrive, noise) {
                NoiseOutcome::Arrival { from, .. } => {
                    out.first_arrival.get_or_insert(now);
                    let id = creatures.len() as u32;
                    state.enter(ActorId::Creature(id), from);
                    creatures.push(SimCreature {
                        id,
                        brain: CreatureBrain::new(),
                        attack: AttackTimer::default(),
                        place: from,
                        moving: None,
                    });
                }
                NoiseOutcome::Danger { place, .. } => {
                    for c in &mut creatures {
                        if graph.distance(c.place, place, |_| true).is_some_and(|d| d <= 2) {
                            c.brain.alert(place);
                        }
                    }
                }
                NoiseOutcome::Quiet | NoiseOutcome::Trace(_) => {}
            }
        }

        for c in &mut creatures {
            if let Some((to, at)) = c.moving {
                if now < at {
                    continue;
                }
                c.place = to;
                c.moving = None;
                state.enter(ActorId::Creature(c.id), to);
            }
            let intent = c.brain.think(dt, c.place, None, graph, &state, &mut rng, creature_params);
            let mut in_reach = None;
            match intent {
                Intent::Stay => {}
                Intent::GoTo(to) => c.moving = Some((to, now + timing.creature_move_seconds)),
                Intent::Chase(peer) => in_reach = Some(peer),
            }
            if c.attack.advance(dt, in_reach, creature_params) {
                if let Intent::Chase(peer) = intent {
                    if state.set_down(ActorId::Player(peer), true) {
                        out.downs += 1;
                        out.first_down.get_or_insert(now);
                    }
                }
            }
        }

        if state.all_players_down() {
            out.wiped_at = Some(now);
            break;
        }
    }
    out.creatures = creatures.len();
    out
}

fn mean(values: impl Iterator<Item = f32>) -> Option<f32> {
    let (mut sum, mut n) = (0.0, 0);
    for v in values {
        sum += v;
        n += 1;
    }
    (n > 0).then(|| sum / n as f32)
}

fn minutes(value: Option<f32>) -> String {
    value.map(|v| format!("{:5.1}", v / 60.0)).unwrap_or_else(|| "    -".to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str, default: f32| {
        args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
    };
    let seeds = arg("--seeds", 500.0) as u64;
    let seconds = arg("--minutes", 45.0) * 60.0;

    let graph = fixtures::courier();
    let defaults = NoiseParams::default();
    let noise = NoiseParams {
        walk_loudness: arg("--walk-loudness", defaults.walk_loudness),
        sneak_loudness: arg("--sneak-loudness", defaults.sneak_loudness),
        trace_chance: arg("--trace-chance", defaults.trace_chance),
        danger_chance: arg("--danger-chance", defaults.danger_chance),
        trace_seconds: arg("--trace-seconds", defaults.trace_seconds),
        grace_seconds: arg("--grace-seconds", defaults.grace_seconds),
    };
    // On places, "in reach" means "in the same place": allow for closing the distance.
    let creature_params = CreatureParams { attack_seconds: 6.0, ..CreatureParams::default() };
    let timing = Timing { walk_seconds: 12.0, sneak_seconds: 24.0, creature_move_seconds: 10.0, max_creatures: 4 };

    println!("ship: courier ({} places, {} links), {} seeds, {:.0} min", graph.places().len(), graph.links().len(), seeds, seconds / 60.0);
    println!(
        "noise: trace {:.0}% danger {:.0}%, loudness walk {:.2} sneak {:.2}, trace lasts {:.0}s, grace {:.0}s; up to {} creatures",
        noise.trace_chance * 100.0,
        noise.danger_chance * 100.0,
        noise.walk_loudness,
        noise.sneak_loudness,
        noise.trace_seconds,
        noise.grace_seconds,
        timing.max_creatures
    );
    println!("times are minutes, averaged over the sessions where the event happened\n");
    println!("players policy | checks | 1st arrival | 1st down | downs | creatures | all down % | at");
    println!("---------------+--------+-------------+----------+-------+-----------+------------+------");
    for players in 1..=4 {
        for (name, policy) in [("walk ", Policy::Walk), ("sneak", Policy::Sneak)] {
            let runs: Vec<Outcome> = (0..seeds)
                .map(|seed| play(&graph, seed * 7919 + players as u64, players, policy, seconds, &noise, &creature_params, &timing))
                .collect();
            let n = runs.len() as f32;
            let wiped = runs.iter().filter(|r| r.wiped_at.is_some()).count() as f32;
            println!(
                "{:>7} {} | {:6.1} | {}       | {}    | {:5.2} | {:9.2} | {:10.1} | {}",
                players,
                name,
                runs.iter().map(|r| r.checks as f32).sum::<f32>() / n,
                minutes(mean(runs.iter().filter_map(|r| r.first_arrival))),
                minutes(mean(runs.iter().filter_map(|r| r.first_down))),
                runs.iter().map(|r| r.downs as f32).sum::<f32>() / n,
                runs.iter().map(|r| r.creatures as f32).sum::<f32>() / n,
                100.0 * wiped / n,
                minutes(mean(runs.iter().filter_map(|r| r.wiped_at))),
            );
        }
    }
}
