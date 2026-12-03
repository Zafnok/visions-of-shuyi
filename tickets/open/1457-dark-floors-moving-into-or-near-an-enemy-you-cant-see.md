---
id: "1457"
title: "Dark floors: moving into or near an enemy you can't see"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1278"]
nick_input: decision
completed:
---

# 1457 — Dark floors: moving into or near an enemy you can't see

## Context

1278 made delve floors dark (`docs/design/delves.md`, *The dark*): each
unit sees 2 tiles, units in the dark are hidden, and a side can't attack
what it can't see. Two moments of a move aren't settled by 0088, and
1278 left both as they fell out of the rules (*Claude's starting
rules*, listed in its Completion notes):

1. **A move through a hidden enemy.** The move range is worked out
   with every unit in place, as on a lit map, so a hidden enemy's tile
   is a hole in it: no unit is shown, but a tile the unit can't reach
   is a hint of where one stands.
2. **Peeking.** A move isn't made until its action is picked: while the
   action menu is open the unit stands at the end of its path and sees
   from there, so enemies near that tile show, and Cancel takes the
   move back. A player can look round a corner for free.

How other games do it:

- **Fire Emblem** (fog of war maps): the range is drawn as if the dark
  were empty; a unit whose path runs into a hidden enemy stops on the
  tile before it and its turn ends. A move that shows enemies can't be
  undone.
- **Advance Wars** (fog of war): the same stop, shown as "Trap!"; the
  unit loses its action.
- **XCOM**: moving is committed at once; a move that reveals enemies
  stops nothing, but the enemies get a free move ("scamper").

## Nick input

**Decision** (ask with `ask-nick`, before building): what happens when a
move runs into a hidden enemy, and whether a move that shows enemies can
be taken back. Options: Fire Emblem's (stop before it, turn over, no
undo once seen), Advance Wars's (stop, lose the action), keep 1278's
(the range's hole, free peeking), or describe your own.

## Scope

**In:**
- The rule Nick picks, in `core` (the move command and its events), the
  battle screen's range and walk, the AI and the bots (they already see
  only what their side sees: 1278).

**Out (do not do):**
- Light sources (1445).

## Implementation steps

1. Ask Nick (`ask-nick`), recording the answer in `delves.md`.
2. Build it: the rule in `core` (`crates/core/src/battle/sight.rs`,
   the move's validation), the range the screen draws, the walk and a
   banner if the answer has one.

## Acceptance criteria

- [ ] The decision is in `docs/design/delves.md`.
- [ ] Tests show the picked behaviour for a path through a hidden enemy
      and for a move that shows one.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the move through a hidden enemy; a move that shows one.
- Property: random play on dark floors stays valid.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
