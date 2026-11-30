---
id: "1182"
title: "The game's frame-png winds the crank with the engine's `--crank` step: delete the game's own `--crank` and `--then-pad`"
type: infra
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: ["engine#2540"]
nick_input: none
completed: 2026-11-30
---

# 1182 — frame-png's crank step from the engine

## Context

2026-11-17 friction sweep: folded into 1170 (its engine blocker,
engine#2540, is pinned); 1170 moves this ticket to `done/`.

Ticket 1039 needed a picture of the Playdate's rewind screen, which only
the crank opens. The engine's `frame-png` script (`shuyi_cli::frame_png`)
had `--keys`, `--pad` and `--wait` but no crank step, so the game added two
options of its own to its `GameTools` in `crates/tools/src/game_tools.rs`:
`--crank DEGREES` and `--then-pad BUTTONS`, played after the script's steps
(the `After` steps of `Start`), marked `// engine-friction: engine#2540`.
Engine ticket 2540 adds `--crank` as a script step, in order with the
others. The friction row is 1039's in `docs/engine/friction.md`.

The pin is already past engine 2540 (game PR #482). This is ready; the
remaining work is deleting the game-specific after-script path. Preserve
the engine dependency as the minimum revision requirement.

## Nick input

None. Tooling only; nothing the player sees changes.

## Scope

**In:**
- ~~Move the engine pin past engine#2540 (`cargo xtask engine-pin`,
  `engine-change` skill step 7), with any small fixes the newer engine
  needs.~~ (done by the pin move of 2026-10-29, `c9fb84c9` → `50ae33db`,
  which also deleted the game's `--crank`: the engine's parser takes the
  flag first, so the game's could no longer be reached)
- Delete the game's `--then-pad` option, `After`, and their handling in
  `crates/tools/src/game_tools.rs`; the `frame-png` test that used it
  uses the engine's steps (`--crank -30 --pad East`).
- Update the commands for 1039's pictures if any doc names
  `--then-pad`.

**Out (do not do):**
- Any change to the pictures or the game.

**Either order with 1170:** the pin move of 2026-11-01 moved the Playdate's
A and B to East and West (engine 2410), and the examples below use them.
Whichever lands second proves the crank/pad sequence still reaches rewind
and its help names agree.

## Implementation steps

1. ~~Move the pin (`cargo xtask engine-pin <rev>`), build, fix what the
   newer engine needs.~~ (done by the pin move of 2026-10-29, `c9fb84c9`
   → `50ae33db`)
2. Remove `OPTIONS`' `--then-pad` entry (the array back to 6),
   `Start::after`, `enum After` and the loop after `script.play`.
3. Rewrite `the_crank_and_buttons_after_the_steps_open_the_rewind_screen`
   in `crates/tools/src/game_tools/tests.rs` on the engine's step (a
   script with `--crank -30` shows `rewind`).

## Acceptance criteria

- [x] `cargo shuyi frame-png r.png --playdate --pad "DpadDown East" --wait 0.1 --pad "DpadLeft East" --wait 0.1 --pad East --crank -30`
      shows the rewind screen (with one more `--wait 0.1 --pad East`:
      see Completion notes).
- [x] No `engine-friction: engine#2540`, `--then-pad`, `Start::after` or
      `enum After` remains in the implementation or current commands.
      Search the behavior and every spelling across `crates/` and current
      docs after merging main, not only the marker. Historical done
      tickets may retain their original descriptions.
- [x] Ordered engine steps `--crank -30 --pad East` reach the same
      rewind state and picture as the old after-script fixture; the
      removed `--then-pad` option is rejected instead of silently ignored.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit/integration: the rewritten frame-png test, ordered crank/pad
  steps and rejection of the removed option.

Expected size: about 30 production lines removed and a small test rewrite;
under 500 changed lines including the ticket move.

## Completion notes

- Deleted the game's `--then-pad` option (`OPTIONS` back to 10, not 6:
  options were added since the ticket was written), `Start::after`,
  `enum After`, the loop after `script.play` and the three
  `engine-friction: engine#2540` markers in
  `crates/tools/src/game_tools.rs`. Engine#2540 stays the minimum
  revision: the pin is past it (`docs/engine/pins.md`, PR #162 row).
- The test is now
  `the_crank_step_in_order_with_the_buttons_opens_the_rewind_screen`:
  `--then-pad` is refused by the parser, and the engine's ordered
  `--crank -30` then `--pad East` still shows `rewind`.
- Deviation: the acceptance command as written shows `battle`, not
  `rewind`. The objective's banner (0481) takes one more `East` before
  turn 1; `... --pad East --wait 0.1 --pad East --crank -30` shows
  `rewind`, as the test's script does. 1170's copy of the criterion is
  corrected, and its Context says 1182 was done first.
- Left as they are: the friction row of 1039 and the pin ledger row
  (history), the 2026-11-27 audit, and the `engine#2540` strings in
  `crates/engine-watch` and `crates/xtask` tests, which are sample text
  for the marker parser, not markers.
- No follow-up tickets.

### For the Act 1 playtest (1064)

Nothing for the playtest: tooling only, the game is unchanged.
