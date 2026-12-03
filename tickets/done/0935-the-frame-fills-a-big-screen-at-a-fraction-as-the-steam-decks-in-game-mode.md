---
id: "0935"
title: "The frame fills a big screen at a fraction, as the Steam Deck's in Game Mode"
type: bug
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 0935 — The frame fills a big screen at a fraction, as the Steam Deck's in Game Mode

## Context

Nick, 2026-11-29, playing the Linux package on a Steam Deck in Game Mode
(engine ticket 3032's listening copy: this game's `main` at 2a4ab1af on the
scratch branch `scratch/engine-3032-listen`): "In game mode, the full screen
is very small, like for the intro dialogue cutscene. It should be fullscreen
to steam deck size."

Why: the game's frame is 800 × 512 (`shuyi.ron`, `targets.desktop`), and
the game leaves `GameSettings::DEFAULT_SCALE` at the engine's default,
`ScaleMode::Integer` (`crates/ui/src/settings.rs`, `impl GameSettings for
ShuyiSettings`, sets no `DEFAULT_SCALE`). In the Deck's 1280 × 800 the
largest whole scale that fits is 1, so the frame is drawn at its own size
in wide borders.

The engine's `ScaleMode::Fit` (engine ADR-0140, at this game's engine pin
230080db: `git grep DEFAULT_SCALE` finds it in `crates/platform/src/app.rs`)
is the largest fraction that fits, drawn sharp, and snaps to the whole scale
when that is at least 9/10 of the fraction. So:

| Screen | `Integer` | `Fit` |
| ------ | --------- | ----- |
| Deck, 1280 × 800 | × 1 (800 × 512) | × 1.5625 (1250 × 800) |
| 1920 × 1080 | × 2 | × 2 (snapped: 2 ≥ 0.9 × 2.11) |
| 2560 × 1440 | × 2 | × 2.81 |
| 800 × 512 window | × 1 | × 1 |

Engine ticket 3012 (the `steam-deck` target, After MVP) also plans the
Deck's own frame and full screen from the start; it was told of this
finding. This ticket is the part the game can do now, and doesn't wait on
it. `shuyi.ron`'s `scale` per target is only what `check --target` reads,
kept equal to `DEFAULT_SCALE` by hand until engine ticket 3242.

## Nick input

None: Nick asked for the frame to fill the Deck's screen. Verified by
`cargo shuyi frame-png` pictures at 1280 × 800 and 1920 × 1080; whether a
fraction looks right on the Deck goes on the Act 1 playtest's checklist
(1064).

## Scope

**In:**
- `ShuyiSettings`'s `GameSettings` impl sets `const DEFAULT_SCALE:
  ScaleMode = ScaleMode::Fit;`.
- `shuyi.ron`: the `desktop` and `web` targets' `scale: fit`, kept equal
  to it.
- `docs/design/` (the page on the window and the frame, or
  `options.md`): the frame fills the window at a fraction on a big screen,
  and why.
- `cargo shuyi frame-png` pictures of the intro's dialogue at 1280 × 800
  and of the battle map at 1920 × 1080, in the PR.

**Out (do not do):**
- A player's own pick of the scale (engine ticket 3240's setting).
- A `steam-deck` target or frame of its own, the Deck's full screen from
  the start, or telling the Deck apart (engine ticket 3012).
- The web build's page size.

## Implementation steps

1. Set `DEFAULT_SCALE` in `crates/ui/src/settings.rs` and `scale: fit` in
   `shuyi.ron`'s `desktop` and `web` targets.
2. Run `cargo shuyi check --target desktop` and `--target web`: the text
   check now runs at the scale drawn; fix what it finds or say why.
3. Take the two `frame-png` pictures and add the design note.

## Acceptance criteria

- [x] At 1280 × 800 the frame is drawn at × 1.5625, 1250 × 800 (a
      `frame-png` picture or a test of the placement).
- [x] At 1920 × 1080 it is still drawn at × 2.
- [x] `check --target desktop` and `--target web` pass.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the placement the game's default gives at 1280 × 800, 1920 × 1080
  and 800 × 512 (engine `shuyi_ui::frame::console::place`).
- Snapshot / integration: the two `frame-png` pictures.

## Completion notes

- **The change itself was already on `main`**: ticket 1320 (PR #959,
  merged 2026-12-02, after this ticket was written from the listening
  copy at 2a4ab1af) set `DEFAULT_SCALE: ScaleMode = ScaleMode::Fit` and
  `scale: fit` on the `desktop` and `web` targets, with ADR-0138 and a
  tools test keeping the two equal. So step 1 had nothing left to do.
- **The placement test** `the_pc_console_fills_common_windows`
  (`crates/ui/src/console.rs`) now places by the game's own
  `ShuyiSettings::DEFAULT_SCALE` (asserted to be `Fit`) instead of naming
  `Fit`, and gains the Deck's 1280 × 800 (1250 × 800, 800/512 = × 1.5625)
  and an 800 × 512 window (× 1). 1920 × 1080 (× 2) was already a row.
- **`check --target desktop` and `--target web`** pass (step 2): nothing
  to fix.
- **Design note**: `docs/design/options.md`, *A big screen*: the rule,
  the sizes per screen and why.
- **Deviation, no `frame-png` pictures**: `frame-png` draws at whole
  scales only (engine 3241, as 1320's notes say), so it can't show
  × 1.5625; the first acceptance box takes the placement test instead, as
  it allows. 1320's `docs/screenshots/1320-after-1280x720.png` shows the
  fraction in the running build.
- No follow-up tickets.

### For the Act 1 playtest (1064)

- On the Steam Deck in Game Mode, the game should now fill the screen's
  height (1250 × 800, thin bars at the sides) with edges softened by at
  most one pixel. Judge whether it looks right there.
