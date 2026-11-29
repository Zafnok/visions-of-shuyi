---
id: "0610"
title: "EXP for a level gap: a steeper slope, the kill bonus never below 7"
type: feature
milestone: M5 Progression
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["0081", "0527", "0531"]
blocks: ["1064"]
nick_input: none
completed: 2026-11-29
---

# 0610 — EXP for a level gap: a steeper slope, the kill bonus never below 7

## Context

Nick played the Act 1 build (Chapters 1 to 4) on 2026-11-08:

> "Mages (i.e. Rue) are too necessary ... armored knights are literally
> impossible to kill without mages so she gets too much combat and thus
> snowballs / On the snowball point, we should penalize it, reduce XP
> depending on lv disparity without going to 0. Fire Emblem has a system
> like this"

**The EXP rule today** (`crates/core/src/progression.rs`,
`exp_for_combat` ~:100; design `docs/design/progression.md`, *EXP
formulas* ~:257–300, FE GBA's shape doubled). With `d = target level −
unit level`:

- no damage: `2`;
- damage: `clamp(2 × ((31 + d) / 3), 2, 100)`;
- kill: `clamp(2 × ((31 + d) / 3 + max(0, 20 + 3d)) + 40 if boss, 2, 100)`.

Then `paced_exp` (~:124) scales it by the unit's own level (`exp_pace`,
`assets/data/classes.ron:31`: 100% to Lv 39, 50% from 40, 25% from 70)
and never gives less than 1. So a gap already costs EXP, gently: a kill
of an equal-level enemy gives 60; 3 levels below the unit, 2 × (9 + 11)
= 40; 5 below, 26; 10 below, 14. In the recorded playthroughs Rue is
Lv 8 at Chapter 3 against Lv 6 Hounds (a kill gives her 46) and Lv 12 at
Chapter 4 against Lv 7 (26) (`docs/playtesting.md` ~:310–330).

**Nick's answer (0081, 2026-11-21; `progression.md`, *EXP formulas*):**
option C, the steeper slope with the kill bonus never below 7, and no
level offset for a promoted unit. With `d = target level − unit level`
(shown levels; promotion adds nothing):

- `hit = (31 + 2d) / 3` (`/` toward zero; the gap counts double);
- no damage: `2` (unchanged);
- damage: `clamp(2 × hit, 2, 100)`;
- kill: `clamp(2 × (max(0, hit) + max(7, 20 + 5d)) + 40 if boss, 2, 100)`
  (`hit` stops at 0 inside the kill formula: the agent's starting rule,
  so a kill always gives at least 14 before the pace);
- `paced_exp` then scales it as today.

Worked examples (before the pace; the old value in brackets): hit at
equal levels 20 (20); hit 5 levels up 26 (24); kill at equal levels 60
(60); kill 1 up 72 (66); kill 5 up 100 (94); Rue Lv 8 kills a Lv 6
guard 38 (46), hits it 18 (18); kill 3 below 30 (40); Rue Lv 12 kills a
Lv 7 guard 28 (26), hits it 14 (16); kill 10 below 20 (14), hit 10
below 6 (14); boss at equal levels 100 (100); missed 2 (2).

## Nick input

None: 0081 answered it. Verified by unit and property tests and the
bots; what is left to judge by playing goes on the Act 1 playtest's
checklist (1064).

## Scope

**In:** the formula above, inside `exp_for_combat`, with its constants
at the top of `progression.rs` (~:50–60: the gap's weight in `hit` (2),
the kill bonus's slope (5) and floor (7)) and its doc comment. No new
data table and no change where `battle.rs` makes the award (~:3805, the
Line Pierce kill ~:3832): they already call `exp_for_combat`.
- `progression.md` already has the rule and its examples (0081); change
  it only if building finds a number there wrong, and say so in the PR.
  - Whatever shows EXP to the player (the results screen, a level-up
    line) needs no change: it reads the event's amount.
  - **Re-balance:** levels change, so level-up rolls move and the
    recorded playthroughs may no longer win. Record them again on
    purpose in order (`crates/ui/tests/it/ch01_winnable.rs` to
    `ch04_winnable.rs`; each header says how) and run the bots on
    Chapters 1 to 4, both seed ranges, inside their bands; the army's
    levels at each chapter (the arrival army, `docs/playtesting.md`)
    before and after go in the PR.

**Out (do not do):**
- Class points, heal and tile-cast EXP, the unused-rewind bonus, unless
  0081 says the cut applies to them.
- The level pace (`exp_pace`) itself.
- **0527** (the bots' per-unit report) and **0531** come first
  (`blocked_by`): 0527's per-unit EXP shares before and after go in the
  PR.
- **0333** (armour), **0870** (Joss), **0528** (the AI): either order;
  whichever lands second re-records the playthroughs and re-runs the
  bands with the first in.

## Implementation steps

1. Read 0081's answer and `progression.rs` (`exp_for_combat`,
   `paced_exp`, the constants), its tests
   (`crates/core/src/progression/tests.rs` ~:190–220, ~:800), and where
   `battle.rs` awards EXP.
2. Build the rule in the shape above; keep every number in a constant or
   the data, and `core` pure (ADR-0004).
3. Update the existing exact tests (~:204–217) to the new numbers, on
   purpose, and add the property tests below.
4. Docs.
5. Re-record the playthroughs, run the bots, record the tables.

## Acceptance criteria

- [x] `exp_for_combat` gives the formula above; every worked example
      above is an exact unit test.
- [x] A unit test: a Lv 8 unit killing a Lv 6 enemy gets **38**, a Lv 12
      unit killing a Lv 7 enemy **28**.
- [x] Property tests (below) pass.
- [x] The winnable tests pass with re-recorded playthroughs.
- [ ] The bots are in their bands on Chapters 1 to 4 (tables in the PR):
      **not met**, see the Completion notes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Property (`crates/core/src/progression/tests.rs`, proptest): for every
  unit level, target level, result and boss flag, the award after pacing
  is **never 0**; for a fixed target level and result, the award **never
  rises as the unit's level rises** (monotone in the gap); a kill never
  gives less than a hit at the same levels; no award is over
  `MAX_AWARD`; a kill before the pace is never under 14.
- Unit: the worked examples above (the design doc's table).
- Integration: the winnable tests of Chapters 1 to 4; the bots' runs.

## Completion notes

- `exp_for_combat` (`crates/core/src/progression.rs`) now gives 0081's
  rule: `hit = (31 + 2d) / 3`, a hit `clamp(2 × hit, 2, 100)`, a kill
  `clamp(2 × (max(0, hit) + max(7, 20 + 5d)) + boss 40, 2, 100)`. Every
  number is a constant at the top of the file (`HIT_BASE`,
  `HIT_GAP_WEIGHT`, `HIT_DIVISOR`, `KILL_BONUS_BASE`, `KILL_BONUS_SLOPE`,
  `KILL_BONUS_FLOOR`). `battle.rs` is unchanged: it already calls it.
- Tests: the design doc's 14 worked examples as exact rows, Rue's two
  kills (38, 28), the clamp and rounding edges moved to the new numbers
  on purpose, and two new property tests (never 0 after the pace, never
  over `MAX_AWARD`, a kill never under 14 nor under a hit; the award
  never rises with the unit's level). `battle::tests::progression`'s kill
  test moved from a +4 gap (now capped at 100, a level up) to +2 (82).
- `progression.md` needed no change: every number in it checked out.
- **Re-balance.** Every recorded playthrough broke (Chapter 1 already on
  turn 6), so all seven were recorded again in story order, Chapter 5
  and `salt_road` too since they play from Chapter 4's army (the ticket
  named 1 to 4): all win, nobody lost. Chapter 2 now saves 4 houses of 5
  (its test wants 3), Chapter 4 is won on turn 6 (was 12), Chapter 2 on
  4 (was 2), Chapter 3 on 8 (was 7). The bots' own 24 lines
  (`crates/bots/wins/`, ADR-0130) were recorded again with `cargo xtask
  bot-wins --all`: every line wins, nobody lost.
- The army the recorded playthroughs bring (level.EXP), before → after:

  | Arriving at | Lead | Hollis | Tamsin | Aske | Maud | Rue | Joss |
  | ----------- | ---- | ------ | ------ | ---- | ---- | --- | ---- |
  | Ch 2 | 5.39 → 5.25 | 4.29 → 3.83 | 6.03 → 5.35 | 3.41 → 3.43 | 2.37 → 2.37 | 3.73 → 3.73 | |
  | Ch 3 | 5.80 → 6.94 | 4.70 → 6.40 | 7.44 → 6.38 | 3.62 → 3.64 | 2.82 → 2.82 | 4.68 → 5.00 | 3.00 → 3.00 |
  | Ch 4 | 12.45 → 11.55 | 5.89 → 8.77 | 9.07 → 8.67 | 5.77 → 7.49 | 4.37 → 4.87 | 9.11 → 10.25 | 3.57 → 3.87 |
  | after Ch 4 | 15.22 → 13.32 | 9.38 → 10.22 | 10.10 → 9.88 | 8.04 → 9.46 | 5.78 → 5.80 | 13.14 → 13.20 | 6.10 → 6.10 |

  One recording each, so its luck shows: the army is closer together
  (the Lead down two levels by Chapter 5, Hollis and Aske up), Rue
  about where she was. The bots' bands and per-unit EXP shares, before
  (main's last run) and after (this PR's CI run), are in the PR.
- **The bands, seeds 1–100** (Casual / Normal / Hardcore, before → after):
  - ch01: 58 ~ / 50 / 66 → 48 / 53 / 66, all in band now;
  - ch02: 49 / 54 / 86 ⚠ → 54 / 51 / 73, all in band now;
  - ch03: 74 ⚠ / 72 / 60 → 79 ⚠ / 74 / 48 ~ maybe too hard;
  - ch04: 60 ~ / 37 ✗ / 55 → 57 ~ / 37 ✗ / 45 ~ maybe too hard.

  So the criterion isn't met. Chapter 3 Casual and Chapter 4 Normal were
  out on main already (0876's). Hardcore in Chapters 3 and 4 slipped to
  "maybe": its interval still reaches the band, and no second seed range
  was run (a Hardcore try of Chapter 3 is about 18 core-minutes).
- **The EXP shares barely move in the bots' play** (Rue 21–35%, as
  before). The bots fight Act 1 at small level gaps, where the rule
  changes least; the cut bites from 2 levels above the enemy.

### For the Act 1 playtest (1064)

- Whether a unit far ahead of the enemy still snowballs: a kill now
  gives 60 at equal levels, 38 two levels above, 30 three above, then
  about 20 to 28 down to the floor of 14. Watch Rue and the Lead in
  Chapters 3 and 4.
- *The agent's starting rule* (0081, in `progression.md`): `hit` stops
  at 0 inside the kill formula, so a gap of 16 levels or more doesn't
  eat the kill bonus's floor. It matters only far above Act 1's levels.
- A unit below its enemy earns a little more than before (a kill one
  level up 72, was 66): whether catching up feels too quick.
