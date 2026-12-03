---
id: "1454"
title: "The menu hand at half the font's pixel at every window scale"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1454 — The menu hand at half the font's pixel at every window scale

## Context

1379's starting rules for the picture look's menu hand
(`docs/design/look-and-feel.md`, *Windows (the picture look)*, *Sizes*
and *The nudge*): at window scale 2 the hand is half the font's pixel
(one screen pixel a picture pixel), at scale 1 the font's pixel, at
other scales the nearest whole number of screen pixels; it nudges 0, 1,
2, 3, 2, 1 **screen** pixels toward the row.

A sprite is placed in console pixels (two screen pixels at scale 2), so
1382 drew the hand's 28 × 20 picture at 14 × 10 console pixels (exact at
scale 2, half size at scale 1, uneven at scale 3) and its nudge at 0, 1,
1, 2, 1, 1 console pixels (0 to 4 screen pixels at scale 2:
`frames::cursor::NUDGE`). The engine already lays out a nine-slice at a
half step in screen pixels (`NineSlice::half_step`, `SliceBand`,
`Sprite::on_screen`); a whole sprite and its offset have no such way.

## Nick input

None (1379's rules; only the engine's means are missing).

## Scope

**In:**
- An engine way to draw a whole sprite at a zoom below one console
  pixel and offset it by screen pixels, laid out by the backend where it
  knows the scale (an engine ticket by the `engine-change` skill, with
  Nick's OK before the engine PR).
- The game's hand at 1379's sizes and nudge with it; `NUDGE` back to
  1379's screen pixels.

**Out (do not do):**
- The cursor on the engine's own screens (1453).

## Implementation steps

1. Estimate the lines (ADR-0092); the engine ticket, Nick's OK.
2. The engine change, the pin move, the game's hand.
3. `frame-png --scale 1`, 2 and 3 of the unit menu.

## Acceptance criteria

- [ ] The hand is 28 × 20 screen pixels at scales 1 and 2, and its
      nudge steps 0, 1, 2, 3, 2, 1 screen pixels at scale 2 (unit tests
      of the laid-out sprite at each scale).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hand's screen rectangle at scales 1 to 4 and each nudge step.

## Completion notes

*(Filled in by the session that completes the ticket.)*
