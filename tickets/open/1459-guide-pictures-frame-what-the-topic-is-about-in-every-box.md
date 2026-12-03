---
id: "1459"
title: "Guide pictures frame what the topic is about, in every box"
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1459 — Guide pictures frame what the topic is about, in every box

## Context

Nick, 2026-12-03: "a lot of the Vix tutorial popup with embedded animated
guides have a lot of the more important parts cut off or out of frame. It
would be good to ensure they are carrying the most important parts and
scaling appropriately."

0469 gave each Guides topic an acted loop (`docs/design/tutorial.md`,
*A picture of each topic*; ADR-0136), and 1321 put the same loop in Vix's
tip and lesson boxes. Each loop is a staged game whose screen is cropped
around **one cell**: `GuidePicture::centre`, moved by `Step::Show`
(`crates/content/src/guide_picture.rs`; the rows are in the private
repository's `content/data/guide_pictures.ron`).
`Picture::crop(cols, rows)` (`crates/ui/src/screens/battle/guides/picture.rs`)
cuts `cols × rows` cells of the staged screen around that cell, at 1:1,
clamped to the screen.

The centres were picked for Guides' window, `PICTURE` = 32 × 12 cells
(`crates/ui/src/screens/battle/glyph/guides.rs`). Vix's box crops the same
centre to `PICTURE_CELLS` = 16 × 8 cells (`crates/ui/src/tips/glyph.rs`,
4 × 4 map tiles, the face's size): half as wide and two thirds as tall.
So whatever sits away from the centre — the unit menu beside a unit, the
forecast, the side panel, the target of an attack, the tile a unit walks
to — falls out of the box's crop. Nothing in the data says *what* must be
seen, only a point, and nothing scales: a part that is too big for a box
is simply cut.

1431 (the Guides screen cut off at its top left on the Steam Deck) may
share a cause (a crop near the map's corner); either order works: if 1431
lands first, keep its test; if this lands first, run 1431's reproduction
on the new crop and say in 1431 whether it still happens.

1427 stages the topics turn 1 can't show. Either order works: if 1427 is
done first, its rows get regions here; if not, add a line to 1427 that its
rows name a region (this ticket's format).

## Nick input

None. His note above is the request. Verified by `frame-png` pictures of
every topic in both boxes (checked locally; the PR's pictures staged on
the public Quick Battle, as 1321's were, because Chapter 1's map may not
be in a public picture: ADR-0118). What's left to judge by playing (the
scale he likes, the box's size) goes on 1064's checklist.

## Scope

**In:**
- **A region, not a point.** `GuidePicture::centre` becomes
  `GuidePicture::show: Rect` (cells of the staged screen: the part of the
  screen the topic is about at the loop's start), and `Step::Show` takes
  a `Rect` too. The file keeps reading the old `centre:` / `Show((x, y))`
  form for one PR only if that keeps the private and public changes in
  step; otherwise both move together (the `content-change` skill's pin
  file).
- **Each box fits the region.** `Picture::crop` becomes
  `Picture::frame(cols, rows)`: the crop is centred on the region and,
  where the region fits the box at 1:1, is exactly today's crop; where it
  doesn't, the staged screen is shown **scaled down** so the whole region
  fits, at the largest whole-or-half scale that fits (1, 1/2), never
  below 1/2. *Claude's starting rule*, recorded in
  `docs/design/tutorial.md`'s *A picture of each topic*.
- **Scaling the staged frame** follows ADR-0038: the picture stays the
  real game's cells and sprite items. Before writing it, search the
  engine (`cargo shuyi docs "draw a buffer scaled"`, `"painted picture"`,
  `"blit"`) for a way to place one `GlyphBuffer`'s cells and sprites into
  another at a scale. If there is none, follow the `engine-change` skill
  (Nick's OK before an engine ticket or PR) and meanwhile ship the
  fallback below, marked `// engine-friction: engine#NNNN`.
- **Fallback with no engine change:** the tip box's picture grows to the
  largest size the box's rules allow (it may not pass half the map view:
  1321's rule) and each region is picked to fit it at 1:1. Choose this
  only if the engine route is refused or blocked; say so in the
  completion notes.
- **Every row's region**, written by watching each loop: what the topic is
  about at each moment (the cursor and its tile; the unit, its path and
  menu; attacker, target and forecast; the screen a step opens). Every
  lesson and tip that has a picture.
- **A check** in `trpg_content::guide_picture`'s loader: a region lies
  inside the staged screen (the console's size) and is not empty.

**Out (do not do):**
- New topics or new loops (1427); what a loop acts out
  (`docs/design/tutorial.md`'s table).
- The box's text, face or layout beyond the picture's size (1321's rules
  stand; dialogue writing is paused).
- Window frames cut off or overlapping (1460).
- The Playdate: no pictures below the `Full` tier (`picture::shown`).

## Implementation steps

Expected size: about 250 production lines (the region type and its
loader check, about 40; `Picture::frame` with scaling, about 80, or more
on the engine route; the two skins' calls, about 20; the rows, about 60 of
data), and about 250 of tests. Judged against 1321 (114 lines).

1. Render every topic's loop in both boxes as it is today
   (`cargo run -p trpg-tools --features private-assets -- shuyi frame-png
   out.png --battle ch01 --keys "…" --apng --every 0.1 --count 64`;
   Guides via the map menu, the tip box by its trigger) and list, per
   topic, what is cut. Keep the list for the completion notes.
2. Engine search for a scaled blit (above); decide the route.
3. `Rect` regions in `crates/content/src/guide_picture.rs` (`GuidePicture`,
   `Step::Show`, the raw file types, the loader's check).
4. `Picture::frame` in `guides/picture.rs`; the Guides skin
   (`glyph/guides.rs`) and the tip box (`screens/battle/guide_picture.rs`,
   `BoxPicture`, `tips/glyph.rs`) call it with their sizes.
5. Rewrite every row of `guide_pictures.ron` with its region (the private
   repository, `content-change` skill); render step 1's pictures again and
   check each topic shows its whole region in both boxes.
6. The starting rule in `docs/design/tutorial.md`; run the gates.

## Acceptance criteria

- [ ] For every topic with a picture, the frame shown in the tip box and
      in Guides contains the topic's whole region at each `Show` step
      (test below).
- [ ] A region that fits at 1:1 shows at 1:1 (today's look unchanged).
- [ ] A region outside the staged screen, or empty, is a loader error.
- [ ] Before and after `frame-png` pictures of the worst topics from step
      1, staged on the public Quick Battle, in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Picture::frame` keeps a region whole at 1:1 when it fits, scales
  to 1/2 when it doesn't, clamps to the screen's edges; the loader's
  region checks.
- Integration (private assets, beside 0469's
  `every_topics_picture_plays_its_loop_in_its_battle`): for every topic,
  at every `Show` step, both box sizes' frames cover the region.
- Look test: the tip box with a scaled picture draws its sprites inside
  the picture's place.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
