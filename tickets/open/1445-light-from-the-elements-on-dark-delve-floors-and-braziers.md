---
id: "1445"
title: "Light from the elements on dark delve floors, and braziers"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1091", "1278"]
nick_input: none
completed:
---

# 1445 — Light from the elements on dark delve floors, and braziers

## Context

Dungeon delves' floors are dark: each unit sees 2 tiles, units in the
dark are hidden, and enemies see by the same rule (`docs/design/delves.md`,
*The dark*; built by 1278). 0088 left light from the elements to 0085
(Nick: "forget elemental interactions, and note that 0085 should handle
them"). 0085 decided it on 2026-12-01 (`docs/design/magic.md`, *Element
states on tiles* → *Light on dark floors*), Nick choosing "Fire lights,
water puts out":

- A burning tile lights the tiles within 2 of it while it burns.
- A charged tile lights the tiles within 1 while it lasts.
- Water or Ice on a burning tile puts its light out with its fire.
- Some floors have unlit braziers: Fire on one lights it for the rest of
  the visit, and it lights the tiles within 3.
- Frozen ground doesn't glow. Enemies see by the same light.

1091 builds the tile states (burning, charged) and 1278 the dark and
sight. This ticket joins them.

**2026-12-03, 1278:** sight is `BattleState::visible_to_with` in
`crates/core/src/battle/sight.rs` (each unit's circle, the side's
units together); lit tiles join it there, and the AI, the bots, the
refused attacks (`CommandError::Unseen`) and the screen's dark
(`screens/battle/dark.rs`) all follow. 1458 asks the tactics kit for a
per-tile light: if it lands first, the lit tiles' look uses it.

## Nick input

None: the rules are decided (0085). A brazier's picture comes from the
bought or free art under ADR-0013. If none fits, ask Nick with
`ask-nick` and a picture-look mockup before drawing anything. Nothing
after merge: verified by tests, `cargo shuyi frame-png` pictures and the
bots.

## Scope

**In:**
- The lit tiles on a dark floor are those every unit sees, plus those
  each burning tile, charged tile and lit brazier lights. Both sides use
  them (the AI and the bots read the same rule as 1278).
- A brazier on a floor: a blocking tile, unlit at the start. A Fire
  tile cast or a Fire hit on it lights it for the visit. Generated
  floors (1277) place 0–2 of them (*tunable*).
- The look: lit tiles in the scene, painted by every map skin
  (ADR-0038); a lit brazier's picture.

**Out (do not do):**
- Light outside delves (night story battles stay a look:
  `crates/content/src/lighting.rs`).
- Units that carry light (a torch item). Not decided; a `00xx`-style
  decision if a map needs one.

## Implementation steps

Expected size (ADR-0092): about **250 production lines**: `core` ~150
(the lit set beside 1278's sight), the scene and skins ~80, the generator
~20. Comparable: 1278's sight. PR about 900.

1. Read `magic.md` (*Light on dark floors*), `delves.md` (*The dark*),
   and 1278's and 1091's code.
2. The lit set: 1278's sight union the light of each state and brazier,
   in one function both sides and the scene read.
3. Braziers: a tile kind in the floor generator and the battle file;
   lit by a Fire cast or hit through 1091's `react`.
4. The scene shows lit tiles; each skin paints them.
5. A `frame-png` picture of a burning tile lighting an enemy on a dark
   floor, cropped to the panel (ADR-0118).

## Acceptance criteria

- [ ] `a_burning_tile_lights_two_tiles_while_it_burns`,
      `a_charged_tile_lights_one_tile`,
      `water_on_a_fire_puts_its_light_out`,
      `a_lit_brazier_lights_three_tiles_for_the_visit`,
      `enemies_see_by_the_same_light`.
- [ ] A snapshot of the scene's text on a dark floor with a burning tile.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lit set.
- Property: a replay gives the same events twice.
- Snapshot: the scene.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
