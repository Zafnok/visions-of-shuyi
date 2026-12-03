---
id: "1459"
title: "Guide pictures frame what the topic is about, in every box"
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
blocks: ["1064"]
nick_input: none
completed: 2026-12-03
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

- [x] For every topic with a picture, the frame shown in the tip box and
      in Guides contains the topic's whole region at each `Show` step
      (test below).
- [x] A region that fits at 1:1 shows at 1:1 (today's look unchanged).
- [x] A region outside the staged screen, or empty, is a loader error.
- [ ] Before and after `frame-png` pictures of the worst topics from step
      1, staged on the public Quick Battle, in the PR. *Partly:* the
      PR's pictures are cut from Chapter 1's loops at moments with no
      map in them (Deviations).
- [x] All gates in the `run-gates` skill pass.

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

**Route: the fallback, with an engine ticket.** The engine has no way to
place one buffer smaller in another: `blit` copies at 1:1 only, a
backdrop zooms in (whole 1–4) and never out, and painted pictures are
pixels a skin makes (`cargo shuyi docs "draw a buffer scaled"`, `"blit"`,
`"painted picture"`, pin `81ff016`). Nick approved an engine ticket
(2026-12-03): engine#3287, a backdrop drawn at half size, in its
ticket-only PR ibasho-corp/shuyi-engine#816. Meanwhile this ships the
fallback, marked `// engine-friction: engine#3287 (game 1461)`; 1461
switches to half size once the pin has it.

**Built:**

- `trpg_content::guide_picture::Rect` (cells): `GuidePicture::show` and
  `Step::Show(Rect)` replace `centre` and `Show((x, y))`. The loader
  refuses a region that is empty or not wholly on the staged screen
  (`SCREEN`, 100 × 32: the PC's console, the only one with pictures; a
  ui test keeps them equal). Private and public files moved together
  (no old form kept).
- `Picture::frame(cols, rows)` replaces `crop`: the box's cells at 1:1,
  centred on the region (`frame_at`: as many cells each side, the odd
  one after), moved back onto the screen; `Picture::region()`. Guides
  (`guides.rs`) and Vix's box (`BoxPicture::frame`) call it with their
  sizes. A region that fits is exactly 0469's crop (a test: the 32 × 12
  frame of a region around (20, 14) is the old crop from (4, 8)).
- Vix's picture grew from 16 × 8 to 22 × 12 cells (`PICTURE_CELLS`):
  the widest with which every tip and lesson still fits over the map
  view beside the face, a lesson's box within half the map (24 wide
  fails on the *Moving a unit* lesson's text; 22 × 13 fits too, 12 rows
  keep a row of room and are six map tiles). Its text room beside face
  and picture is 24 cells.
- Every row of the private `content/data/guide_pictures.ron` names its
  region, picked by watching each loop (a throwaway dump of the staged
  screen as text, the cursor's and units' cells, and `frame-png`
  renders of each moment), each fitting 22 × 12. New `Show` steps (no
  change to what a loop acts out or its timing; a wait split in two
  where needed): *Moving a unit* pans to the unit and its menu after it
  walks; *Wading* pans up its blue tiles to the river; *Attack forecast*
  returns to the sergeant and its menu after backing out. *Zooming the
  map* keeps one region (its two `Show`s are gone).
- ADR-0140 (extends ADR-0136); `docs/design/tutorial.md`'s starting rule.

**What was cut before (step 1), per topic, in Vix's 16 × 8 box** (the
32 × 12 Guides crop showed most of it):

- *Moving the cursor*, *Finding your units*: half the party; the cursor
  left the box on its way round.
- *Played on the keys*: the map menu's left half; in Options, "Key
  bindings" as "ings" and its highlight.
- *Moving a unit*: the tile it walks to and its menu (only its left
  edge).
- *Attacking*, *Combat Arts*, *Attack forecast*: the brigand and the
  menu; the forecast's middle 16 columns (no names, no "11 dmg"); the
  fight showed the grass between the fighters, neither of them; the
  Arts list's names cut at the left.
- *Ending the turn*: the question's middle ("with 6 units").
- *Enemy phase*: the fight's grass beside the sergeant; after it, the
  map without the brigand and the sergeant.
- *Skills*: "lls", "nspire", the effect line's start.
- *Terrain*: the tile's name in the side panel ("Forest" from its
  fourth letter).
- *Wading*: the river (two rows above the box).
- *Threat arrows*: the brigand whose arrow reaches the path.
- *Danger zone*, *Zooming the map*: mostly fine.

**Still cut in Vix's box (1461 fixes them at half size):** the
forecast's last column (the enemy's HP after: "HP 20 → " without its
"9"; its axe's "20"), a fight shows only the fighter the blow lands on,
the end-turn question loses "ready?", a skill's effect line loses its
end, the Arts list loses its cost column's last letters, the zoomed-out
map shows the party's corner. Guides' 32 × 12 shows all of these but
the fight's other fighter.

**Deviations:**

- No scaling: the engine can't draw a picture smaller (above), so the
  unit test "scales to 1/2 when it doesn't fit" is 1461's; here a
  region too big for a box shows its middle (tested), and the
  integration test requires every region to fit both boxes.
- Regions are screen cells written in the picture look. The glyph look
  draws the map smaller and centred, so a region on the map frames
  another part of it there (windows frame the same). Follow-up 1462
  names map regions in tiles.
- The PR's before/after pictures are cut from `frame-png` renders of
  Chapter 1's staged loops at moments with no map in them (the
  forecast, the fight's stage, Options, a unit's details), not staged
  on the Quick Battle: they show no map, which is what ADR-0118 keeps
  private, and the Quick Battle can't reach a forecast on its first
  frames without staging a battle file.
- 1431: its first suspect (a crop starting at a negative cell) can't
  happen with `frame_at` (property test); the Deck itself wasn't run.
  Noted in 1431.
- 1427 was not done: its clause settled (its rows name a region in
  this format, fitting 22 × 12).

**Follow-up tickets:** 1461 (half-size pictures, blocked by
engine#3287), 1462 (regions in tiles for the glyph look); engine#3287
(ibasho-corp/shuyi-engine#816, a ticket-only PR).

Friction: estimate 80 production lines (the region type and check, the
frame, the calls; judged against 1321's 114), measured 60 (0.75×).

### For the Act 1 playtest (1064)

- *Claude's starting rule:* Vix's tip and lesson boxes are bigger with a
  picture, 22 × 12 cells (about 5 × 6 map tiles; was 4 × 4), so a
  lesson's box with a picture is 14 rows tall, nearly half the map
  view. Is that too much map hidden, or is the picture worth it?
- *Claude's starting rule:* each picture shows the part the topic is
  about at the game's own size, centred; where that part is wider than
  Vix's box (the forecast, a fight, the end-turn question), it shows its
  most important part until 1461 shows it whole at half size. Are the
  right parts kept?
- In the glyph map look, pictures on the map may frame the wrong tiles
  until 1462.
