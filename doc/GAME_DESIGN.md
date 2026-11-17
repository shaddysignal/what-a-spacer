# Game design

Working notes on what Spacers is supposed to become. Owner: Luna (`.claude/agents/luna.md`).
Anything marked **Open** has not been decided by the project owner — do not implement it as if it had.

## Premise (from the repo)

- `godot/ideas`: "spaceship nemesis like gameplay".
- What exists: a Steam lobby of up to 10 players, each waking up in a life-support pod aboard one ship and
  walking between rooms through automatic doors.
- Rooms already drawn in `main.tscn`: Cabin, Control, Storage, Armory, Weaponsary, Life Support,
  Computer Warfare, Engine. A door-control console sits in Control (no logic yet).
- A hex tile set and `map_control.tscn` exist but are unused — an early board-style layout, superseded
  (see Decisions).

So the working reading is: a semi-cooperative survival game for a small crew on a damaged ship with a hostile
presence aboard — the genre of that board game, played in real time in 2D top-down.

## Originality rule

The reference rulebook (`doc/nemesis-rules.pdf`, untracked) is there for *inspiration* only — per the owner, not
even as a mechanics spec: not everything in a board game can or should be ported, and Spacers designs its own
systems. Everything a player sees or reads must be original:
setting, faction and creature names, characters, item and room names, event text, art, audio, scenarios.
Do not transcribe rule or card text from any rulebook into this repo, and keep reference PDFs untracked.

## Pillars (proposed — confirm or replace)

1. **Crew under pressure** — the ship is failing faster than the crew can fix it; priorities must be chosen.
2. **Uneasy cooperation** — shared survival, private goals. Trust is a resource.
3. **The ship is the board** — rooms have functions; doors, power and damage shape movement and risk.
4. **Readable sessions** — one sitting, drop-in via Steam lobby, clear end states.

## Open questions

| # | Question | Blocks |
|---|---|---|
| 10 | Parasite across death (two variants, by balance test); the proposed message and card rules (plan §9.2); engine condition as hidden truth; dismemberment; measurements — `doc/design/ADAPTATION_PLAN.md` §9.5 | End state, pods |
| 7 | Room details — `doc/design/ROOM_TYPES.md` → Open | Room systems |
| 8 | Art direction beyond Kenney placeholders | Polish |

## Decisions

Record decisions here as `YYYY-MM-DD — decision — reason`, and remove the matching open question.

- 2026-11-15 — **Reference rulebook is inspiration only.** Not a mechanics spec; Spacers designs its own systems.
- 2026-11-15 — **Inspiration means processes, not parameters.** Sharpens the line above: the reference may
  inspire *what kinds of things happen*; their form is Spacers' own. Not a systems port either. The reference's
  quantities may be used as **starting values** for a first, roughly balanced variant; from there every
  parameter is the game's own and is set by playtest.
- 2026-11-15 — **Real time** (was question 1). No turns and no hidden turn structure. Walking and other actions
  emit noise, and noise drives the threat. The per-emission random check is accepted as an implementation
  reality that needs calibration.
- 2026-11-15 — **Both co-op and semi-co-op (private goals) will be built** (was question 2); order is not
  important. Goals are always dealt per peer so both modes share plumbing.
- 2026-11-15 — **Player limit depends on the ship, not on pods** (was question 4). Pods are spawn points that
  free up once the occupant leaves; the old lobby maximum of 10 was a placeholder. Each ship states the player
  range it supports; the hard ceiling is whatever the netcode sustains — this is not an MMO.
- 2026-11-15 — **Ships are templates** (answers most of question 5). Several ship templates ship with the game,
  and the design must allow custom ones, and other custom content, through mods. Templates are authored
  (normally by a person) and should read as a believable ship; generated or deliberately non-human layouts are
  not planned but not ruled out.
- 2026-11-15 — **The threat** (was question 3). One life form to start. Which tiers appear depends on the ship
  and the level. Creatures appear near players, attracted by noise; once aboard they persist even if the player
  dies or escapes, and move as creatures would, ducts included. The host's AI controls them — one more thing a
  cheating host could abuse (see `doc/ARCHITECTURE.md` → "Decision: listen server"). Automatic doors open for
  creatures as for players; there is no identity check.
- 2026-11-15 — **The ship does not fail on its own.** Systems break only as a consequence of creatures (an
  attack on a player that misses damages the room) or of what players do.
- 2026-11-15 — **Free space with defined rooms and corridors** (closes question 5). The hex map was an early
  board-style layout; ships are laid out in free 2D (or later 3D) space. Corridors are places, not just links.
- 2026-11-15 — **The crew knows the ship.** Room types are known from the start (optionally after a short
  remembering delay); a room's current status is not known until seen.
- 2026-11-15 — **Room types are catalogued first** (`doc/design/ROOM_TYPES.md`); specific ships — default or
  mods — or an automated process with placement and connection properties follow from that list.
- 2026-11-15 — **Session and end** (part of question 6). 30–60 minutes. At the end the ship continues to its
  target; everyone outside a pod dies, everyone in a pod lives subject to alien presence. Both exits (pods and
  lifeboats) exist. No joining a session in progress.
- 2026-11-15 — **Resurrection in every mode.** A dead character returns if the body is brought to a pod; if
  dismembered, all parts are needed. It works like a checkpoint: the character comes back as of the last time
  they were in a pod.
- 2026-11-15 — **Ships can have several decks.** Players can go up and down.
- 2026-11-15 — **Ship automation is simple.** Shut and static while the crew sleeps; once the crew is awake all
  movement counts as legitimate, so automatic doors open for creatures too. Nothing is simulated before waking.
  How the creatures got aboard is horror setup (e.g. a pickup mission), not something the systems must explain.
- 2026-11-15 — **Players' misses damage the ship too**, like creatures' misses; what is inflicted depends on
  the weapon type.
- 2026-11-15 — **Arrival.** Sleepers are safe in their pods — creatures do not touch pods until wake time —
  except the infected. Creatures left alive arrive with the ship, so sleeping early brings them to the target
  rather than threatening the sleeper. The aftermath may become part of the game; needs analysis.
- 2026-11-15 — **What a pod saves.** Knowledge and skills only (no skills exist yet); never items, so nothing
  duplicates. Returning from death costs nothing: it needs the whole body in a pod and a point to restore the
  mind from — the start of the session or a later save. Supersedes "as of the last time they were in a pod"
  for items and condition in the resurrection decision below.
- 2026-11-15 — **Winning.** Co-op: all or none, decided by whether the creatures are alive. Semi-co-op: every
  player who fulfils their own goal wins.
- 2026-11-15 — **No external conflict.** The ship does not fight anything outside.
- 2026-11-15 — **Last stand before landing.** Sleepers wake hours before landing and either kill the remaining
  creatures or die. It only happens if the crew discovered the creatures. Destroying the eggs and the queen-type
  creature during the session leaves only stragglers for it; otherwise the crew is dead on arrival. Sleeping
  from the start is dead on arrival. For those who hide and survive until landing, what matters is a message
  sent beforehand, or the target is not ready for the people and creatures arriving. (Answers the aftermath
  question in the "Arrival" decision below.)
- 2026-11-15 — **Course.** The ship may be on a random course after wake-up, so reaching the right target is
  everyone's task — except in special semi-co-op variants.
- 2026-11-15 — **Knowledge saved by a pod** is, until skills exist, the character's map memory: last seen
  status of rooms and what was learned by checking.
- 2026-11-15 — **Return from death** is always available. It takes the whole body in a pod *and* activating
  the pod; a body placed but not activated is restored at arrival. What happens to a parasite is **not
  decided**: either it dies after a timer in a dead body, or it lives as long as its host and returns with
  them, with the pod warning of "unknown material". To be settled by balance testing, possibly with generated
  variations of player actions.
- 2026-11-15 — **Not discovering the creatures** means death on arrival: the queen and the nest are still active.
- 2026-11-15 — **Last stand details.** Items have moved by then. Its length and the number of creatures are to
  be measured.
- 2026-11-15 — **The message.** Sent from the communication room, before or during the last stand. Its content
  varies with the mission; it can be overwritten and the sending history erased. To stop a warning a player
  must get there first, or make the arrival location differ from the message's target, unless stated otherwise.
- 2026-11-15 — **Comms range.** Messages wait in an outbox (rewritable) until the ship is in range of a relay.
  Range depends on where the ship goes: there are several starts and several ends, and so several relay hubs.
  Buoys do not always work, so the limited set of routes still does not tell when a contact happens. The ship
  comes into range late in the session, when many creatures are aboard. Requirement: a player must not be able
  to camp comms, nor be clearly identifiable as a traitor by using it — proposed rules in
  `doc/design/ADAPTATION_PLAN.md` §9.2.
- 2026-11-15 — **Access: face, card, superior card.** Without a card a panel scans the player's face: it works
  but costs time and noise. With a card there is less noise and the identity recorded is the card's. The
  superior card can override what is in a console if it has not been sent. Access level matters; cards are not
  visible to other players; holders must not end up with too much; spatial audio and panels are how players
  learn what is going on. Balance is to be worked out by planning what each kind of player does first, second
  and third. Owner's later points: cards should be by the pods, the captain must not be able to lose
  the role's power or become the standing suspect, creatures may have moved some cards, and replay value and
  tension during play are what matter most. Proposed completion (second version) and replay rules:
  `doc/design/ADAPTATION_PLAN.md` §9.2 and §9.4.
- 2026-11-15 — **Winning, completed.** Co-op: one survivor wins for all. Semi-co-op: a hostile goal that is
  fully fulfilled wins even if the player is dead. Goals are judged on the state at landing (plan §9.3).
- 2026-11-15 — **Build order approved:** thin slice first — noise and one creature right after the ship model
  (`doc/ROADMAP.md`).
- 2026-11-15 — **Reporting the danger wins.** Players who hide and survive the last stand can still report the
  danger if they reach comms. Alive at landing with the danger reported is a win for every player who wants
  to return.
- 2026-11-15 — **Multiplayer stays a Steam listen server** (one player hosts, others connect through
  `SteamMultiplayerPeer`). No dedicated/central server for now — it works, costs nothing to run, and fits
  friends-first play. Accepted limit: the host's machine holds all state, so a hostile host can cheat or read
  hidden information, and the session ends when the host leaves. This matters for design question 2: private
  objectives are only as secret as the host is honest. Full record, revisit triggers and the rules that keep a
  later move cheap: `doc/ARCHITECTURE.md` → "Decision: listen server".

## Feature specs

One section (or file under `doc/design/`) per feature once it is concrete enough to build: goal, player-facing
rules, state that must be networked and who owns it, UI, acceptance criteria.

- `doc/design/ADAPTATION_PLAN.md` — revised 2026-11-15 to follow the decisions above. Which processes of the
  reference inspire Spacers and what form each takes in real time, ship templates, parameters with starting values,
  detail on each open question, the end-of-session rules, and the approved build order.
