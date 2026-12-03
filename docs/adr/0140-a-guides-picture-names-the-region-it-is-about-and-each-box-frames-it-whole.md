# ADR-0140: A Guides picture names the region it is about, and each box frames it whole

- **Status:** Accepted
- **Date:** 2026-12-03
- **Related tickets:** 1459; follow-ups 1461 (half size, on engine#3287)
  and 1462 (the glyph look's map). Extends ADR-0136, whose centre cell
  and crop it replaces.

## Context

ADR-0136 stages each Guides topic's picture in a game of its own and
cuts its frame around **one cell** (`centre`, moved by `Show((column,
row))`). The centres were picked for Guides' 32 × 12 window. Vix's box
(1321) cut the same centre to 16 × 8 cells, so whatever sat away from
it (a unit's menu, the forecast, the target, the tile a unit walks to)
fell out of her box: Nick, 2026-12-03, "a lot of the Vix tutorial popup
with embedded animated guides have a lot of the more important parts
cut off or out of frame". A point says nothing about *what* must be
seen, so no box can know what to keep.

The engine draws a frame of the staged game only at 1:1: `blit` copies
cells and sprites at their size, and a backdrop has a whole zoom 1 to 4
(`cargo shuyi docs "draw a buffer scaled"`, `"blit"`, `"painted
picture"`, engine pin `81ff016`). Nothing shows one smaller.

## Decision

- **A region, not a point.** A picture names the part of the staged
  screen it is about: `show: (x: .., y: .., w: .., h: ..)`, a rectangle
  of cells (`trpg_content::guide_picture::Rect`), and
  `Show((x: .., y: .., w: .., h: ..))` from then on. The loader refuses a
  region that is empty or not wholly on the staged screen, the PC's
  100 × 32 cells (`guide_picture::SCREEN`, the only console with
  pictures; a ui test keeps it equal to `ConsoleSpec::PC`).
- **Each box frames it whole.** `Picture::frame(cols, rows)` cuts the
  box's cells at 1:1, centred on the region (`frame_at`: as many cells
  each side, the odd one after), then moved back onto the screen. A
  region that fits the box is whole in it (a property test).
- **Regions fit the smaller box.** Until the engine can draw a frame
  smaller (engine#3287, 1461), every region fits Vix's box, which grew to
  the largest its rules allow, 22 × 12 cells (`PICTURE_CELLS`), so each
  shows whole in both boxes at 1:1; Guides' 32 × 12 shows more around
  it. An integration test plays every topic's loop and checks both
  boxes at every frame. The code carries
  `// engine-friction: engine#3287`.

## Consequences

- What each picture must show is written down, so a box of any size
  can frame it, and a later box (the Steam Deck's, a half-size one)
  needs no new data.
- A part wider than 22 cells is cut to its most important part until
  1461: the forecast loses its last column (the enemy's HP after), a
  fight shows only the fighter the blow lands on, the end-turn
  question loses "ready?".
- Regions are screen cells, written by watching each loop in the
  picture look. The glyph look places the map differently (a tile 2 × 1
  cells, centred), so a region on the map frames another part of it
  there; windows (the forecast, Options, a unit's details) frame the
  same in both. 1462 names map regions in tiles.
- Vix's box is taller with a picture: 14 rows, a lesson's box still
  within half the map view.

## Alternatives considered

- **Keep the centre, give each box its own centre.** Two numbers per
  step that drift apart, and still no statement of what must be seen.
- **Scale the cells in the game.** A glyph cell can't be drawn smaller
  in the same grid, and drawing the frame's pixels ourselves would be a
  picture made of rectangles, which ADR-0038 forbids. The engine's
  backdrop is the right place (engine#3287).
- **A region in map tiles.** Follows the look and the camera, but the
  windows over the map (the forecast, Options) are not on tiles; left
  to 1462, which may allow both.
