---
id: "1439"
title: "Element marks on units and the pair reactions (melt, vaporize, overload, frozen, charged, brittle, swirl)"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1091"]
nick_input: none
completed:
---

# 1439 — Element marks on units and the pair reactions

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*An element left on a unit*) decided that an elemental hit leaves its
element on the target, like Genshin Impact (Nick: "Yes, like Genshin"),
and that a second, different element reacts with it. One unit sets the
combo up and another sets it off. 1091 builds the elements and the tile
layer; this ticket adds the marks and their table of pairs. The look of
a mark and the forecast's line are 1440's.

## Nick input

None. The rules are decided (0085). Verified by tests and the bots.
How the pairs feel goes in the Completion notes, under `### For the Act
1 playtest (1064)`.

## Scope

**In:**
- A mark on a unit: one element, until the end of the unit's next phase
  (*tunable*); the same element renews it; an absorbed hit leaves none;
  a unit on a wet tile counts as marked with Water.
- The pair table from data (`assets/data/elements.ron`, 1091's file):
  melt and vaporize (×1.5), overload (5 to the 4 tiles around and a push
  of 1), ignite (+5, and the tile catches fire on forest or oily
  ground), frozen (rooted next phase), charged (half the damage jumps to
  Water-marked units within 2), brittle (Def −3 until the end of the
  target's next phase), washed off (Water + Oil), swirl (Wind spreads
  the mark to the units on the 4 tiles around), and an Oil mark's Mov −1.
- The order: the unit reaction first, then 1091's tile reaction; a
  multiplier on the damage after mitigation, before crit, rounded down;
  Weak's ×3 might still applies under it.
- The numbers in `AttackPreview` (`crates/core/src/battle/arts.rs`), so
  the forecast (1440) and the AI's scoring see a reaction's damage.

**Out (do not do):**
- The look of a mark, the forecast's words, the unit info line (1440).
- Innate elements on arts (1441). Until then, only spells strike with an
  element.

## Implementation steps

Expected size (ADR-0092): about **450 production lines** in `core`,
~80 in `content`. Comparable: 1091's reaction layer and `TimedMods`. PR
about 1,300 with tests and this file.

1. Read `magic.md` (*Element states on tiles*), and 1091's
   `crates/core/src/element.rs`.
2. `Unit` (or the battle's per-unit state) gets `mark: Option<(Element,
   expires: Phase)>`; saved, so raise `SAVE_VERSION` and regenerate the
   golden saves (`crates/core/tests/it/save_format.rs`).
3. The pair table in `elements.ron` and its loader; the content check
   refuses an unknown element or effect.
4. In `clash`: before damage, read the defender's mark (or its tile's
   Water) and apply the pair's multiplier or effect; after
   `CombatResolved`, set or use up the mark and run 1091's `react`.
   Events: `Event::Marked { unit, element }`, `Event::MarkReacted { unit,
   pair }`, `Event::MarkExpired`; damage and pushes through the
   existing events.
5. Marks expire at the end of the marked unit's next phase, in unit
   order.
6. `AttackPreview` carries the reaction (which pair, the damage with the
   multiplier, who else is hit).
7. The bots: `cargo xtask playtest` on Act 1; the bands hold, since no
   built battle has an elemental attacker beyond Fire and Ice spells
   (say so if one moves).

## Acceptance criteria

- [ ] One test per pair, e.g. `fire_on_an_ice_marked_unit_melts_for_one_and_a_half`,
      `lightning_on_a_water_marked_unit_jumps_to_marked_units_within_2`,
      `wind_swirls_a_mark_to_the_four_units_around`.
- [ ] `a_unit_on_a_wet_tile_counts_as_marked_with_water`.
- [ ] `an_absorbed_hit_leaves_no_mark`, `the_same_element_renews_a_mark`,
      `a_mark_ends_with_the_units_next_phase`.
- [ ] `the_unit_reaction_comes_before_the_tile_reaction`.
- [ ] `AttackPreview` holds the reaction's damage.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the pair lookup; the multiplier's rounding.
- Property: a replay gives the same events twice; a unit holds at most
  one mark.
- Bots: Act 1's bands hold.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
