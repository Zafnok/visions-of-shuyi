---
id: "1180"
title: "The playtest bots on the engine's weights targets threats and candidate order"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["0506", "engine#2129", "engine#2130", "engine#2131", "engine#2132", "engine#2532", "engine#2533", "engine#2021"]
nick_input: none
completed:
---

# 1180 — The bots on the engine's playtest pieces

## Context

The 0506 sweep (`docs/engine/friction.md`, ADR-0095) found seven generic
pieces in the game's bots/tooling. Nick asked that other games get them
too. All seven named engine tickets are done and the game pin has passed
them (the 2026-10-25 move to `b4591a81`, and subsequent pins). Keep their
ids as minimum-revision requirements. One engine wait was added since:
engine#2148 (below).

The 2026-11-01 audit found this adoption still outstanding. The original
combined ticket planned roughly 300 production lines added and 1,000
removed but omitted much of the tests and wrapper deletion from its PR
size. Split it now: this ticket moves bot/rules helpers; 1207, needed
**after this one**, owns the CLI, history and reusable workflow and the
removal of the old xtask wrapper. Every original requirement lives in one
of these two tickets; no feature or policy is dropped.

2026-11-17 friction sweep ([report](../../docs/research/friction-2026-11-17.md),
bucket B5 with 1207, 0173, 1170, 0182 and 1294): this goes first, then
1207. (0173 landed first anyway, Nick's choice on 2026-11-18: 1207
carries its playtest CI over to the engine's workflow.) Since the 10-25 pin
move the game's copies took 27 more commits, including speed work on
the threat functions this ticket moves (#568, #593 and #610: searches
kept for the battle, no path search per enemy each cursor step).
Nothing in `crates/` uses `shuyi_core::threat` yet. Keep those speedups
when the adapters go over the engine: the seeded traces must agree and
the hovered-unit and unit-menu paths must not search more than now.
Those three PRs added about 350 lines to `crates/core/src/movement.rs`
(about 510 net since 10-25), so the expected size below is stale: re-estimate before coding (ADR-0101).

The game/engine boundary audit of 2026-11-03 checked again: game 0506
and all seven engine tickets are in `done/`, and the pin (`96e97bf`) is
past them. (Engine#2148 was added later, below.) It found two more
things here:

- `crates/core/src/movement.rs` keeps three more copies of
  `shuyi_core::threat` beside `threat_area` (`attack_tiles`, `danger_zone`
  and `threats_at`, lines 415-528). The engine's `strike_area` is
  `threat_area`'s loop, `Threats::zone` is `danger_zone`'s union,
  `Threats::reaches` is `threats_at`'s filter, and `strike_area_from` is
  its stationary branch. All four move together here.
- Only the AI's **hostile-target** flow (`flow_field` in
  `crates/core/src/ai.rs`, where stepping onto a target's tile is free)
  is `GoalDistance`'s rule. The escape exit and `raid_flow` charge
  terrain on the goal tile, so they stay on `path::flow_field`.
  (2026-12-02, 1277: the escape branch of `flow_field` now reads
  `Objective::exit_area`, so a delve floor's hole down is walked to as an
  exit; the hostile-target flow engine#2131 copies is unchanged.)
  (2026-12-03, 1278: on a dark floor `flow_field` takes only the
  hostile units its side sees as targets, the player's side with none
  seen walks to dark tiles instead, and the AI's danger zone is fed only
  the units its side sees. Both are filters on what the game passes in,
  so the hostile-target rule engine#2131 copies is unchanged: the game
  keeps the filters when it calls the engine's.)

**Blocked again by engine#2148** (2026-11-24, the session that started
this ticket). The game's `order` gained steps after engine#2132 built
`TacticsOrder` from it, and two can't be said with that ticket's
`Kind`s, so traces could not stay equal:
- 0523: one strike per unit first, its other targets after the
  advances and holds, before its other ways;
- 0517: no wandering once no foe is left, while advances, holds and the
  AI's pick are still tried.

The targets also have kinds of stage the engine lacked:
- `skirmish_bands` (0510) and `hold_bands` (0851);
- no median check on a hold.

Nick asked for one engine ticket with every such gap, the open tickets'
included: engine#2148 (A–C are this ticket's; D is 0532's, E is 1276's).
Use them so:
- `TacticsOrder::with_targets_after_steps(true)`;
- with no foe of the player left, a `Wait` is `Kind::Spare { step }` and
  every other `Act` of the rest is `Kind::Spare { step: None }` (a
  `MoveAfter` stays `Other`);
- escape and seize are `Extra` group 1, once per unit and action;
- a survive's cover is `Extra` group 2, valued `(kept off, −distance to
  the lord)`;
- with no goals, the `distance` hook answers the walk from where the
  unit stands, for a unit in reach only (0529's hold);
- the targets' skirmish and hold bands are `Targets::kinds`, passed to
  `checks_of` as `[hold, skirmish]`, so a skirmish's own bands win. The
  game's reader checks that `skirmish_bands` lists every entrant of a
  tier it has, as the overlay is entrant by entrant.

A cover is never a hold, because a hold's tile is safe. It can only be a
unit's advance in a survive with goals (houses), where the game drops
that unit's advance and `TacticsOrder` takes its next one. The seeded
traces show whether any battle has that case. ~~Moving the pin past
engine#2148 is this ticket's first step (`engine-change` §7, with the
`engine-pin` skill's review).~~ Done by the pin move of 2026-11-24
(`b69585ee`, issue #824).

**Either order with 0527:** 0527 adds per-unit measures to the bots'
report (damage dealt, kills, EXP and level for each playable unit, and a
per-unit table). If 0527 is done, carry those measures over in the move;
if not, nothing to do (0527 builds them on whichever runner is there).

**A rider on foot** (2026-12-03, ticket 0334): the bots' walk fields
(`Persona::distance`, `seize_field`) now take a unit's movement type
from `Unit::movement_type(class)`, the class's on-foot one while a rider
is off its horse, not `ClassDef::movement_type`. engine#2148 and
engine#2131 take the movement kind as the game's input, so they cover
it: in the move, pass the unit's kind the same way.

**2026-12-03, ticket 0537:** the persona's order and scoring keep a memo
of the flow fields to the goals and the enemies' threat areas
(`crates/bots/src/persona/memo.rs`, keyed by everything they read, shared
by `PersonaOrder` and `Scoring` through `PersonaBot`; `Scoring` and
`PersonaOrder` lost `Copy` and are made by `new`). It took about 40% off
a Hardcore try with the same scores. The engine's copies of
`approach`/`danger`/the threat areas carry it over: engine#2131 and
engine#2148 don't cover it, so this ticket adds it to them (through the
`engine-change` skill, with Nick's OK) or keeps the memo on the game's
side of the `Evaluate`/`Order` it plugs in. The memo's tests
(`persona/memo/tests.rs`) go with it.

**The hook chain** (2026-11-16, either order): if this lands after 1095, the bots' targets stay "units hostile to the player", never `Faction::Enemy` alone, because beasts are a third hostile army. If it lands after 1276, carry over the `grinder` field of `Targets` and `targets.ron` and the grinder margin.

## Nick input

None. Persona choices and reports remain unchanged, verified by tests and
seeded comparisons. No gameplay sign-off after merge. Any questions about
how useful the personas feel remain the Act 1 playtest's concern (1064),
not a prerequisite for this mechanical adoption.

## Scope

**In:**
- `crates/bots/src/persona.rs`: engine `Weights`, `Weighted` and
  `Persona<PersonaGame>` from 2130; `Threats`/`GoalDistance` from 2131;
  `TacticsOrder`/`OrderHooks` from 2132.
- `crates/bots/src/playtest.rs`: `Targets<Difficulty>` and its tier bands,
  floors and median comparisons from 2129. Keep the game's file reader.
- Enemy AI's per-faction/movement-type distance field to hostile
  targets on `GoalDistance<MovementTypeId>`, one per faction in the
  Planner's existing `RefCell` map. The escape and raid flows stay on
  `path::flow_field` (their goal tiles cost terrain).
- `trpg_core::movement`'s `attack_tiles`, `threat_area`, `danger_zone`
  and `threats_at` as adapters over `shuyi_core::threat`, with their
  signatures unchanged so the ui, AI and bots callers don't change.
  The game keeps `Reach`'s stop tiles, the hostility filter,
  `MoveError::UnknownUnit` and the ranges hook (`threat_ranges`), and
  `danger_zone`'s empty answer stays a map-sized (W×H) set, not the
  engine's 0×0.
- Game-owned semantic hooks: feature counts in `Tally::between`, forecast,
  lord/HP caps, command classification and AI pick, talk handling,
  `PersonaBot`, `BattleMeasures`, `BattleEntrant`, and the personas/targets'
  values. Keep the 16 named features and every integer weight exactly.
- Keep `BattleMeasure` and each measure's name as well as
  `BattleMeasures`; the CLI and its consumers use those names. Map the
  old `faster` target to the engine's `medians` entry with the same
  values, and keep `Targets::from_ron` as the game's file reader.
  That includes 0527's per-unit measures (`dealt <name>`, `kills
  <name>`, `exp <name>`, `levels <name>`, a 0 left out, read with
  `trpg_bots::unit_measure`) and `BattleMeasures::units`; `can_hurt`,
  `enemies_hurt` and `flags` (`crates/bots/src/units.rs`) stay the
  game's.
- `crates/bots/src/record.rs` `seize_field` (about lines 214-229): one
  more hand-written distance field with free entry onto the goal tile,
  which is `GoalDistance`'s rule (found by the sweep 1397).
- Update the friction log, bots boundary row and ADR-0095 ownership notes.

**Out (do not do):**
- CLI/history/workflow adoption, summary lines and xtask deletion: 1207
  depends on this one and owns those original 1180 requirements.
- Tuning settings, weights, floors, success rules or measures. Human
  comparison is 0508's; campaign runs are 0512's; modkit is 1021's.
- New game design or a new engine bot API.

**Either order with 0450:** if it is done, use its shared stationary
threat helper in the `Threats` hook; if not, keep today's stationary
rule in the game hook and 0450 changes that hook when it lands. 0516's
feature-count fix is already done: preserve its corrected `approach`
and `enemy_fell` counts in game-owned `Tally::between`.

**Either order with 0507, 0508, 0512 and 1021:** if one is done, adapt
its shared bot types or persona-file reader to the engine-backed types
here, without changing its report or command; if not, its ticket uses
those types when it lands. CLI migration is 1207's, in either order
with those consumers. 0509 is done: preserve its autobalance behavior
and report while changing the common bot types.

## Implementation steps

1. Save seeded persona/baseline measures and command traces before editing
   on the current pin; use Chapter 1 and the existing escape/retreat test
   fixtures, 20 seeds each. Record inputs and ignore wall-clock timing.
2. Replace scoring with engine weighted arrays, preserving all feature
   names/counts and persona values. Compare the decoded settings/weights
   against an explicit pre-migration table in tests.
3. Replace danger maps with `Threats<UnitId>` built from stop tiles and
   attack ranges; stationary enemies use `strike_area_from`. Forecasts,
   exposed/counter damage caps and the lord-alone rule remain game hooks.
   Replace goals with movement-type-keyed `GoalDistance`.
   In `crates/core/src/movement.rs`: `threat_area` is
   `strike_area(reach.stoppable(), ranges)` (still empty for no ranges);
   `attack_tiles` is `strike_area(stoppable, &[(min, max)])` minus the
   stops; `danger_zone` collects each hostile unit's `Threat<UnitId>`
   into a `Threats` and answers `zone()`, or a W×H empty set when there
   are none; `threats_at` keeps its moved-unit copy and answers
   `reaches(at)`, with `strike_area_from` for a `Stationary` unit.
4. Implement `OrderHooks`: preserve the existing strike ordering and
   forecast key, stationary-before-moving heal order, step/end/drop/other
   categories and `next_command` tie behavior. Use `TacticsOrder` rather
   than moving the old ranking algorithm to another game file.
   In particular, a strike keeps `(expected dealt, -expected taken)`
   and its action-without-target/tile `way`; heals are `Extra` group 0
   ranked by missing HP with stationary heals before moving ones;
   `Wait` is `Step`, `EndPhase` is `End`, `Equip` and `Talk` are `Drop`,
   and the remaining commands are `Other`.
5. Use `Targets<Difficulty>` (derive `Ord` only as necessary), keeping
   tier values and entrant names. Move the AI's hostile-target flow
   (`flow` and `flow_field` in `crates/core/src/ai.rs`) and its `danger`
   cache to the same engine helpers without broadening the legal-command
   set. Delete the geometry-only proptest `attack_tiles_match_brute_force`
   (`crates/core/src/movement/tests.rs`); keep the picture, Hold the Ford,
   hostility and never-moves tests as adapter tests.
6. Re-run step 1 and require equal command traces, per-try measures and
   verdicts. Keep a small representative trace fixture as a regression
   test. Update ownership docs and measure removals across all spellings.
7. Leave the existing xtask playtest working for 1207's baseline. Record
   completed engine reuse and the precise remaining 1207 pieces.

Expected size: about 180 added production lines and 450 removed, plus
about 25 more removed from `movement.rs` and 12 from the AI's target
flow (2026-11-03 audit), and about 50 test lines; planned under 1,800 changed lines including docs
and this ticket's move. The former command/workflow work is now 1207,
not an optional split based only on added production lines.

## Acceptance criteria

- [ ] Pin is past the eight named engine tickets (engine#2148 included);
      `ticket-lint --check-engine` passes.
- [ ] Seeded command traces, per-try measures and verdicts agree with the
      pre-migration baseline, including retreat/escape and stationary
      enemies. Existing AI and `crates/bots/tests/baseline.rs` tests pass.
- [ ] Decoded personas/targets retain every weight/setting/band/floor;
      `unknown_entrants` is empty for baseline/casual/normal/hardcore.
- [ ] Tests compare the 16 feature names, persona settings, weights and
      decoded target numbers against an explicit pre-migration table;
      the old `faster` comparison is represented by the same median rule.
- [ ] Game-local generic score accumulation, threat storage/danger sum,
      goal-distance traversal, candidate ranking and target evaluation
      are removed, not renamed. Semantic hooks remain game-owned.
- [ ] `attack_tiles`, `threat_area`, `danger_zone` and `threats_at` in
      `crates/core/src/movement.rs` answer through `shuyi_core::threat`
      with no diamond loop of their own; their existing callers and
      tests pass unchanged, and an empty `danger_zone` is map-sized.
- [ ] The AI's hostile-target flow is a `GoalDistance`; the escape and
      raid flows are unchanged, and the seeded traces above agree.
- [ ] The existing xtask playtest still works; 1207 has the remaining
      CLI/history/workflow handoff and the friction log records this step.
- [ ] Completion notes name the seven engine PRs/revisions and record
      production-line counts before this ticket, so 1207 can verify the
      original combined reduction of at least 700 production lines.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: existing feature counts, danger/HP/lord caps, stationary threats,
  candidate order and target tests through engine-backed implementations.
- Integration: seeded traces/measures, unchanged AI baseline, decoded
  persona/target-value equality. Behavior tests read state, not pixels.

## Completion notes

*(Filled in by the session that completes the ticket: baseline comparison,
engine APIs used, removals, deviations and the remaining 1207 handoff.)*
