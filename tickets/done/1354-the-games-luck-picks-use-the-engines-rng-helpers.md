---
id: "1354"
title: The game's luck picks use the engine's RNG helpers, draw for draw as before
type: feature
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 1354 — The game's luck picks use the engine's RNG helpers

## Context

Engine PR #551 (2114) came in with the pin move of 2026-11-24 (issue
#816). It adds helpers on `RandomSource` (`shuyi_core`, re-exported by
`trpg_core`): `range`, `chance`, `index`, `pick`, `shuffle`,
`weighted_index`, `pick_weighted`, a `Bag`, and `SimRng::stream` and
`SimRng::fork`. Each takes a fixed number of draws (engine ADR-0143), and
`index`, `pick`, `range` and `weighted_index` are each one
`roll_below`, the same draw the game's hand-written picks make.

The game writes these picks by hand, each an index cast from
`roll_below(u32::try_from(len)…)`:

- `crates/core/src/worldmap/skirmish.rs`: `roll` (a value in a closed
  range) and, in `spawn_skirmishes`, the place, the battle from the pool
  and the reward.
- `crates/core/src/progression.rs`, `level_up`: the weighted pick of the
  stat that gains when too few did (`roll_below(total)`, then a running
  sum), which is `weighted_index` over the candidates' growths.
- `crates/bots/src/record.rs`, `choose`'s `pick` closure.
- `crates/bots/src/skirmish.rs`: the template, `map_text`'s ground tile,
  `around`, and the `len` helper they share.

## Nick input

None. Nothing a player sees changes: every pick draws what it drew before.

## Scope

**In:**
- Each pick above on the engine's helper (`pick`, `index`, `range`,
  `weighted_index`), and the game's own helpers that only did that
  (`worldmap::skirmish::roll`, the bots' `len` and `pick`) deleted.
  Expected: about 30 to 40 production lines removed, a few changed.
- Draw for draw as before. One place differs: `spawn_skirmishes` draws
  for the reward even when `rules.rewards` is empty
  (`roll_below(0)`), where `index(0)` draws nothing. Keep that draw
  (an explicit `roll_below` there with a comment, or check the map data:
  if every world map's skirmish rules list at least one reward entry and
  the loader refuses an empty list, `index` is safe; say which in the
  completion notes).

**Out (do not do):**
- Any rule whose draws would change: kept records, sessions, saves and
  the bots' bands stay as they are.
- `SimRng::stream`, `fork` and `Bag`: no rule of the game needs a second
  stream or a bag today.
- The combat and level-up `roll_percent` rolls, which are already the
  engine's.

## Implementation steps

1. Read engine ADR-0143 and `RandomSource`'s helpers in `shuyi_core`'s
   `rng.rs` at the pin.
2. Change `crates/core/src/worldmap/skirmish.rs` (`roll` → `range` over
   `range.0..range.1 + 1`, minding `u32` versus `i32`: keep `roll` if the
   conversion costs more lines than it saves; the three picks →
   `index`/`pick`).
3. Change `level_up` in `crates/core/src/progression.rs` to
   `weighted_index` over the candidates' growths.
4. Change the bots' picks in `crates/bots/src/record.rs` and
   `crates/bots/src/skirmish.rs`.
5. Run the gates; every kept record, session and snapshot passes
   unchanged.

## Acceptance criteria

- [ ] `grep -rn "roll_below(u32::try_from" crates` finds nothing outside tests.
- [ ] No snapshot, session, record or bot band changes in the diff.
- [ ] `cargo test -p trpg-core progression` and `worldmap` pass unchanged.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none new; the existing level-up tests with `ScriptedRng`
  (`crates/core/src/progression/tests.rs`) and the skirmish spawn tests
  hold the draws. If the empty-rewards draw is kept, one test that
  spawns with no rewards and checks the following draw is unchanged.

## Completion notes

Most of this had already landed with 1421 (PR #913, 2026-11-28): the
skirmish spawn's place, battle and reward are `index`/`pick`, and
`level_up`'s safety net is `weighted_index`. What this ticket did:

- `crates/bots/src/record.rs`: `choose`'s `pick` closure is
  `RandomSource::pick` over the candidates; its count and cast are gone.
- `crates/bots/src/skirmish.rs`: the template and `map_text`'s ground
  tile are `pick`; the `len` helper is deleted. Neither list can be
  empty (`templates` errs on none, `region` always holds `at`), so the
  `map_or` fallbacks are never taken.

Kept, deviations from the plan:

- **`worldmap::skirmish::roll`** stays. It works in `u32` and `range`
  takes `Range<i32>`: the two conversions (and their failure cases)
  would cost more lines than the three it has.
- **The bots' `around`** stays a plain `roll_below(3)`: it has no cast
  or `len` to remove, and `range(-1..2)` would move `Level` through
  `i32` for nothing.
- **The empty-rewards draw**: no explicit `roll_below` was needed.
  `SimRng::roll_below(0)` returns 0 without drawing (engine `rng.rs`,
  "`0` when `n` is 0", before `next_u32`), so the old code drew nothing
  for an empty `rewards` either, and `pick` matches it. No test added:
  there is no draw to keep.

Draws are unchanged: no snapshot, session, record or bot band moved.

### For the Act 1 playtest (1064)

Nothing for the playtest: every pick draws what it drew before.
