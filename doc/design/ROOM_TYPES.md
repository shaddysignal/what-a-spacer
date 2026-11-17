# Room types

Status: **draft catalogue, 2026-11-15.** Records which kinds of room the design needs and the properties a ship
must satisfy, so that either a person authoring a ship template (default or mod) or a later automated process
can work from the same list. Names are working names; player-facing names and text are written per template.
Background: `doc/design/ADAPTATION_PLAN.md` §3–§4.

Players know the ship: every room's **type is known** from the start (optionally after a short "remembering"
delay following wake-up). What is not known until someone sees it is a room's **status**: fire, fault, loot
left, door states, creatures, and overlays such as a lair.

## Places

A ship is free space divided into defined places, on one or **several decks** (players can go up and down).
Rooms and corridors are real spaces that players and creatures can stand in.

| Place | Notes |
|---|---|
| Room | Has a type and usually a function used at an interaction point |
| Corridor | Connects rooms; no function; doors sit where a corridor meets a room; noise is made and heard here too |
| Vertical link | Stairs, ladder or lift between decks; behaves like a corridor, may have doors or hatches |
| Duct network | Creature-only. Reached through grates placed in rooms and corridors |

## Types

Need: **R** required in every ship, **O** optional. Zone and connection columns are constraints for authors and
for any generator. "Tpl #1" is the current `main.tscn`.

| Type | Function (process) | Need | Count | Zone | Connections | Tpl #1 |
|---|---|---|---|---|---|---|
| Pod bay | Spawn; saving knowledge; return from death; sleeping through arrival | R | 1 (pods ≥ smallest supported crew) | central | ≥ 2 exits | Life Support |
| Bridge | Check / set course (the ship may wake on a wrong one); ship-wide information | R | 1 | fore | may be a dead end | Control |
| Engine room | Check / service an engine | R | 1–3 (one per engine, or one shared) | aft | not adjacent to bridge | Engine |
| Lifeboat bay | Leave the ship | R | ≥ 1, start 2 | hull | apart from each other; not adjacent to pod bay | — |
| Medbay | Treat wounds; scan and cure infection (or split into medbay + surgery) | R | 1 | mid | — | — |
| Reactor | Start / stop scuttle | R if scuttle is in | 1 | aft or mid | far from lifeboat bays | Weaponsary (proposed) |
| Door control | Open / close / lock doors remotely | O | 1 | any | — | console in Control |
| Hatch control | Lock / unlock lifeboats | O | 1 | any | not adjacent to a lifeboat bay | — |
| Surveillance | See the current status of a chosen room without going there | O | 1 | any | — | Computer Warfare (proposed) |
| Fire suppression | Put out a fire remotely; drives creatures out of that room | O | 1 | any | — | — |
| Airlock control | Vent a sealed room | O | 1 | hull | — | — |
| Comms | Send the warning message before landing; other signals (goals) | R | 1 | fore or mid | — | — |
| Lab | Study specimens to learn weaknesses | O | 1 | mid | — | — |
| Quarters | Rest: faster recovery | O | 1–2 | mid | — | Cabin |
| Storage | General loot | O | 1–2 | any | — | Storage |
| Armory | Military loot; weapon upkeep | O | 1 | any | — | Armory |
| Workshop | Technical loot; crafting bonus | O | 1 | aft or mid | — | — |
| Galley / washroom | Minor recovery; clean off contamination | O | 0–2 | mid | — | — |

## Status overlays (not types)

Unknown until seen, placed at session start or caused during play.

| Overlay | Effect | Constraint |
|---|---|---|
| Lair | Where the threat grows from; holds the clutch and is home to the apex; cannot be searched. Destroying both is what makes the last stand winnable | Far from the pod bay; never the pod bay, bridge or a lifeboat bay |
| Fouled | Entering marks you so the threat finds you more easily | Not a required room |
| Initial damage | Fire or fault already present when the session starts | Budget per template |

## Ship-level rules

- Every room and corridor is reachable on foot from the pod bay with all doors open.
- At least two door-separated routes between the pod bay and each lifeboat bay.
- Grates in enough places that no area is safe from the ducts (share per template).
- Every deck is reachable from every other by at least two vertical links.
- A template states: supported player range, session length, creature tiers in use, engine and lifeboat counts,
  loot and initial-damage budgets, and which types are present.

## Open

- The ship fights nothing outside (decided 2026-11-15), so Weaponsary and Computer Warfare are not ship guns or
  electronic warfare. Confirm the proposed types above (reactor, surveillance) and whether the rooms are renamed.
- Which functions with no room in template #1 (lifeboat bays, medbay, comms, reactor) get new rooms and which double
  up in existing ones.
- One interaction point per room, or several objects.
