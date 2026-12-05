---
id: "1470"
title: "The hits' flipbook on the engine's animation clips"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 1470 — The hits' flipbook on the engine's animation clips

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

- [x] `grep -rn "engine#2231" crates/` finds nothing.
- [x] The flipbook's and the bursts' tests pass unchanged in what they
      check (the frame at each time, `None` after a once row ends).
- [x] The fight's snapshots don't change.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing flipbook tests, plus one at a looping row's
  wrap and one past a once row's end.

## Completion notes

- `Flipbook` keeps `image`, `frame_px` and `anchor`; its `rows`, `ms` and
  `loops` became `clips`, one engine `AnimationClip<ImageRect>` per row
  built in `read` (`ImageRect::cell`, `Repeat::Loop` or `Repeat::Once`).
- `frame_at` is the clip's `index_at`, `None` once a once clip has
  `ended` (the engine's clip holds its end frame; the game's is gone);
  `length_ms` is the clip's `cycle_ms` (one pass, for a looping row too,
  as before); `rect` reads the clip's frame and now gives an
  `Option<ImageRect>` (`None` for a row or frame the sheet hasn't). Its
  one caller, the picture look's burst sprite, returns `None` with it.
- The bursts' content test checks the same numbers through the clips
  (12 frames each, 50 ms each, the arrow's rows looping).
- New tests: a looping row's wrap (last frame, then the first), and a once
  row past its end at several times up to `u64::MAX`.
- The `engine-friction: engine#2231` marker is gone; the gates pass and
  no snapshot changed.
- Friction: estimate 20 added, measured 27 (1.35×), under 2×.

No deviations, no follow-up tickets.

### For the Act 1 playtest (1064)

Nothing for the playtest: no change to which frame shows when.
