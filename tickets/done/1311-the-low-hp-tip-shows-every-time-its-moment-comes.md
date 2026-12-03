---
id: "1311"
title: "The low-HP tip shows whenever its moment comes"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
blocks: ["1064"]
nick_input: none
completed: 2026-12-03
---

# 1311 — The low-HP tip shows whenever its moment comes

## Context

Nick, after watching a new player play Chapter 1 (2026-11-22):

> "The tip for low hp (rewind / potion) is not consistently appearing
> via trigger"

The tip is `low_hp` in `assets/data/tips.ron` (around line 60), trigger
`FirstLowHp`. The check is in `crates/ui/src/screens/battle/triggers.rs`
(`BattleScreen::triggers_now`, around line 99): any player unit with
`hp > 0 && hp * 2 <= max hp`. It runs every frame from
`take_in_tips`, called at the start of `update_frame`
(`screens/battle/mod.rs`). Whether it shows is decided in
`crates/ui/src/screens/battle/guide.rs`:

- `Guide::due_tip` shows a tip only in the player phase, with no banner,
  nothing playing (combat, EXP, level up, a queued scene, notes) and no
  screen over the battle;
- `shown_tip` holds every tip back while a lesson is open **or is the
  next one**, and Chapter 1 has many lessons (1304);
- the queue is first in, first out;
- `take_in_mode` and `set_covered` drop queued tips through `go_stale`
  (`screens/battle/tips.rs`); the trigger fires again on the next frame
  only while the unit is still at half HP or lower;
- a tip is saved as seen in `TipsSeen` once drawn (0467), per profile.

Likely causes of "not consistently": a unit hurt in the enemy phase and
healed (or killed, or rewound past) before the player phase settles, so
the moment passes before any frame may show it; the lesson queue holding
it the whole battle; the tip going stale on a mode change in the same
frame the trigger stopped holding. 1292 ("a tip that misses its moment
waits for the next") fixed one such case. 1310 rebuilds the triggers as a
registry; this fix is independent of it (either order works: if 1310 is
done first, put the fix in its `low_hp` predicate row).

## Nick input

None. Verified by the tests below; the Act 1 playtest (1064) checks it in
play.

## Scope

**In:** find every case where a player unit reaches half HP or less in
Chapter 1 and the tip never shows; a failing test for each; the fix.
The rule to keep: the first time a player unit is at half HP or less,
the tip shows at the next moment a tip may show (the player phase,
settled), even if the unit has since healed, unless the unit is dead or
the battle ended.

**Out (do not do):** changing the tip's text (dialogue writing is
paused); new tips; the lesson order.

## Implementation steps

1. Write failing tests in `crates/ui/src/screens/battle/tip_tests.rs`
   for: hurt in the enemy phase, then healed before the player phase;
   hurt while a lesson is next; hurt during a mode change; hurt, then
   rewound to before the hit (decide: the tip still shows once, since the
   player saw the danger).
2. Make the trigger latch: once seen at half HP, the tip stays queued
   until shown (it does not go stale on mode changes or covers), like
   1292 did for others.
3. If lessons hold it for a whole battle, let `low_hp` jump the lesson
   queue at the next lesson gap (it teaches Rewind, which saves a run).
4. Replay a bot's Chapter 1 record where a unit drops to half HP
   (`cargo shuyi playtest`, the casual persona) and check the tip's
   `TipsSeen` entry is written.

## Acceptance criteria

- [x] Each case in step 1 has a test that failed before the fix and
      passes after.
- [x] `a_badly_hurt_unit_shows_the_low_hp_tip` and the other tip tests
      still pass.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit/integration: the battle screen through the headless Harness, in
  `tip_tests.rs`.

## Lesser targets

The Playdate uses the same guide; nothing extra.

## Completion notes

Why it went missing: a queued tip is dropped when the battle's mode
changes or a screen covers it (1292), and `low_hp` fired again only while
the unit was still at half HP. Each of these lost it for good: the
enemy's AI starting to act after the hit (Idle to an AI action) with the
unit healed by then; a rewind past the hit (the rewind screen covers the
battle, and the unit is whole again); a lesson holding the tip while the
player selects a unit and heals. And Chapter 1's lessons run straight
into one another (the next opens in the frame the last is done), so a
tip held by them waited for the last one.

The fix:

- `triggers.rs`: the battle notes the first unit of the player's seen at
  half its HP or less (`low_hp_unit`, checked at each frame's start and
  end). The `low_hp` row now holds from then on while that unit stands
  and the battle is on, healed or rewound or not, so the tip is queued
  again every frame until it shows. Once seen, `TipsSeen` keeps it from
  queuing again.
- `guide.rs`: at a gap between two lessons (one just done, the next not
  open yet) the low-HP tip goes before the next lesson. It never shows
  over an open lesson, and the lesson order is unchanged.

Tests (`tip_tests.rs`), each failing before the fix:
`a_unit_hurt_in_the_enemy_phase_and_healed_shows_the_low_hp_tip`,
`a_unit_hurt_under_a_lesson_shows_the_low_hp_tip_before_the_next`,
`a_unit_hurt_under_a_lesson_and_healed_as_the_mode_changes_shows_the_tip`,
`a_unit_hurt_then_rewound_past_the_hit_shows_the_low_hp_tip`; and the
rule's exception, `the_low_hp_tip_waits_for_no_unit_dead_since`.

Deviations:

- "Hurt while a lesson is next": the next lesson opens in the same frame
  the last one is done, so there is no frame in which a lesson is only
  "next". The test hurts the unit under the open lesson, then the tip
  shows in the gap before the next one.
- "Hurt during a mode change" is tested as the unit healed in the frame
  the mode changes, while a lesson holds the tip; the enemy-phase case is
  the same mode change (Idle to an AI action).
- "Hurt, then rewound": a hurt unit's tip is due at once and takes the
  Rewind key, so the realistic way to rewind past the hit first is with
  a lesson holding the tip. The test does that.
- Step 4: the bots' `playtest` plays the rules alone, without the battle
  screen, so it never writes `TipsSeen`. Chapter 1's recorded winning
  playthrough (`ch01_winning.ron`) is played through the real game
  instead, with the tips on, in a new test
  (`ch01_tips::the_recorded_playthrough_shows_the_low_hp_tip`): a unit
  drops to half HP, and `low_hp` is written to `TipsSeen`.
  `playthrough::play_in_game_with` runs a check between its commands.

### For the Act 1 playtest (1064)

- *The agent's starting rule:* once a unit of the player's has been at
  half HP or less, the low-HP tip shows at the next moment a tip may show
  even if the unit was healed or the hit was rewound, unless that unit
  has died or the battle has ended (ticket's rule; rewound decided as in
  the ticket).
- *The agent's starting rule:* the low-HP tip goes before the next
  Chapter 1 lesson when a unit is hurt during the lessons, shown in the
  gap as one lesson ends. Check it doesn't feel like it cuts into the
  lessons.
