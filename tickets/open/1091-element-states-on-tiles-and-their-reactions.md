---
id: "1091"
title: "Element states on tiles and the reactions of spells and elemental hits with them"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0085"]
nick_input: answer-first
completed:
---

# 1091 — Element states on tiles and their reactions

## Context

Nick's search for the game's storefront hook (2026-11-16) chose legendary
beasts at the bottom of dungeon delves, on top of three battle systems
that make the enemy's turn the exciting part (0085–0088, 0772,
1091–1099, 1275–1281). This is the first. 0085 decided it on
2026-12-01, more ambitiously than this ticket first sketched (Nick:
"like BG3 / DOS 2 / genshin reactions that have many more
interactions"): **six elements**, **six tile states**, about twenty
**tile reactions**, an elemental hit on a unit reacting with **the tile
under it**, and the element of a hit **left on the unit** (Genshin's
marks). The rules are in `docs/design/magic.md`, *Element states on
tiles*; that section wins over anything here.

0085 split the build, which no longer fits one PR (ADR-0101):

- **1091 (this):** the six elements, the tile states and the tile
  reactions in the rules, from data. No look.
- **1439:** marks on units and the pair reactions.
- **1440:** the look (states, marks, flashes), the forecast's reaction
  line and the unit info line, with pictures picked with Nick.
- **1441:** innate elements on classes and characters, arts that strike
  with them, and the new elements' spells as data.
- **1443:** powder kegs.
- **1444:** Act 1's chapters bring the elements in, Chapter 1 first
  (after 1442 decides who carries which element).

What exists today (`docs/design/magic.md`, *Elements and affinities*,
*Terrain magic*): `Element` is `Fire`, `Ice`, `None`
(`crates/core/src/magic.rs`), with `Affinity` on classes
(`ClassDef::affinities`) and an element on weapons
(`WeaponStats::element`, `crates/core/src/combat.rs`). A tile cast
(`CastTarget::Tile`) of a spell with a `TerrainEffect`
(`crates/core/src/spell.rs`) changes the battle's own map
(`BattleState::map`, `set_terrain`, `Event::TerrainChanged`); burning
tiles wait in `BattleState::burning` and burn out in `start_phase`
(`burn_out`, `crates/core/src/battle.rs`). `burning`, `burnt`, `ice`,
`water` and `sea` are terrains in `assets/data/terrain.ron`. Every combat
goes through `BattleState::clash` and ends with `Event::CombatResolved`.
1098 (a broken beast part falls as terrain), light in a dark delve
(0085's question 7) and 1280 (the frost wyrm) plug into this layer.

## Nick input

**Answer first:** ticket 0085 (decided 2026-12-01). Nothing after
merge: verified by tests and the bots. How the reactions feel in play
goes in the Completion notes, under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- `Element` gains `Water`, `Lightning`, `Wind`, `Oil` (data, the content
  check, the language files' element names).
- The six tile states (wet, burning, frozen, steam, charged, oily), with
  how long each lasts, `water` and `sea` wet for good, and their effects
  on movement and attacks (steam: no attacks at range 2+ into or out of
  it; charged: 3 to a unit moving on; oily: +1 to move on; frozen and
  burning as today's `ice` and `burning`).
- The tile reaction table of *Element states on tiles*, from data,
  fired by tile casts and by elemental hits on units (once per combat,
  counters included, forests too), with bumping off, rooting, Wind's
  push and the blaze over connected oily tiles.
- Tile casts aimed at a state or at an occupied tile, as the section
  says.
- Starting states in a battle file.
- Today's terrain magic keeps working: Chapters 1–5 play the same until
  1444 adds states to them.

**Out (do not do):**
- Marks on units and the pair reactions (1439), the look, the forecast
  line and the unit info line (1440), innate elements and new spells
  (1441), kegs (1443), Act 1's battles (1444).
- Light in dark delves (0085's question 7, then a ticket of its own
  after 1278), a beast part falling as
  terrain (1098), forged weapons with element traits (1099).
- The AI choosing tile casts for their reactions (it scores attacks by
  their results, which hold a reaction's damage; more is a ticket of its
  own if the bots show a need).
- New battle notes, tips or dialogue (writing waits for the writer,
  0766).

## Implementation steps

Expected size (ADR-0092): about **850 production lines**: `core` ~600,
`content` ~200, the rest data. Comparable: 0410 (terrain magic, rules
side). PR about 1,900 with tests and this file. Measure with `cargo
xtask code-lines`; at 3× run `engine-friction`.

1. Read `magic.md` (*Element states on tiles*, *Terrain magic*),
   `terrain.md`, ADR-0004, ADR-0020, ADR-0039: a saved `BattleState`
   changes, so raise `SAVE_VERSION` (`crates/core/src/save.rs`) and
   regenerate the golden saves (`crates/core/tests/it/save_format.rs`).
2. **The data.** A new `assets/data/elements.ron` (loader in
   `crates/content/src/`, beside `spell.rs` and `terrain.rs`, through
   `ron_loader`): the states (id, rounds or for good, the effect kinds
   each has), the terrains that always hold a state, and the tile
   reactions `(element, state or terrain) → { state after, terrain
   after, damage, unit effect, spread }`. Effects are a closed list the
   rules implement (bump, root, push, blaze, swirl, jump onward,
   shock connected wet); data picks among them and their numbers. The
   content check refuses unknown ids; a test version goes in
   `assets-test/`.
3. **The layer.** A new `crates/core/src/element.rs`: `StateId`,
   `TileState { state, side, rounds_left }`, `ReactionTable`.
   `BattleState` gets `tile_states: BTreeMap<Pos, TileState>` and
   `pub fn tile_state(&self, pos) -> Option<StateId>` (the stored state,
   else the terrain's own). Give the battle one `effective_terrain(pos)`
   (and a move-cost and attack-range check for oily, charged and steam)
   that movement (`crate::movement`) and combat
   (`BattleState::combatant`) read, so nothing else learns about states.
   Move today's `burning` list into the layer, keeping its burn-out
   order and damage.
4. **Reactions.** `fn react(&mut self, pos, element, by: Phase, from:
   Pos, events)` applies the table: `Event::ElementReacted { pos,
   element, state }`, `Event::TileStateChanged { pos, from, to }`,
   `Event::TerrainChanged` when the terrain changes (frozen sea melting
   back), then damage and unit effects with their existing events (push:
   Shove's rule in `battle/skills.rs`; rooted: `TimedMods`,
   `EffectExpired`). A tile cast (`plan_tile_cast`, `cast_on_tile`) may
   target by state as well as by `TerrainEffect::from`, and an occupied
   tile; an elemental hit reacts once after its `CombatResolved` if any
   elemental strike hit.
5. **Expiry.** At phase start, beside `burn_out` in `start_phase`,
   states whose rounds are up end (`TileStateChanged`), in `(y, x)`
   order, before reinforcements arrive. Write the order in the module
   docs of `battle.rs` (*Terrain*).
6. **Battle files.** Starting states (`states: [((x, y), "wet")]`),
   checked against the map (`assets/battles/README.md`).
7. **The bots.** `cargo xtask playtest` on Act 1: the same bands (no
   built battle has a state or a new element yet).

## Acceptance criteria

- [ ] Battle tests (reading the events), one per row of the tile table,
      e.g. `fire_on_a_frozen_sea_melts_it_and_bumps_a_rider_off`,
      `ice_on_a_wet_tile_freezes_it_and_roots_its_unit`,
      `lightning_on_wet_shocks_units_on_connected_wet_tiles_within_3`,
      `fire_on_oily_ground_blazes_every_connected_oily_tile`,
      `wind_on_burning_jumps_one_tile_onward_onto_forest_only`.
- [ ] `a_hit_reacts_with_the_tile_under_its_target_once_per_combat`,
      `fire_at_a_unit_in_a_forest_sets_it_burning`, and a physical hit
      never reacts.
- [ ] `steam_blocks_attacks_from_two_tiles_or_more`,
      `oily_ground_costs_one_more_to_move_onto`.
- [ ] `states_end_at_phase_start_before_reinforcements_arrive`.
- [ ] Today's terrain-magic tests pass unchanged.
- [ ] The content check refuses a reaction on an unknown state.
- [ ] The save golden files are regenerated at the new `SAVE_VERSION`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the table lookup; `tile_state` for a terrain's own state;
  expiry; connected wet tiles within 3.
- Property: a replay gives the same events twice; at most one state per
  tile, never off the map.
- Integration: a Harness test casting Fire on a frozen tile from the
  spell menu.
- Bots: Act 1's bands hold.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
