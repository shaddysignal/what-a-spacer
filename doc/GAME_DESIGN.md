# Game design

Working notes on what Spacers is supposed to become. Owner: Luna (`.claude/agents/luna.md`).
Anything marked **Open** has not been decided by the project owner — do not implement it as if it had.

## Premise (from the repo)

- `godot/ideas`: "spaceship nemesis like gameplay".
- What exists: a Steam lobby of up to 10 players, each waking up in a life-support pod aboard one ship and
  walking between rooms through automatic doors.
- Rooms already drawn in `main.tscn`: Cabin, Control, Storage, Armory, Weaponsary, Life Support,
  Computer Warfare, Engine. A door-control console sits in Control (no logic yet).
- A hex tile set and `map_control.tscn` exist but are unused — purpose **Open** (ship layout on hexes? a separate
  star/sector map?).

So the working reading is: a semi-cooperative survival game for a small crew on a damaged ship with a hostile
presence aboard — the genre of that board game, played in real time or turns (**Open**) in 2D top-down.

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
| 1 | Real-time (current click-to-move) or turn/round based? | Everything in M2+ |
| 2 | Purely co-op, or hidden personal objectives / traitor play? | Objectives, UI, netcode secrecy |
| 3 | What is the threat (creatures, ship failure, both), and who controls it (AI on host)? | Enemy work |
| 4 | Player count target (lobby allows 10; ship has 6 pods) | Spawning, balance |
| 5 | Ship layout: hand-drawn polygons (now) or hex tile map (`map_control`)? | Level work |
| 6 | Win / lose conditions and session length | M3 |
| 7 | What does each room do? | Room systems |
| 8 | Art direction beyond Kenney placeholders | Polish |

## Decisions

Record decisions here as `YYYY-MM-DD — decision — reason`, and remove the matching open question.

- 2026-11-15 — **Reference rulebook is inspiration only.** Not a mechanics spec; Spacers designs its own systems.
- 2026-11-15 — **Multiplayer stays a Steam listen server** (one player hosts, others connect through
  `SteamMultiplayerPeer`). No dedicated/central server for now — it works, costs nothing to run, and fits
  friends-first play. Accepted limit: the host's machine holds all state, so a hostile host can cheat or read
  hidden information, and the session ends when the host leaves. This matters for design question 2: private
  objectives are only as secret as the host is honest. Full record, revisit triggers and the rules that keep a
  later move cheap: `doc/ARCHITECTURE.md` → "Decision: listen server".

## Feature specs

One section (or file under `doc/design/`) per feature once it is concrete enough to build: goal, player-facing
rules, state that must be networked and who owns it, UI, acceptance criteria.
