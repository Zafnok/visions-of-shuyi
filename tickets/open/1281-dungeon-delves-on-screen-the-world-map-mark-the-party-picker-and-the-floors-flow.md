---
id: "1281"
title: "Dungeon delves on screen: the world-map mark, the party picker and the floors' flow"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1277"]
nick_input: answer-first
completed:
---

# 1281 — Dungeon delves on screen: the world-map mark, the party picker and the floors' flow

## Context

Nick's storefront-hook search (2026-11-16) settled the game's hook:
legendary beasts hidden at the bottom of dungeon delves, fought as a
raid. The chain is 0085–0088, 0772, 1091–1099 and 1275–1281. 1277
builds the delve's rules: `NodeKind::Delve`, `DelveDef` and `DelveState`,
the floor generator, the Way Down and the Way Out, and `start_delve`,
`finish_floor` and `leave_delve` on `Campaign`. It was split when it was
written, because rules and screens together were 2,700–3,200 changed
lines (ADR-0101). This ticket is the screen half, so a player can reach
a delve from the world map and play it through.

The rules come from 0088's answers in `docs/design/delves.md`
(2026-11-30). Where this ticket's text differs from it, `delves.md`
wins. What the screens need from it:

- **The party:** the dungeon sets the size (3–6); the lord is always in
  it; on a Way Out floor units can be swapped with the ones at camp.
- **The count:** one 7-turn count per floor, shown in the screen's top
  corner from the first turn, for example `Hole caves in: turn 2 of 7`.
  The first time, a Vix tip says the hole will cave in; its words wait
  for the writer (0766, `AGENTS.md` rule 3).
- **A Way Out floor** (every third floor) is a stop on arrival (the
  starting rule in `delves.md`, *Open sub-questions*): HP restored,
  Preparations, the swap, then `Leave` (home with the haul) or `Go on`.
- **A defeat** offers Rewind or Retry from the last Way Out floor (or the
  entrance), nothing kept.
- **Entering** starts at the top or at any Way Out floor reached before.
- **The mark:** a cave mouth (a dark arch) on a stone-grey square, the
  enemy level above it; the panel reads the dungeon's name, `Dungeon`,
  `Lv 8 · 6 floors` and `Deepest: floor 3` (`delves.md`, *The mark on
  the world map*). It is the low-resolution stand-in until 1082's icons.

**What it builds on:**
- The world map screen: `crates/ui/src/screens/world_map.rs` with
  `PlaceMark` and `FindKind` in `world_map/view.rs`, painted by
  `glyph.rs`, `picture.rs` and `playdate.rs`.
- The game flow: `crates/ui/src/flow.rs`.
- Screens are built as logic, then a view, then a skin (ADR-0054), as the
  engine's `screens/options.rs` is.
- Keys work through `Action`s only (the `keyboard-input` skill).
- No screen today lets the player pick who deploys, and a delve needs one.

## Nick input

**Answered by 0088** (`delves.md`): the party, the Way Out floor's
stop, retrying, entering and the mark (Nick picked the cave mouth from
four rendered candidates). Preparations comes before the first floor as
before any battle, and again on each Way Out floor. Nothing else is
asked here.

## Scope

**In:**
- `PlaceMark::Delve` (the cave mouth on its stone-grey square) and its
  panel lines in the glyph, picture and Playdate world-map skins. No
  `FindKind` row (0088 named none).
- Where to start: the top or a Way Out floor reached before, asked on
  entering when there is a choice.
- The party picker: lists the roster and toggles units in and out within
  the size range, the lord always in, with a Playdate skin. The same
  screen does the swap on a Way Out floor.
- The count's corner line on a delve floor, in every battle skin; the
  Vix tip's trigger, once its words exist (until then, add the tip to
  the writer's list in 0766's Completion notes or its follow-up).
- The Way Out floor's stop: rest, Preparations, the swap, `Leave` or `Go
  on`.
- The flow: `WorldEvent::DelveAhead` → where to start → the picker →
  Preparations → each floor's battle → `finish_floor` → the next floor,
  a Way Out floor's stop, or the world map. `Leave` returns to the world
  map. A defeat's Game Over offers Retry from the last Way Out floor.
- Snapshots and frame-png pictures.

**Out (do not do):**
- The rules (1277), darkness (1278), hunts and lairs (1279, 1280).

## Implementation steps

**Size (ADR-0092):** about 550 production lines (comparable: one list
screen with toggles plus a new world-map mark, about 1008's screen
part, plus the Way Out stop's menu and the corner line); about 1,400
changed lines with tests.

1. Read `docs/design/delves.md`, 1277's completion notes and its code,
   `world_map.rs`, `flow.rs`, and one list screen in the engine.
2. **The mark:** `PlaceMark::Delve` in `world_map/view.rs`, drawn by the
   three world-map skins; its panel lines. If 1082 is done, add the
   delve's icon to its icon table. If not, add the delve to 1082's list.
3. **The party picker:** a screen (logic, then view, then skin, ADR-0054)
   that toggles units with `Confirm`, moves with the cursor Actions,
   leaves with `Cancel`, keeps the lord in, and refuses to start outside
   the size range (the view says why, through text keys); reused for the
   swap on a Way Out floor. PC and Playdate skins
   (`crates/ui/src/screens/playdate/`). It goes on the game's screen list
   so `cargo shuyi check --target` sees it.
4. **The flow** in `crates/ui/src/flow.rs`: the path above, with the
   Way Out floor's stop and Retry from it. The module doc gets the
   delve's path.
5. **The count's line** in the battle screen's corner, in every skin,
   from the floor's objective (1277), its text by lang key.

## Acceptance criteria

- [ ] The world map shows the delve's mark in the glyph, picture and
      Playdate looks (snapshot tests), and frame-png pictures of them are
      in the PR.
- [ ] The party picker refuses a party outside the size range or
      without the lord (screen test), and frame-png pictures of it are in
      the PR.
- [ ] A Way Out floor's stop offers the swap, Preparations, `Leave` and
      `Go on`; `Leave` returns to the world map with the haul in the
      stock (flow test).
- [ ] The count's corner line shows on a delve floor (scene test).
- [ ] A flow test enters the test delve from the test world map, picks a
      party, plays its floors with the bots and is back on the world map
      after the Way Out.
- [ ] `cargo shuyi check-keys` and `cargo shuyi lint` pass (no key named
      in code).
- [ ] What is left to judge by playing is in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the picker's toggles and size check.
- Snapshot / integration: the mark in three skins; the picker; the
  delve's flow end to end on test data.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
