# Adaptation plan — from the reference board game to Spacers

Status: **revised 2026-11-15 after the owner's answers** (recorded in `doc/GAME_DESIGN.md` → Decisions). The
direction and the build order in §6 follow those decisions. Written after a full read
of the reference rulebook (`doc/nemesis-rules.pdf`, 28 pages, untracked).

## 0. Ground rules

**Inspiration, not translation.** The reference game is a source of *processes* — the kinds of things that
happen aboard and how they feed each other. Their concrete form and every *parameter* are Spacers' own:

- Quantities from the reference are used only as a **starting point** — a first variant that is roughly
  balanced (§5). Every one is a named tunable that playtests are free to move anywhere.
- No name, character, creature, item, room text, event text, objective text, art or scenario is taken. Content
  lists are written fresh (§7).
- A process is free to end up very different from its inspiration, or to be cut, once it is playable.

**Real time.** No turns, no rounds, no hidden turn structure (no periodic "resolve everything" boundary, no
per-interval action budget). Time itself is the budget: things take time, make noise, and the ship gets worse on
its own clocks.

Working names (trace, strain, threat pool, cryo, lifeboat, scuttle) are placeholders.

## 1. Processes worth being inspired by

| # | Process | What it gives the game | Ref |
|---|---|---|---|
| 1 | The ship is rooms with functions, not known until someone goes there | Exploration; sessions differ | p.6, 14, 24–26 |
| 2 | Doing anything costs something you are short of | Every action is a choice | p.10, 12–13 |
| 3 | Activity makes noise; noise builds toward something arriving | Dread; pacing driven by players | p.15–17 |
| 4 | The threat comes out of a hidden supply that changes over the session | Escalation without a script | p.7, 10, 18 |
| 5 | Fighting is uncertain, ammunition is scarce, leaving a fight is dangerous | Fight-or-run decisions | p.18–20 |
| 6 | Injuries change what you can do; infection is hidden even from its carrier | Lasting cost; doubt about yourself | p.20–21 |
| 7 | Fire, faults and doors make the ship itself hostile, with a point where it is lost | A second enemy | p.17 |
| 8 | The session is on a clock and there are few ways off the ship | A forced, readable ending | p.10–12, 26 |
| 9 | Facts about the ship are hidden; one person can check, change, and lie about them | Trust as a resource | p.11, 26 |
| 10 | Each player has a goal of their own on top of surviving | Uneasy cooperation | p.8, 11–12 |

## 2. How each process works in real time

| Tabletop device | Spacers form |
|---|---|
| Turns and phases | Continuous simulation on the host. Independent server timers: session clock, threat development, ship events, hazard spread, creature behaviour |
| Limited actions per turn | **Actions take time.** Each is a channel with a duration; moving away or being attacked interrupts it. Being mid-action is when you are vulnerable |
| A roll each time you move | **Every activity emits noise** with its own loudness: walking (by distance), running, sneaking (slow, near-silent), searching, repairing, shooting, doors. Each emission has a chance — scaled by loudness and by how noisy the area already is — to escalate (§3). This is a per-emission random check and needs calibration |
| Dice, decks, a bag of tokens | One seeded RNG on the server behind pure Rust types (`Deck<T>`, `Pool<T>`); seed logged |
| "Secretly look at…" | State stays on the server and is sent with `rpc_id` to the entitled peer only. Nothing forces a reveal, so lying stays possible |
| A piece standing in a room | A body inside a defined place. Rooms **and corridors** are real spaces you can stand in; together they form the graph the rules use. Exact position matters for movement, reach and line of sight only |
| Turn order, passing, first player | Not applicable |

## 3. Processes → Spacers design

"Visibility" is who may know; the host always holds the truth.

| Process | Spacers form | Visibility |
|---|---|---|
| Known ship, unknown state | The crew knows the ship: every room's type is known from the start, optionally after a short "remembering" delay on waking. What is unknown until seen is its **status** — fire, fault, loot left, doors, creatures, a lair. Some status is set at session start (initial damage) | Type public; status public once seen |
| Noise → arrival | Emissions raise a room's noise level, which decays over time. A failed check first leaves a **trace** — a warning sound/visual on one of the room's links or its duct grate; a failed check while a trace is already there brings something through it | Traces public |
| Ducts | Grates in some rooms belong to one hidden network; creatures enter and leave the playable ship through them | Public grates, hidden contents |
| Hidden supply | `ThreatPool`: what can arrive next. A jittered server timer changes its composition as the session ages; some changes are felt (ship-wide noise) rather than shown | Server only, never replicated |
| Creatures | One life form with growth stages; which tiers appear depends on the ship template and the difficulty level. They **appear near players, drawn by noise**; once aboard they persist — also after their target dies or escapes — and travel through rooms, corridors and ducts. Host-simulated AI: idle, investigate noise, hunt, attack on a cooldown, flee. The ship's automation is simple: shut and static while the crew sleeps, and once the crew is awake it treats all movement as legitimate — automatic doors open for creatures as for anyone; only closed/locked doors stop them, for a while. Nothing is simulated before waking, and how the creatures came aboard is setup fiction, not a system | Public when seen |
| Caught off guard | A creature arriving while you are mid-action, wounded or alone gets the first strike | — |
| Fighting | Ranged weapons spend ammo; melee is always available and risky. Hits resolved on the server. Creature toughness is a hidden range, so nobody knows how many hits remain | Outcome public, numbers hidden |
| Leaving a fight | Creatures pursue through links; doors slow them; turning your back at close range invites a strike | — |
| Crew cannot attack crew directly | No player-targeted weapons; fire, doors, venting, area effects and the scuttle can still hurt others. Needs our own in-world reason | Design rule |
| Injuries | Minor wounds accumulate into major ones; each major wound is a named handicap from our own list; too many is death. Treating suppresses, curing removes | Own wounds to owner; "hurt" visible |
| Strain and infection | Contact with creatures adds strain (slower, louder actions). Each instance carries a hidden infected flag that only a scan reveals — to the owner alone. Unresolved infection matters at the end | Hidden even from the owner until scanned |
| Finding things | Rooms hold a finite amount of loot, of a kind matching their function. Searching is a noisy timed action | Found item to finder only |
| Carrying | A private pack and visible hands; bulky things (bodies, specimens, big tools) occupy hands | Pack private, hands public |
| Making and giving | Combine components into items from our own recipe list; hand things over when together | — |
| Roles | Shared basic actions plus a few role abilities. Original roles | — |
| Room functions | See §4.1 | — |
| Fire and faults | **The ship does not fail on its own.** Systems are damaged by misses: a creature's attack that misses a player, or a player's shot that misses, lands on the room. What a miss inflicts depends on the attack or weapon type (e.g. fault, fire, broken door). Players' other actions and items can also cause damage. Fire hurts whoever stays; a fault disables a room's function. Past a ship-wide threshold the ship is lost. Spread over time: off to start | Public once seen |
| Doors | Server-owned state: open, closed, locked, broken. Replaces today's per-peer automatic doors (known issue 8); the existing console in Control drives it | Public |
| Session clock, last stand, landing | 30–60 minutes, then the ship carries on: everyone outside a pod dies; sleepers are untouched (creatures leave pods alone until wake time) except the infected. **Hours before landing the sleepers wake for a last stand** against whatever is still aboard — its size set by what the crew achieved during the session. Full sequence and outcomes: §9.1 | Public |
| Scuttle | A second, player-started clock with a point of no return | Public |
| Ways off | Both: pods (ride the ship to its target) and lifeboats (few seats, locked until conditions unlock them, boarding is noisy and can be interrupted) | Public |
| Hidden ship truth | **Course:** on waking the ship may be on a random course, so getting it to the right target is a task for everyone (special semi-co-op variants may want another one). Checking tells only the checker. **Engine condition:** undecided, revisit after playtests | `rpc_id` |
| Studying the threat | Specimens brought to a lab reveal per-session weaknesses that change creature behaviour for everyone | Public once found |
| Lair | A room the threat grows from; destroying it is a goal | — |
| Goals and winning | **Two modes, both to be built, in either order.** Co-op: all or none, decided by whether the creatures are still alive. Semi-co-op: private goals dealt per peer; every player who fulfils their own goal wins. Same plumbing: goals are always sent per peer. Details: §9.3 | `rpc_id` |
| The end | A staged resolution that reveals each hidden truth in turn, then who made it | Public at the end |
| Pods, death, return | In both modes, at no cost. A dead player returns when their **whole body** is in a pod (every part, if dismembered) and there is a point to restore the mind from: the start of the session or a later pod save. A pod save holds **knowledge and skills only** — never items. Until skills exist, knowledge is the character's map memory (last seen status of each room, things learned by checking); a returning player's map goes back to the save. Return takes two steps — **put the whole body in a pod, then activate it**; a body placed but not activated is restored at arrival. Return is always available — nothing makes a death final. What happens to a parasite across death is undecided between two variants (§9.5). Until return: spectate. No joining a session in progress | Public |

Not taking: solo mode, campaign, anything that exists only to manage physical components.

## 4. Ships are templates

Decision: several ship templates, and the format must allow custom ships from mods.

Templates are **authored**, normally by a person, and should read as a believable ship (drive at one end,
bridge at the other, crew spaces between, and so on). Procedural generation is not planned but not ruled out,
and deliberately strange, non-human layouts are fine as their own templates. Consequence for per-session
variation: the template author decides which room functions are fixed and which may be shuffled, so shuffling
never has to produce an implausible ship. Since the crew knows the ship, room types are not hidden either
way; default is fixed functions.

A **ship template** is data plus a scene, with no ship-specific knowledge in the rules code:

- a scene in free space with defined rooms and corridors as areas — possibly on **several decks**, with
  stairs, ladders or lifts as links between them — doors, navigation, spawn pods, grates, interaction points;
- a description: room list, link graph, function slots (fixed or drawn per session from a pool), exits,
  session length, loot and hazard budgets, and the **supported player range**;
- an id and content hash, published in the Steam lobby data so every peer loads the same ship.

What this fixes now:

- **Player limit comes from the template**, not from a constant and not from the pod count. Pods are only spawn
  points: a pod is free again once its occupant has walked away, and joining players wait in a queue for one
  (closes known issue 4). The practical ceiling is whatever the netcode and the map sustain — this is not an MMO.
- The current `main.tscn` becomes template #1. Rules never reference a room by node name or scene path.
- The hex `map_control.tscn` was an early board-style layout and is **superseded** by free space with defined
  rooms and corridors; scene and tile set can be removed with the other dead code.
- Room types every ship needs, and their placement and connection constraints, are catalogued in
  `doc/design/ROOM_TYPES.md` — the common input for hand-made templates and for any later generator.

Mods (design allowance, built late): templates discovered from a user folder as Godot resource packs. Open
points for that work: packs can carry scripts, so loading one is running someone's code; every peer needs the
same pack; item/creature/event tables should be data so mods can add those too.

### 4.1 Room functions for template #1

Names and text to be written fresh; functions without a room wait for more rooms or another template.

| Existing room | First function |
|---|---|
| Life Support (pods) | Start; cryo |
| Control (door console) | Course check/set; door control |
| Engine | Engine check/service |
| Cabin | Rest and recovery |
| Storage | General loot |
| Armory | Weapon upkeep; military loot |
| Weaponsary | Reactor: scuttle (the ship fights nothing outside, so not ship guns) |
| Computer Warfare | Surveillance: see a room's current status remotely; comms |
| *(to add)* | Medbay, lifeboat bays + hatch control, fire suppression, lab, lair, airlock |

## 5. Parameters and starting values

Every quantity lives in one data source (a `Balance` resource or table loaded by the host, overridable per
template), has a name, and starts from the value below. The reference's quantities are the baseline; they stop
being special the moment a playtest says otherwise.

Turn-based quantities need one conversion constant: **T, the length of one reference turn in seconds**
(start: 60). T is only a unit for converting rates — nothing in the game happens "every T". The session is
longer than 15 × T by decision, so session-paced quantities scale with session length **S** instead.

| Parameter | Reference baseline | Starting value |
|---|---|---|
| Session length S | 15 turns | 45 min (decided range 30–60) |
| Pods usable | only late in the session | any time (they are also checkpoints); whether sleeping early needs a limit is a tuning question |
| Time cost of a basic action (move a room, shoot, pick up, trade, craft) | 1 of 5 per turn | T / 5 = 12 s; walk speed set so one room + link ≈ 12 s |
| Time cost of sneaking a room, or using a room's function | 2 of 5 per turn | 24 s |
| Noise check for walking | once per entry into a room nobody is in | same; by-distance emission is a later refinement |
| Noise check for other actions | only a few specific actions | each action gets a loudness; start with those few at 1.0, the rest at 0 |
| Noise check outcomes | 10-sided die; faces are not in the rulebook text (from memory: 8 trace, 1 quiet, 1 danger) | 80 % trace on a random link, 10 % nothing, 10 % draws nearby creatures / traces every link |
| Threat pool at start | 1 empty, 4 smallest tier, 1 second tier, 1 apex, 3 standard + 1 per player | same |
| Threat pool change | one draw per turn, 15 over a session | one draw every S / 15 = 3 min, jittered ±30 % |
| Standard creatures aboard at once | 8 | 8, scaled by template size |
| Lair clutch at start | 5 | 5 |
| Creature attack rate when engaged | once per turn | every T / 2 (a turn has several player rounds; needs tuning first) |
| Fire: crew / creatures | 1 minor wound per own round / 1 injury per turn | per 24 s / per 60 s; no spread to start |
| Ship lost to fire or faults | the 9th marker of either kind, on a 21-room ship | more than 40 % of the template's rooms |
| Wounds | 3rd minor becomes a major; any wound after 3 majors kills | same |
| Hands / pack | 2 / unlimited | same |
| Loot per room / search | 1–4 (inferred) / see 2 keep 1 | same |
| Engines | 3, hidden state, 2 must work | same, 50 % each |
| Lifeboats | 2, 3, 4 boats for 1–2, 3–4, 5 players; 2 seats; all unlock on the first death | ⌈players / 2⌉ + 1 boats, 2 seats, same unlock |
| Weaknesses to discover | 3 per session | 3 |
| Ship size | 21 rooms (5 fixed, 11 always present, 5 drawn from 9) | template #1 has 8; grow toward ~16–20 |
| Players / roles | 1–5 / 6 | per template; per-player terms above scale |

**First measurement (2026-11-18, `cargo run --bin sim`, courier, 45 min).** With the baseline above (a check
on every entry) the first creature came aboard after about 35 seconds, because the ship has 8 rooms and four
of them have a single door. The prototype therefore starts from: walking makes a check with probability 0.3,
sneaking 0.08, and a trace lasts 60 s — first creature after roughly 2–4 minutes of walking, about 20 when
sneaking. The simulator also shows a shape problem, not a number problem: a crew that never stops walking is
never caught, and a sneaking crew is, because a creature is slower than a walker and faster than a sneaker.
Both need play by people; values live in `rust/src/rules/noise.rs` and `creature.rs`.

Not in the rulebook text (printed on cards, dice or the board), so Spacers needs its own first guesses: hit
chances per weapon and tier, creature toughness ranges, infection odds, scuttle length, creature attack effects,
event frequencies.

Calibration risk the owner already named: a random check per noise emission can feel arbitrary. Tools to tune
it: decay rate, the warning stage (the trace) before anything arrives, a short grace period after an arrival,
and loudness differences large enough that sneaking is a real choice.

## 6. Build order (approved 2026-11-15: thin slice first)

Tracked as checkboxes in `doc/ROADMAP.md`. Blocking M0 items: logging fix (issue 1), spawn validation and pod
queue (issues 3, 4), two-peer test (issue 17).

Every phase: rule logic in plain Rust types without `Gd<>`, unit-tested; server decides, clients request; hidden
data only via `rpc_id`; `netcode-change` checklist; Luna writes the feature spec in `doc/design/` first.

- **A — Ship template and model.** `ShipTemplate`, `ShipGraph` (rooms, corridors, decks, links), `RoomState`,
  `LinkState` (door, trace), RNG wrappers; area nodes reporting occupancy to a server-side `Ship` node;
  server-owned doors and the door console; one `request_interact` RPC as the interaction entry point; template
  id in lobby data; player cap from the template; lobby closes when the session starts. *Done when* host and
  client agree on doors and occupancy.
- **B — Thin slice: noise and one creature.** Noise emission from walking/sneaking, decay, traces, arrival near
  the player, one creature tier with host AI that hunts and persists, the simplest possible harm (hit → down)
  and return through a pod. No items, no hazards. **Purpose: find out early whether real-time noise feels
  right; calibrate §5 here.** Includes the first version of the balance simulator (below).
- **C — Time and hazards.** Session state machine (lobby → briefing → play → last stand → resolution), session
  clock, timed interruptible actions, fire and faults caused by misses, ship loss, known-type / unknown-status
  map with per-player memory, HUD.
- **D — Crew and items.** Wounds, pack and hands, item data, search, use, drop, give, craft, weapons with
  miss effects by type; room functions that need no threat.
- **E — The full threat.** Threat pool and its timer, tiers per template and level, ducts, lair (clutch and
  apex), strain, infection and scans; revisit phase B's numbers now that wounds and items exist.
- **F — Ends and goals.** Pods (save, place body, activate), lifeboats, course, comms and the message, scuttle,
  the last stand, landing states and staged resolution; goals dealt per peer for both modes.
- **G — Depth.** Roles and abilities, lab and weaknesses, remaining room functions, a second ship template
  (multi-deck), then mod loading.

**Balance simulator** (owner's idea, 2026-11-15): because the rules are plain Rust with a seeded RNG, a headless
runner can play thousands of sessions with scripted or randomised action policies and compare rule variants —
first use: the two parasite variants in §9.5. It measures outcomes, not fun; it narrows what playtests must try.

## 7. Content to invent (owner + Luna)

Setting and the reason crew cannot attack each other; bestiary; roles; items and recipes; major-wound list;
first-entry conditions; ship events; destinations; shared and private goal lists; room names and descriptions.

## 8. Risks

| Risk | Mitigation |
|---|---|
| Per-emission noise checks feel arbitrary | §5 calibration tools; phase D is the gate |
| Real time removes the thinking pauses the inspiration relies on | Long action durations and safe-ish rooms create natural pauses; the trace stage gives time to react |
| Host can read every secret (listen server) | Semi-co-op labelled friends-only; revisit triggers already in `ARCHITECTURE.md` |
| Client-authoritative movement | Server derives room from its own area detection and refuses actions from elsewhere; full validation stays deferred (issue 9) |
| Drifting too close to the reference | §0; Shiro checks content and parameters against it |
| Mods run foreign code and can desync peers | Content hash in lobby data; treat mod loading as its own late task with its own review |
| No automated two-peer test | A no-Steam ENet dev mode (parking lot) is worth doing before phase D |

## 9. The end of a session, and what is still open

### 9.1 End sequence (decided 2026-11-15)

1. **Session clock ends.** The ship continues to its target. Anyone outside a pod dies. Infected sleepers die.
2. **Wake-up, hours before landing.** What happens depends on what the crew did while awake:

| During the session the crew… | Before landing |
|---|---|
| never found the creatures, or went to sleep from the start | Lair and apex still active — **dead on arrival** |
| found them but did not destroy the clutch and the apex | Too many — **dead on arrival** |
| destroyed the clutch and the apex | **Last stand** against the stragglers: kill them or die |
| …or, in the last stand, hide and stay alive until landing | Alive at landing, creatures still aboard |

   In the last stand, items are **not where they were left** — things have moved. A dead player returns only
   if their body is put in a pod and the pod activated; a body placed but not activated is restored at arrival.
   Its length and the number of stragglers are to be measured in playtests.
3. **Landing.** If living creatures arrive, what matters is whether the danger was reported (9.2). Alive at
   landing with the danger reported is a win for every player who wants to return, the same as a won last stand.

Consequences: the lair (clutch + apex) is the central job of a session; comms matters in every mode; sleeping
early is never a way to win.

### 9.2 The message

**Decided (2026-11-15):**

- Messages are prepared in the communication room. Out of range they sit in an **outbox** that can be rewritten
  and whose history can be erased; nothing has left the ship.
- **Range depends on where the ship goes.** A session has one of several starts and one of several ends; each
  route passes its own relay hubs (buoys). The ship comes into range **late in the session**, when many
  creatures are already aboard, so sending is hard.
- **Buoys do not always work**, so even someone who knows every route cannot be sure when, or whether, a given
  contact will happen.
- **Sending needs an access card.** What the outbox and its history show is the card that was used, never the
  player.
- Message content has variants that depend on the mission. A warning only helps if the ship lands where it was
  addressed. In the last stand the ship can also send (9.1).

**Proposed rules, from a review against camping and against being obviously a traitor** (not yet decided):

| Rule | Stops |
|---|---|
| On each working contact the outbox is transmitted and that transmission is final. Contradictory transmissions read as chaos and put the target on alert. A transmitted message counts for its sender's goal whatever follows | "Last touch wins" |
| A route has several possible contacts, each buoy working or dead by a hidden roll. The bridge shows only the window in which contacts *may* happen, and only to whoever checks | Timing the one decisive moment |
| Working at the console is a noisy timed action, and a transmission is loud. Late in the session that draws creatures to comms; someone alone and mid-action is caught off guard | Standing in comms waiting |
| Close to the target — the last stand — the ship is in direct range: sends go out at once and are final | A run of dead buoys making a warning impossible |
| Outbox entries and history name the **card**, not the player. Cards are ordinary pack items — private, and they change hands | Reading the log to name the traitor |
| Reading, writing and erasing look the same from outside: same console, same duration, same sound | Watching someone at the console |
| Every player has honest reasons to use comms (queue the warning, check the outbox, mission-specific messages), and loyal goals also include messages that are not warnings | "Went to comms" or "a non-warning is queued" as proof |
| A course change is not announced; it is found by checking at the bridge | Naming whoever was last on the bridge |
| A successful transmission gives a ship-wide cue without content; a dead buoy gives none | Hiding that something was sent, while keeping what was sent deniable |

**Cards and access levels — under review (2026-11-15).** The first proposal (cards required, one outbox entry
per card) was rejected by the owner: it gives card holders too much. Reference check: the rulebook has no
access cards; any character in the comms room can signal (p.24), and doors are open / closed / destroyed,
never locked to a person (p.17, 25).

Variants compared:

| Variant | Who can send | Crowding at comms | Holder power | What gives a traitor away |
|---|---|---|---|---|
| A. No cards | Anyone | High, late | — | Being there |
| B. Card required, named cards | Holders only | Low | Too high — others have no say | The card, not the person |
| C. Card required, with levels | Holders; higher overrides lower | Low | Highest card decides | The card |
| **D. Card optional, levels buy speed, quiet and insight** | Anyone | Medium, in bursts | Moderate | Only what can be heard |

**Decided by the owner (2026-11-15), a form of D:**

- **No card:** the panel scans the player's face. It works, but takes time and makes noise.
- **With a card:** less noise, and the identity recorded is the **card's**, not the user's.
- **With the superior card:** can also override what is in a console, as long as it has not been sent.

**Proposed completion, second version** (not yet decided). The first version kept cards at posts across the
ship and made the superior card the captain's. The owner's objections stand: there is no reason a card would
not be by the pod; a captain who can lose their defining power before touching it is unworkable; and one
superior card tied to one known player makes the captain the standing suspect in every session.

One rule behind it: *rights belong to roles; a face proves who you are; a card carries its owner's rights for
whoever holds it.*

| | Face scan | A card | Force |
|---|---|---|---|
| Works on | Consoles; doors your own role may open | Consoles; doors the card's role may open | Doors only |
| Time / noise | Slow / loud | Quick / quiet | Slowest / loudest; the door ends up broken |
| Recorded as | You | The card's owner (personal card) or "command card" | Nothing |

- **Your card is in the locker by your pod.** Taking it costs nothing. Lockers are private: nobody else sees
  whether yours was full or empty.
- **Creatures have moved some of them** (owner's idea). Each session a hidden, random number of lockers — zero
  included — are torn empty, and those cards lie somewhere in the ship. This is the deniability engine: "mine
  was gone" is true for someone in most sessions and can be claimed by anyone in all of them.
- **A found card works for the finder** and is recorded as its owner. Cards are also on bodies.
- **The superior card belongs to nobody.** It is a ship's card, kept in one of a few known places or moved like
  the others. An override made with it is recorded as "command card" and points at no player. The captain's
  role may carry command rights by face — slow, loud and recorded as the captain — so the captain can never
  lose the role's power, and is not the automatic suspect when the card is used.
- **Revocation:** an owner can cancel their own card by face scan. It ends the framing risk and also the chance
  of ever using that card quietly — a real choice, and "why didn't you revoke?" is a fair question to ask.
- **Doors needing specific cards:** a few rooms per template are restricted to a role. That role opens them by
  face or card; anyone else needs that card or must force the door, which then stays open to creatures.
  Pod bay, comms and lifeboat bays are never restricted.

**Opening moves — the balance tool.** The first decision is now social, made in the pod bay:

| Player | First | Second | Third | Risk taken |
|---|---|---|---|---|
| Loyal, has card | Says so; gear | Bridge or scouting | Lair | None from cards |
| Loyal, locker empty, revokes | Says so; revokes by face | Gear | Carries on by face | Loud all session |
| Loyal, locker empty, keeps hoping | Says so; gear | Searches as they go | Uses it quietly if found | Can be framed until then |
| Hostile, has card, claims it was gone | Lies; gear | Uses own card "as someone else" | Comms or bridge | Asked to revoke; caught if seen using it |
| Hostile, finds another's card | Tells the truth about own | Search for moved cards | Uses the found one | Owner may have revoked |
| Captain, loyal or not | Same as the above | Command by face when it must be seen | Command card, if found, when it must not | Face use is on record |
| Anyone who finds the command card | Keeps quiet or announces it | — | — | Announcing makes them the target; hiding it makes them a liar if seen |
| Co-op | Take card; go | — | — | Cards only buy speed and quiet |

What should hold: nobody starts worse off for their role; every claim made in the pod bay is unverifiable; every
trace in a log has at least two innocent explanations. These rows are the first policies for the balance
simulator (§6).

Known weak spot: because contradictory transmissions alert the target, "nobody is warned" is a hard hostile
goal — it needs every contact controlled, the warning sent to the wrong place (course), or comms put out of
action. Goal lists should price it accordingly.

What the review cannot fix: the host can read everything (listen server); in very small crews elimination
alone points at the hostile player; two players can still hold comms together — which is a fight, not an
exploit.

### 9.3 Winning (decided 2026-11-15)

| Landing state | How it comes about |
|---|---|
| Clean | Last stand won; nobody infected |
| Carrying, warned | Creatures arrive; the right target was warned |
| Carrying, unwarned | Creatures arrive; no message, or it went elsewhere |
| Dead on arrival | Per 9.1 — the ship still lands, carrying |
| Elsewhere / lost | Course changed, or the ship scuttled or wrecked |

- **Co-op:** one for all. If anyone is alive at landing on Clean or Carrying-warned, everyone wins, the dead
  included; otherwise everyone loses.
- **Semi-co-op:** every player whose own goal is met wins. Players who want to return win on Clean or
  Carrying-warned if alive at landing. Hostile goals name another row; **a hostile goal that is completely
  fulfilled wins even if its player is dead.**

### 9.4 Replay and tension — design rules

Background (web check, 2026-11-15): access cards with levels, an all-access spare that everyone hunts, and
identity-forging cards for traitors are long-standing in station-crew games, and some communities restricted
or removed the all-access spare because it dominated rounds. Writing on social-deduction games agrees on two
things: repeated play by the same group always grows a meta, and fixed content goes stale while modular,
shuffled content keeps a game alive. No source answered the "power role becomes the standing suspect" question
directly; the rules below are reasoning, to be tested by simulator and playtest.

1. **No power is tied to a publicly known player.** (Command card belongs to nobody.)
2. **Every suspicious trace has at least two innocent explanations in every session.** (Moved cards, private
   lockers, found cards.)
3. **What is suspicious changes from session to session.** Shuffled per session: which cards were moved, role
   assignment, which goals are in play — including sessions with no hostile goal at all — route and working
   buoys, where the lair is, the ship template.
4. **Tension comes from hearing, not from reading.** Spatial audio of scans, card reads, forced doors, consoles
   and creatures. Proximity voice chat would multiply this and is worth planning for.
5. **The truth is shown at the end.** The resolution replays the logs with real names: who held which card,
   who sent what, who changed course. This is what a group talks about and why it plays again.
6. **Sessions are short enough to play twice** and restart from the same lobby with roles rotated.

### 9.5 Open points

1. **Parasite across death — two variants, to be decided by balance tests.** (a) The parasite dies after a
   timer in a dead body, so a late return is clean. (b) The parasite lives as long as its host and returns
   with them; the pod reports "unknown material" on return, giving the player a hint and a chance to act.
   First job for the balance simulator (§6).
2. **Message and card rules:** accept or change the second version in 9.2 (cards by the pod, some moved by
   creatures, ownerless command card, revocation, restricted rooms). Also: how many starts, ends and hubs; the
   chance a buoy works; whether at least one working contact is guaranteed before the last stand.
3. **Measurements:** last-stand length, straggler count and tiers, parasite timer, every value in §5.
4. **"Fully fulfilled"** for hostile goals: each goal needs a checkable definition when the goal lists are
   written (§7).
5. **Engine condition** as a hidden truth: decide after the first playtests.
6. **Dismemberment:** rough idea is 5–6 parts; discuss when it matters.
7. **Which weapon and attack types inflict what** on a miss.
8. **Rooms:** open points in `doc/design/ROOM_TYPES.md`.
9. **Art direction:** early concerns only — how unseen status and darkness look; how noise, traces and fire
   are shown.
