---
id: "1436"
title: The gathering of the beasts you missed
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1279", "1280"]
nick_input: answer-first
completed:
---

# 1436 — The gathering of the beasts you missed

## Context

Ticket 0087 (2026-11-30, `docs/design/beasts.md`, *Beasts you never
reached*): a legendary beast you never reached before its act locked
behind you, or one the rival column took, isn't lost. **Every missed
beast waits in one late-game place**, a gauntlet of them, and their parts
forge at the final tier. Nick chose this "for now" because it needs no
writing ("we're writer bound rn we will use D but might revisit and do F
or G later"), and on where it is:

> "none of these, post game is worthless, writer doesnt need to decide
> gameplay, and near the door is weird. some other placement. but we can
> decide in act 3."

So the place is Nick's, asked when Act 3's world map is designed: not
after the game ends, not beside the Door, and not left to the writer.

## Nick input

**Answer first:** where the gathering is, asked with mockups on Act 3's
world map once it exists (`ask-nick`). Also ask then: one battle with
every missed beast at once, or one after another; whether the player can
leave and come back; what if no beast was missed (the place stays shut).
Built and verified by tests and the bots after that.

## Scope

**In:**
- The gathering's node on Act 3's world map, opening once Act 3 is
  reached, holding every beast whose hunt ended missed (1279's outcome).
- Its battle(s), with the missed beasts at Act 3's level and the final
  tier's materials (1099).
- Test data on the test world map.

**Out (do not do):**
- Act 3's map itself and its story.
- Bound beasts in story battles, or beasts feeding the final fight (the
  options Nick may revisit: a new decision ticket if he does).

## Implementation steps

1. Read `beasts.md`, `world-structure.md`, 1279's hunt state and 1280's
   beast.
2. Ask Nick the place and the questions above.
3. Build the node, its battle(s) and their tests; play them with the bots.
4. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] A missed beast (an act locked with its hunt open, or the column
      taking it) waits at the gathering, tested.
- [ ] The gathering's battle(s) land in their bands for the bots.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- Hunt outcomes feeding the gathering (core): an act locking, the column
  arriving, a beast beaten (never there).
- The gathering's node opening only with a missed beast (world map).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
