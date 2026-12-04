---
id: "1464"
title: "The hits' flipbook on the engine's animation clips"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1464 — The hits' flipbook on the engine's animation clips

## Context

1333 wrote `crates/content/src/flipbook.rs` (234 lines): a sheet an
artist drew, one row per take or direction, every frame shown for the
same time, played once or looping, placed by its anchor. Which frame
shows is the game's own pure function, `Flipbook::frame_at(row, t_ms)`,
with `length_ms` and `rect`. The file carries
`// engine-friction: engine#2231` (sweep 1397): engine 2231 was parked
then, and the game wrote its own.

Engine 2231 (PR #830) is in the pin since the pin move of 2026-12-04
(`docs/engine/pins.md`): `shuyi_assets::anim` has `AnimationClip<F =
ImageRect>` (frames of `ClipFrame { show, ms }`, a `Direction` and a
`Repeat`), `frame_at(&clip, t_ms)`, `cycle_ms`, `length_ms` and
`ended`, and `AnimationSet`, a picture and its clips by name read from a
RON file (`animation-set`). `cargo shuyi docs AnimationClip` shows it.

Two differences to keep the game's:

- The engine's clip has no rows and no anchor: a row is one clip, and
  the anchor stays the flipbook's.
- A clip that plays once **holds its end frame** (`ended` says it has
  ended); the game's flipbook that doesn't loop is **gone** after its
  last frame (`frame_at` gives `None`). The hits' bursts rely on that
  (`crates/ui/src/screens/battle/stage/bursts.rs`).

## Nick input

None. Nothing the player sees changes.

## Scope

**In:**
- `Flipbook` holds one `AnimationClip<ImageRect>` per row, built in
  `read` from the file's numbers (`frame_px`, `ms`, `rows`, `loops` as
  `Repeat::Loop` or `Repeat::Once`).
- `frame_at`, `length_ms` and `rect` answer from the engine's
  `frame_at`, `length_ms` and the clip's frames; a row that doesn't
  loop gives nothing once `ended`. Callers
  (`crates/content/src/effect/bursts.rs`,
  `crates/ui/src/screens/battle/stage/bursts.rs`) change only if the
  API does (returning the rect in place of a frame number is fine).
- The `engine-friction: engine#2231` marker goes.

**Out (do not do):**
- The tileset's moving frames and trees (`content/src/tileset/frames.rs`,
  `trees.rs`): 1357 moves them, on engine#2359.
- The flipbook files' format: they keep the pack's numbers as written
  (an `animation-set` file lists every frame's rectangle, which the
  game's compact rows would grow into).
- Any change to which frame shows when.

## Implementation steps

1. Write the estimate (ADR-0092): about 40 lines removed, 20 added.
2. Build the clips in `read`; answer `frame_at` and `length_ms` from
   them, keeping "gone after the end" for a flipbook that doesn't loop.
3. Run the flipbook and bursts tests after each step; remove the marker.

## Acceptance criteria

- [ ] `grep -rn "engine#2231" crates/` finds nothing.
- [ ] The flipbook's and the bursts' tests pass unchanged in what they
      check (the frame at each time, `None` after a once row ends).
- [ ] The fight's snapshots don't change.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing flipbook tests, plus one at a looping row's
  wrap and one past a once row's end.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
