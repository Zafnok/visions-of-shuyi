---
id: "1463"
title: "Options' title plate whole once the engine keeps it on screen"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1463 — Options' title plate whole once the engine keeps it on screen

## Context

1460 made every window's frame and title plate lie whole on the screen
in the picture look, with a guard test over the staged screens
(`crates/ui/src/frames/guard_tests.rs`). One case is the engine's: Options'
panel rises to the screen's top row to hold this game's rows, and its
title's plate reaches above the screen. The engine places that panel,
so 1460 left it to engine#3813 (ibasho-corp/shuyi-engine#818, Nick's
OK 2026-12-03); its test `frames::tests::the_engines_screens_wear_their_frames`
accepts that one plate and nothing else on Options.

## Nick input

None.

## Scope

**In:**
- ~~Move the pin past engine#3813 (the `engine-pin` skill's review and
  ledger section for the engine PRs it passes), unless an `engine-pin`
  PR already did.~~ (done by the pin move of 2026-12-04)
- In `the_engines_screens_wear_their_frames`, put Options through
  `frames::guard_tests::assert_apart` like the other engine screens, and drop
  the accepted plate.

**Out (do not do):**
- Any other screen's layout (1460 did them).

## Implementation steps

1. ~~Pin move (or check the pin is past engine#3813).~~ Done by the pin
   move of 2026-12-04.
2. The test change; run the gates.

## Acceptance criteria

- [ ] Options passes the guard with no accepted case.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the guard over Options, in the picture look.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
