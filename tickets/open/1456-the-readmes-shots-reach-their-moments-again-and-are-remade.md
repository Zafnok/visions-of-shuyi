---
id: "1456"
title: "The README's shots reach their moments again and are made anew"
type: bug
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1456 — The README's shots reach their moments again and are made anew

## Context

1389 made the README's still pictures `shuyi.ron`'s `shots`, remade by
`cargo shuyi frame-png --shots` (with `--features private-assets`), and
a test that fails when one is stale:
`cargo test -p trpg-tools --features private-assets the_readme_s_shots`
(`crates/tools/src/game_tools/tests.rs`,
`the_readme_s_shots_are_what_the_game_draws`). The gates never run it
(ADR-0040), so nothing catches a stale shot.

Found by 1333 (2026-12-03), on `main` at `89b26e88`:

- The test fails on `shots/battle-forecast.png`, first at pixel
  (1116, 0): the window frames 1381 (2026-12-02) and 1382 (2026-12-03)
  put on every panel came after the shots were last made (1378,
  2026-11-27).
- Remaking them is not enough: `combat-scene`'s steps (`shuyi.ron`,
  `shots`, "attacks the archer there instead") no longer reach a fight.
  The remade picture is the lead's action menu with Attack greyed out:
  no enemy is in reach where the steps send the lead. Chapter 1's
  enemies moved since (most likely 0528, "Enemies close in instead of
  waiting", merged 2026-12-03). `battle-forecast`'s steps ("ends turn 1
  and steps the lead up to the brigand who came down") may have drifted
  the same way.
- 1333 adds the stage's bursts: `combat-scene`, made at the right
  moment, shows the sword's sparks too.

## Nick input

None. Verified by the test above and by looking at each remade shot.

## Scope

**In:**
- Fix each shot's steps in `shuyi.ron` so it shows what its comment
  says (`combat-scene` mid-fight on the stage, `battle-forecast` the
  forecast against the brigand), on today's Chapter 1.
- Remake every shot (`cargo run -p trpg-tools --features private-assets
  -- shuyi frame-png --shots`) and commit them.
- The README's text about a shot only if the shot now shows something
  else.

**Out (do not do):**
- Any change to Chapter 1's battle, the AI or the game's look to make a
  shot work: change the steps, not the game.
- Putting the private test in the gates (ADR-0040 keeps the bought art
  out of them).

## Implementation steps

1. Run the test to list the stale shots (it stops at the first; remake
   all, then run it again).
2. For each shot, replay its steps as single frames
   (`cargo run -p trpg-tools --features private-assets -- shuyi
   frame-png out.png --battle ch01 <steps>`) to see where they now go
   wrong; adjust the steps in `shuyi.ron`'s `shots` and their comment.
3. Remake every shot and read each picture.
4. Run the test: it passes.

## Acceptance criteria

- [ ] `cargo test -p trpg-tools --features private-assets the_readme_s_shots` passes.
- [ ] `shots/combat-scene.png` shows the combat stage mid-strike, and
      `shots/battle-forecast.png` the forecast, as `shuyi.ron` says.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing private test; no new one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
