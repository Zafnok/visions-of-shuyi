---
id: "1277"
title: "Dungeon delves: a world-map node, generated floors, the Way Down and the Way Out"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0088"]
nick_input: answer-first
completed:
---

# 1277 — Dungeon delves: a world-map node, generated floors, the Way Down and the Way Out

## Context

Nick's storefront-hook search (five research rounds, 2026-11-16) settled
the game's hook: legendary beasts hidden at the bottom of dungeon delves,
fought as a raid. The chain is 0085–0088, 0772, 1091–1099 and 1275–1281.
This ticket builds the delve itself, "Torchlight", with no beast and no
darkness yet: those are 1278 (dark floors), 1279 (the hunt that leads to
a delve) and 1280 (the frost wyrm's lair).

What 0088 decided (`docs/design/delves.md`, 2026-11-30): a delve is a
world-map node; a party of 3–6 (the dungeon sets it, the lord always
goes) goes down 6 or 9 floors generated new each visit; each floor is a
grid battle with a **hole down** (the Way Down) and **one 7-turn count**
from its first turn. A floor is won when every standing unit has walked
into the hole or every enemy is dead. When the count runs out the hole
caves in: your units still on the floor land on the next one as far from
the group as they were from the hole (no safe spot), and the enemies
still alive follow you down, placed the same way. HP carries between
floors; every third floor is a **Way Out floor** (rest, Preparations,
swaps, rewinds refilled, and the choice to leave with the haul). A
defeat retries from the last Way Out floor with nothing kept. **The
rules come from `delves.md`. Where this ticket's text differs from it,
`delves.md` wins.**

What exists to build on:

- **The world map** (1007, 1008; `docs/design/world-structure.md`):
  `NodeKind`, `WorldNode`, `WorldState`, `WorldCommand`, `WorldEvent` and
  `Campaign::world_command` / `Campaign::clear_node` in
  `crates/core/src/worldmap.rs`; random groups in
  `crates/core/src/worldmap/skirmish.rs`. The map files are
  `crates/content/src/worldmap.rs` (`WorldMapDef`). The screen is
  `crates/ui/src/screens/world_map.rs` with `PlaceMark` and `FindKind`
  in `world_map/view.rs`, painted by `glyph.rs`, `picture.rs` and
  `playdate.rs`. `world-structure.md` lists "Grinding tower / dungeon
  (E)" as deferred; 0088 takes it up.
- **Escape maps** (0069, 0319): `Objective::Escape { area }`,
  `UnitAction::Escape`, `BattleState::can_escape`, `BattleState::escaped`
  and `Event::UnitEscaped` in `crates/core/src/battle.rs`. The AI and the
  bots head for the exit through `escape_area` and `flow_field` in
  `crates/core/src/ai.rs` (~:1051). The map scene always shows the exit
  area (`RangeName` `EXIT`, `crates/ui/src/map_view/scene.rs`). The Way
  Down and the Way Out are exit areas with more rules.
- **A battle built at run time from data**: a saved random group becomes
  an ordinary `BattleDef` through `trpg_content::skirmish::battle` and
  `battle::random_skirmish` (`crates/content/src/battle.rs`), so every
  placement, template and loadout check runs on it (ADR-0104). A floor is
  built the same way.
- **Generation**: `cargo xtask skirmish new` (0510,
  `crates/bots/src/skirmish.rs`) generates maps at **authoring time
  only**, as dev tooling (`trpg-bots` never ships). A delve generates its
  floors **while the game runs**, so the floor generator goes in `core`,
  pure and deterministic from a saved seed (ADR-0004, ADR-0019). That is
  a new pattern: record it in an ADR (`write-adr`).
- **Who fights**: battles place named characters by `PlayerSlot`
  (`crates/core/src/campaign.rs`, `Campaign::battle_setup`). The game has
  no screen to pick who deploys; a delve needs one.
- **Loot**: chests are `TileFeature::Chest(Loot)` on `BattleMap`
  (`crates/core/src/map.rs`); `Campaign::apply_result` puts what a won
  battle found into the stock.
- **Terrain** for dungeon floors exists: `floor`, `wall`, `door` in
  `assets/data/terrain.ron`, drawn from the bought *Dungeons* set in the
  picture look.

## Nick input

**Answered by 0088** (`docs/design/delves.md`): the party, floors, the
hole and its count, how a floor ends, HP between floors, Way Out floors,
loot and retrying, rewinds, Casual falls and coming back. The dark and
its hints are 1278's. `delves.md`'s *Open sub-questions* give the
starting rules for the bottom floor without a beast and for how a Way
Out floor works (a stop on arrival: rest, Preparations, swap, then
`Leave` or `Go on`). Saving inside a delve is only the suspend, as in any
battle (*the agent's starting rule*). Nothing else is asked here.
Verified by tests, `cargo shuyi frame-png` pictures and the bots; what is
left to judge by playing goes in the Completion notes for a later
playtest.

## Scope

**In** (the rules half; the screens are 1281, split off when this
ticket was written because the whole was 2,700–3,200 changed lines):
- `NodeKind::Delve` on the world map in the rules (entering it gives
  `WorldEvent::DelveAhead`).
- The party as a rule: `start_delve` refuses a party outside the
  dungeon's size range (3–6) or without the lord; swaps on a Way Out
  floor keep both rules.
- Floors generated at run time from the delve's data and a saved seed
  (6 or 9 floors, about 14 × 10, about the same number of enemies on
  each): rooms of `floor`, `wall` and `door`, enemies from generic
  templates, chests, and the hole down; every third floor is a Way Out
  floor.
- An optional authored last floor (`last: Some(battle id)`), so 1279 and
  1280 can put a beast's lair at the bottom.
- The floor's end (`delves.md`, *The hole down and the count*): won when
  every standing player unit is through the hole or every enemy is dead;
  the 7-turn count (`DelveDef`, *tunable*); on the cave-in, the player
  units left and the enemies still alive carried to the next floor and
  placed as far from the group as they were from the hole (from the next
  floor's start when nobody went in); no enemy follows a floor won by
  walking in.
- HP carried between floors; a Way Out floor's stop (HP restored,
  Preparations, swaps, rewinds refilled, `Leave` with the haul or `Go
  on`).
- Rewinds: 3 per stretch of three floors, refilled at each Way Out floor
  and the entrance; leftovers pay the unused-charge bonus at the next
  Way Out floor. A Casual unit that falls is back at the next Way Out
  floor.
- Retrying: a defeat offers Rewind or Retry from the last Way Out floor
  (or the entrance), restoring the delve as it was there (units, HP, EXP,
  the haul, rewinds), nothing kept.
- Coming back: a visit starts at the top or at any Way Out floor reached
  before; floors new every visit.
- The delve's progress saved with the campaign; the suspend works on a
  floor as on any battle.
- A test delve on the test world map (`assets-test/`).

**Out (do not do):**
- The screens (1281): the delve's mark in the world-map skins, its panel
  lines, the party picker, the flow's stages, snapshots and frame-png
  pictures.
- The dark and the hints of unseen enemies (1278). Beasts, hunts and
  lairs (1279,
  1280, 1095–1098).
- Real delves in the game's acts (content tickets after 0087 and 0088,
  in the private repository's `content/`).
- Running the generator from `cargo xtask skirmish` or sharing code with
  0522's layout templates (either order works: if 0522 lands first, its
  layouts stay authoring-time tooling; nothing here waits on it).
- The run mode (0050): it may reuse this generator, but that is its own
  ticket's call.
- A `cargo xtask playtest` stage for a whole delve. The bots play floors
  in tests here; 1276 and 1280 decide what more they need.
- Walking around freely (0060): delves are grid floors whatever it says.

**The rooms are generic** (the engine's redundancy sweep of 2026-11-28): carving rooms of floor, wall and
door and repairing their connectivity is parked engine#2119's BSP rooms
and connectivity repair. Its enemies, chests, the hole down and the Way
Out floors stay the game's rules. Ask through the `engine-change` skill for
Nick to unpark 2119 with this ticket as the asker. If 2119 is still
parked when this starts, write the room carver over `Pos` and the core's
random source, under 300 lines, so the pin bump after 2119 replaces it.

## Implementation steps

**Size (ADR-0092, ADR-0101):** about 900 production lines (comparable:
1008's world-map skirmishes, 428 measured, plus a room generator a few
times 0510's `map_text`), about 1,100 after 0088's answers (the
cave-in's placement, enemies that follow, HP carried, the Way Out
floor's stop, rewinds per stretch and the retry point); about
2,100–2,500 changed lines with tests, the test data, the ADR and the
archived ticket. The screens were split off to 1281 when this ticket was
written. If the branch passes about 2,000, split off the retry point,
the rewinds per stretch and coming back (step 3's last three items) as
a follow-up with `write-ticket` before going on (ADR-0101).

1. Read `docs/design/delves.md` (0088), `world-structure.md`,
   `death-and-difficulty.md` (*Saving*), ADR-0104, and the code above.
2. **The delve's data** (`crates/core/src/delve.rs`, new): `DelveDef`
   (id, floors (6 or 9), the party's size range, the Way Out's spacing
   (3), each floor's enemy level, size and enemy count, the template
   pool, the chest loot table, the count's length (7), the rewinds per
   stretch (3), an optional authored `last` battle) and `DelveState`
   (the delve and its node, the floor, the seed, the party by
   `CharacterId` with each unit's HP, who is left behind and how far, the
   enemies that follow and how far, the haul of gold and items, the
   rewinds left, the Casual units waiting for the next Way Out floor, the
   retry point: the state as it was on reaching the last Way Out floor).
   The deepest Way Out floor reached per delve is kept on `Campaign`, for
   coming back.
   Materials (1099) are either order: if 1099 is done, the haul holds
   them too and pays them out through `Campaign::gain_material`; if not,
   add a line to 1099 that its materials join the delve's haul. 0087
   (`beasts.md`, *The trade shop*, a starting rule): delve floors drop
   the **generic material** the trade shop takes, a little per floor
   (*tunable*), through the same haul.
   `Campaign` gains `delve: Option<DelveState>`, left out of the save
   while `None` and read as `None` from a save without it, as
   `Campaign::world` is, so `SAVE_VERSION` stays (`crates/core/src/save.rs`
   module docs).
3. **Delve commands** on `Campaign`, each returning `DelveEvent`s
   (ADR-0004): `start_delve(def, node, party, from)` (`from`: the top or
   a Way Out floor reached before; refuses a party without the lord or
   outside the size range), `finish_floor(def, state)` (who went down,
   who was left behind and how far, the enemies that follow after a
   cave-in, the floor's loot into the haul, HP carried, the next floor or
   the end), `rest_at_way_out` (HP restored, rewinds refilled, the bonus
   for leftovers, Casual units back, the retry point saved),
   `swap_units(out, in)` on a Way Out floor, `retry_delve` (back to the
   retry point, nothing kept) and `leave_delve(def)` (from a Way Out
   floor's stop: the haul goes into the stock and gold). The seed of each floor comes from the campaign RNG
   (`Campaign::rng`, as `spawn_skirmishes` uses it) once, at the start,
   and is saved. On the world map: `NodeKind::Delve { delve: String }`,
   not a battle (`is_battle` stays false), and `WorldCommand::Enter` on
   it gives `WorldEvent::DelveAhead(node)`.
4. **The floor's objective** in `crates/core/src/battle.rs`: a new
   `Objective` variant for the hole down (its area and the count's
   length). `UnitAction::Escape` takes a unit through the hole. The floor
   is won when every standing player unit is through or every enemy is
   dead; when the count runs out it ends with a cave-in, recording each
   unit and enemy still on the floor with its distance from the hole.
   Losing is as in any battle (the lord falls, or everyone on the floor).
   Extend
   `escape_area` and `flow_field` (`crates/core/src/ai.rs`) so the AI on
   the player side and the bots head for the Way Down. The module docs'
   *Rules* list the new rules.
5. **The floor generator** (`crates/core/src/delve/floor.rs`):
   `plan_floor(def, floor, seed, carried) -> FloorPlan` (tiles, the
   party's tiles, the hole, enemies as template, level and tile, chests;
   `carried`: the units left behind and the enemies that followed, each
   placed on a floor tile about as far from the party's tiles as it was
   from the hole, any direction, enemies allowed nearby), deterministic.
   `trpg_content::delve` (new, `crates/content/src/delve.rs`) loads
   `delves/*.ron`, validates them (templates exist and are generic, a
   `last` battle exists and fits), and turns a plan into an ordinary
   `BattleDef` through the same `build` path `random_skirmish` uses, with
   player slots from the party and each unit's carried HP. The floor's
   music is the `dungeon_tense` cue (`audio.md`) unless a delve names
   its own.
   Write the ADR: the game generates delve floors while it runs, in
   `core`, from a saved seed; authoring-time generation (0510) stays for
   skirmishes.
6. **Test data**: a three-floor delve (a test size; real ones have 6
   or 9) with a Way Out on floor 3 on
   `assets-test/worldmaps/test_world.ron`, in `assets-test/delves/`.

## Acceptance criteria

- [ ] `plan_floor` gives the same plan for the same delve, floor and seed
      (unit test), and every floor it makes passes content validation,
      with every party tile able to reach the hole (property test).
- [ ] A floor is won when every standing unit is through the hole or
      every enemy is dead; at the end of the count the units and enemies
      still on it start the next floor about as far from the party as
      they were from the hole, alive; no enemy follows a floor won by
      walking in (unit tests in `crates/core/src/delve/tests.rs`).
- [ ] HP carries to the next floor; a Way Out floor's stop restores it,
      refills the rewinds and brings back Casual units (unit tests).
- [ ] Leaving from a Way Out floor puts the haul into the stock and gold;
      a retry from it restores the delve as it was there, nothing kept
      (unit tests).
- [ ] A visit can start at a Way Out floor reached before (unit test).
- [ ] A save made with a delve in progress loads to the same delve and
      floor, and the same seed gives the same next floor (determinism
      test); a save without `delve` still loads.
- [ ] A headless test plays the test delve's three floors with the
      `BaselineBot` on the player side and leaves by the Way Out.
- [ ] `start_delve` refuses a party outside the size range or without
      the lord (unit test).
- [ ] The ADR exists and the ADR index lists it.
- [ ] What is left to judge by playing is in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: delve commands and events; the cave-in; left-behind units and
  following enemies; HP between floors; the Way Out floor's stop; the
  haul; retry; the generator's determinism; content validation of delve
  files.
- Property: generated floors are valid and connected for many seeds and
  floors; the party size stays in its range.
- Integration: a whole test delve played headless; save and load in a
  delve.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
