---
name: track-progress
description: Record a finished change in the Spacers project docs — `doc/PROGRESS.md` log, status table and known issues, `doc/ROADMAP.md` checkboxes, and `doc/ARCHITECTURE.md` when structure moved — or produce a status summary. Use at the end of every change that alters behaviour, structure or plans, and when asked "where are we?".
---

# Keep the ship's log

Docs live in `doc/`. They must describe the repository as it is; check the code or `git diff` before writing
any claim.

## After a change

1. **See what actually changed**: `git status --short`, `git diff --stat` (and `git log --oneline -5` if it was
   committed).

2. **`doc/PROGRESS.md`**
   - Set `Last updated:` to today's date (absolute, `YYYY-MM-DD`).
   - Prepend one line to **Log**:
     `YYYY-MM-DD — <who> — <what changed> (<main files>) — <how it was verified>`
     Verification is stated literally: `cargo test`, `read only`, `host+client in-game by owner`, `not verified`.
     Agents cannot launch the game, so an in-game claim needs a human behind it.
   - **Status at a glance**: change a row's state only if the change earned it. ✅ needs real verification;
     otherwise 🟡 or ❓.
   - **Known issues**: delete rows that are fixed (the log line says which number). Add newly found problems
     with the next unused number — never renumber, other docs and skills refer to these numbers.

3. **`doc/ROADMAP.md`**
   - Tick the item (`- [x]`) and append the short commit hash if there is one.
   - Work that was not on the roadmap: add it under the milestone it belongs to, already ticked.
   - New ideas discovered along the way go to **Parking lot**, not into a milestone.

4. **`doc/ARCHITECTURE.md`** — only if structure changed: a Rust class, scene, autoload, group, physics layer,
   input action, dependency, or the multiplayer model. Edit the affected row/section; do not append history.

5. **`doc/GAME_DESIGN.md`** — only for design decisions made by the owner: add to **Decisions** with the date
   and reason, and remove the answered open question.

6. **`CLAUDE.md` / `README.md`** — only if a command, path, requirement or "easy to get wrong" rule changed.

Docs go in the same commit as the change they describe.

## Status summary ("where are we?")

Read `doc/PROGRESS.md` and `doc/ROADMAP.md`, cross-check against `git log --oneline -15`, then answer in this
order:

1. Current milestone and how many of its items are done.
2. What changed since the last log entries (flag commits that have no log line — and add the lines).
3. Top open issues by severity.
4. What is next, and what is blocked on an owner decision (open questions in `doc/GAME_DESIGN.md`).

## Drift audit (occasionally, or when something looks off)

- Every file named in `doc/ARCHITECTURE.md` exists: check the paths with `ls`.
- Every `mod` in `rust/src/lib.rs`, autoload in `godot/project.godot` and scene in `godot/scenes/` appears in
  `ARCHITECTURE.md`.
- Each known issue still reproduces by reading the cited code.
- Commands in `CLAUDE.md` still run.

Fix what the code settles; list what it does not as questions for the owner.
