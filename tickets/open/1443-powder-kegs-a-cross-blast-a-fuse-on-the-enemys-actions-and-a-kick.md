---
id: "1443"
title: "Powder kegs: a cross blast, a fuse on the enemy's actions, and a kick"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1091"]
nick_input: none
completed:
---

# 1443 — Powder kegs

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*Powder kegs*) kept powder kegs for **some maps only** (Nick: "its ok
but we shouldnt have on every map just some"; "Yes, own ticket"):

- The blast is a **cross** that stops at walls, like Bomberman's bombs
  (2 tiles each way, *tunable*). It breaks fences, burns forest, cracks
  frozen tiles, sets off other kegs in it, spills oil on the tiles it
  reaches, and does **10** to each unit in it (*tunable*).
- The **fuse counts enemy actions** (3, *tunable*), so it goes off
  during their turn. Fire on a keg sets it off at once (the agent's
  starting rule).
- A unit next to a keg can **kick** it, like Bomberman's kick: it slides
  until it hits something, and on frozen tiles the whole lane.
- **2–4 kegs on a map at most.**

It stands on 1091's tile states (oily, burning, frozen) and their
reactions.

## Nick input

None: the rules are decided (0085). The keg's picture is a sprite item
from bought or free art under ADR-0013; if none fits, ask Nick with
`ask-nick` and picture-look mockups before drawing anything. Nothing
after merge: verified by tests, `cargo shuyi frame-png` pictures and the
bots.

## Scope

**In:**
- A keg on the map from a battle file (`kegs: [(x, y)]`, at most 4, on
  tiles a unit could stand on), blocking its tile.
- When the fuse is lit: when the keg is first hit, kicked or caught in
  fire or a blast (the agent's starting rule in `magic.md`; 0085 didn't
  settle it).
- The cross blast and its effects through 1091's `react` (fire on
  forest, oil spilled, frozen cracked, fences broken if 0097's
  barricades exist; else leave fences to them), chains of kegs, damage
  events.
- The kick: an action for a unit next to a keg; the slide.
- The scene and every map skin (ADR-0038); the forecast and the threat
  display show a keg's blast area while its fuse burns.
- The test chapter in `assets-test/` gets a keg battle.

**Out (do not do):**
- Kegs in Act 1's battles (1444 picks the maps).
- The AI kicking kegs on purpose (the AI avoids standing in a lit keg's
  cross; more is a ticket of its own if the bots show a need).

## Implementation steps

Expected size (ADR-0092): about **600 production lines**: `core` ~350,
`ui` ~200, data ~50. Comparable: 1091's reactions and Shove
(`battle/skills.rs`). PR about 1,700.

1. Read `magic.md` (*Element states on tiles*, *Push spells*), 1091's
   `element.rs`, and `assets/battles/README.md`.
2. Kegs in the battle file and `BattleState` (saved: raise
   `SAVE_VERSION`, regenerate the golden saves).
3. The fuse, counted in `apply` for each enemy action; the blast at the
   count.
4. The kick action (`Kick`, in the action menu when allowed; through the
   player's keymap, never a key; the `keyboard-input` skill).
5. The look: the keg and its lit fuse in the scene and every skin; the
   blast area while lit.
6. A `frame-png` picture of a lit keg and its blast area in the PR.

## Acceptance criteria

- [ ] `a_kegs_blast_is_a_cross_that_stops_at_walls`,
      `a_blast_sets_off_kegs_in_it`, `a_blast_spills_oil_and_burns_forest`,
      `a_fuse_counts_enemy_actions`, `fire_on_a_keg_sets_it_off_at_once`,
      `a_kicked_keg_slides_the_whole_frozen_lane`.
- [ ] The content check refuses a fifth keg on a map.
- [ ] A snapshot of the scene with a lit keg.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cross, the slide.
- Property: a replay gives the same events twice.
- Snapshot: the scene; the action menu with `Kick`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
