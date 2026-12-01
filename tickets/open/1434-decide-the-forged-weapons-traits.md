---
id: "1434"
title: "Decide: the forged weapons' traits"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1434 — Decide: the forged weapons' traits

## Context

Ticket 0087 (2026-11-30) decided forging (`docs/design/weapons-and-items.md`,
*Forging*): a beast's materials forge a base weapon into one with
**traits**, each a thing the weapon does, never a bare number; Iron and
Steel hold one trait, the next tier two, the top tier three; a beast's
element comes on top. Nick on the list:

> "this needs its own design ticket, we're asking too many questions in
> one ticket. You can start that design ticket with this list and we can
> grow or cut as we work thru that ticket."

And earlier (2026-11-16): "we shouldnt go overboard with [traits] or else
we turn from SRPG to looter".

The list 0087 showed him (numbers tunable):

1. **Rime:** a hit leaves frost on the target's tile (water freezes;
   frost's rules are 0085's).
2. **Ember:** a hit sets the target's tile alight (grass and forest burn).
3. **Shove:** a hit pushes the target one tile away, if the tile is free.
4. **Reach:** a melee weapon also strikes at range 2.
5. **Beastbane:** effective (×2 might) against beasts' parts.
6. **Sunder:** a hit lowers the target's Def by 3 until the end of its
   next phase.
7. **Leech:** the wielder heals a quarter of the damage dealt.
8. **Riposte:** when attacked, strikes first (like FE's Vantage).
9. **Mark:** the target is easier to hit (+15 hit for everyone) until its
   next phase.
10. **Swift Step:** after attacking, the wielder can move 2 more tiles
    (like FE's Canto).
11. **Far Counter:** counters at range 1–2.
12. **Hush:** the target can't counter this attack.

## Nick input

**Decision** (`ask-nick`): grow or cut the list, and settle each trait's
numbers and limits as player situations with an example. Check each
against what exists (weapon kinds' own traits, Combat Arts, skills,
0085's element states, 0086's timing) so no trait copies one, and against
the slots by tier (which traits stack, which may share a weapon). Mockups
where a trait shows on screen (the forecast, the unit info).

## Scope

**In:**
- The trait list and each trait's rule in `weapons-and-items.md`,
  *Forging* (*Traits*), every number *tunable*, with Nick's words.
- Which traits a weapon kind can take, if any limit (a bow with Reach?).
- Bring 1099 (forging's rules), 1275 (the forge screen) and 1276 (the
  grinder bot) in line.

**Out (do not do):**
- Building anything (1099).
- The beasts' materials and which beast gives which trait (each beast's
  content ticket, 1280 for the frost wyrm).

## Implementation steps

1. Read `weapons-and-items.md` (*Weapon types and traits*, *Forging*),
   `combat-arts.md`, `progression.md` (*Skills*), `magic.md`, `beasts.md`,
   and 0085's and 0086's answers.
2. Run the questions with `ask-nick`.
3. Write the docs and the follow-up changes, and move this ticket to
   `done/` in the same PR.

## Acceptance criteria

- [ ] `weapons-and-items.md` has the trait list with Nick's words and
      each trait's rule.
- [ ] 1099, 1275 and 1276 match the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
