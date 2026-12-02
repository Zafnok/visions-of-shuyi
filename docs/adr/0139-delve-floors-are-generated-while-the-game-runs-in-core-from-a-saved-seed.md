# ADR-0139: Delve floors are generated while the game runs, in core, from a saved seed

- **Status:** Accepted
- **Date:** 2026-12-02
- **Related tickets:** 1277
- **Extends:** ADR-0004 (a pure, deterministic core), ADR-0019 (one RNG for the rules), ADR-0104 (a battle built at run time from data)

## Context

A dungeon delve (`docs/design/delves.md`, 0088) goes down 6 or 9 floors,
each a grid battle, **generated new on every visit**. Until now every map
the game plays was authored: hand-drawn, or generated at authoring time by
`cargo xtask skirmish new` (0510, in `trpg-bots`, which never ships) and
then saved as an ordinary battle file. A delve can't be authored ahead: the
floors change each visit, and the next floor depends on how the last one
ended (units left behind by a cave-in, enemies that follow them down). A
save made on a floor must load to the same floor, and a reload must give
the same next floor.

## Decision

- **The generator is in `core`**: `trpg_core::delve::floor::plan_floor(def,
  floor, seed, carried) -> FloorPlan`, a pure function: the terrain (rooms
  carved from the delve's `floor`, `wall` and `door`), the party's tiles,
  the hole, enemies as template, level and tile, chests, and where what a
  cave-in carried lands. It reads no clock and no file, and draws only from
  a `SimRng` seeded by `mix_at(seed, floor)`.
- **The seed is the campaign's, drawn once and saved.**
  `Campaign::start_delve` draws a visit's seed from `Campaign::rng` (as
  random skirmishes do, ADR-0104) and saves it in `DelveState`, with the
  floor and what was carried. Everything a plan needs is in the save, so
  loading gives the same floor and the same next one.
- **A plan becomes an ordinary `BattleDef`** in `trpg-content`
  (`delve::floor_battle`), through the same `build` path a battle file
  takes (`battle::floor`, `build_on`), so every placement, template and
  loadout check runs on it. The enemies that followed are added after,
  as they were (their HP, gear and level).
- **The floor's rules are an `Objective`** (`Objective::WayDown { area,
  count }`): the hole is an exit area, so the AI, the bots and the map
  scene treat it as an escape map's exit (`Objective::exit_area`).
- **Authoring-time generation stays for skirmishes** (0510). The two don't
  share code; 0522's layout templates stay authoring tools.
- The room carver is a stand-in for the engine's parked BSP rooms and
  connectivity repair (engine#2119), kept under 300 lines over `Pos` and
  the core RNG so the pin bump after 2119 replaces it.

## Consequences

- Delve floors can't be looked at or tuned file by file; they are checked
  by tests (the same plan for the same seed, every floor valid and
  connected for many seeds) and by the bots.
- A change to the generator changes every floor of a delve in progress
  after the update: a saved delve still loads, on different floors.
  Acceptable for a suspend between floors; a version bump is not needed.
- `core` gains a generator, which must stay pure and deterministic like
  the rest of it.
- The run mode (0050) can reuse `plan_floor` if it wants floors.

## Alternatives considered

- **Generate in `trpg-content` or `ui`** — the floor would be built where
  content lives, but the plan is rules (where the party, the hole and the
  carried units go), which ADR-0004 keeps in `core`, testable without the
  game's files.
- **Pre-generate a bank of floors at authoring time** (as 0510 does) —
  floors would repeat, against "new every visit", and the cave-in's
  placement depends on the last floor, which a bank can't know.
- **Save the generated floor in the save** — larger saves for no gain:
  the seed and the carried units give it back exactly.
