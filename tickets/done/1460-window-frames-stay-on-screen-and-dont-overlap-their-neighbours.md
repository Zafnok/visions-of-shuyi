---
id: "1460"
title: "Window frames stay on screen and don't overlap their neighbours"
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

# 1460 — Window frames stay on screen and don't overlap their neighbours

## Context

Nick, 2026-12-03: "we still have a lot of frames/borders cutting off at the
top or overlapping with each other when it's not appropriate."

The picture look frames every window with the UI kit's nine-slice
pictures: 1380 (the battle's windows), 1381 and 1433 (every other screen,
the engine's screens, the dialogue box, the portraits), 1382 (the menu
cursor). The frames are named in `assets/ui/frames.ron` and turned into a
`PanelLook` by `crates/ui/src/frames.rs` (`frame`, `framed`,
`framed_with`, `plate_behind`, `title_at`); the engine's `panel_border`
draws them over a window's border cells and an `outset` outside it
(5 console pixels for most; 43 for the portraits), pulled in at the
screen's edge, never over the inside.

The windows were laid out for the glyph look, where a border is one cell
and two windows may sit flush or share a row. The pictures are thicker
than a cell (`panel`'s top border is 33 console pixels against a 16-pixel
row) and reach outside the window, so:

- **Cut at the top:** a window on the screen's top row has its frame
  pulled in or cut by the screen, and its title plate with it. 1380's notes
  already name one: "the forecast's plate on the top row has its top cut
  by the screen".
- **Overlaps:** two windows side by side or one above the other draw their
  frames over each other (the side panel and the forecast or unit menu,
  the tip box against the panel or a banner, the dialogue box and the
  portraits touching at 395 pixels: 1433's notes).
- 1381 left to judge "the nested camp box" and "mode select's two rows cut
  the corners".

Some overlaps are meant: a box opened over another (a question over a
menu, the shop's sale box, the fight box over the map) sits on top of
it. Those stay.

## Nick input

None. His note is the request. Verified by `frame-png` pictures of every
framed screen before and after, and a test. What's left to judge by
playing goes on 1064's checklist.

## Scope

**In:**
- **Find every case.** In the picture look at the frame's own size
  (800 × 512) and at the Steam Deck's (1280 × 800), render each framed
  screen in the states the tests already stage (battle: map with side
  panel, unit menu, forecast, unit info, level up, tip and lesson boxes,
  banners, objective page, shop, rewind; dialogue with portraits; title,
  mode select, saves, camp, Preparations, results, class change, world
  map, Options and the engine's screens). List each frame that is cut by
  the screen's edge, and each pair of frames that overlap.
- **Rule** (*Claude's starting rule*, written into
  `docs/design/look-and-feel.md`'s *Windows (the picture look)*): in the
  picture look, a frame and its title plate lie whole inside the screen,
  and two windows shown side by side never overlap their frames; a
  window opened **over** another may cover it. Nested boxes inside a
  window (camp's list) keep their own frame only if it doesn't touch the
  outer one; otherwise they drop it.
- **Fix in the game's layouts, picture look only:** move or shrink each
  window by its frame's thickness, as 1433 moved the portraits up a row
  in the picture look only. The glyph look's layout and snapshots stay
  unchanged.
- **A test that guards it:** over the same staged screens, in the picture
  look, every frame's sprite items (as `frames::tests::assert_framed`
  finds them) lie inside the screen, and no two windows' frames
  intersect unless the pair is in a short list of windows opened over
  others, each with its reason.
- If a case is the engine's (its pull-in at the screen's edge crossing a
  title, or an engine screen's own layout), write the engine ticket with
  the `engine-change` skill (Nick's OK first) and leave that case to it,
  named in the completion notes.

**Out (do not do):**
- Which frame a window wears, or the pictures themselves (1379's
  decision).
- The guide pictures' crop inside Vix's box and Guides (1459), and the
  Guides screen cut on the Deck (1431).
- The menu hand's size (1454) and the engine's screens' cursor (1453).
- The glyph look.

## Implementation steps

Expected size: about 300 production lines (layout constants and offsets
in the picture look across about ten skins) and about 300 of tests (the
guard and its screen list). Judged against 1380's per-window changes.

1. Render step 1's screens (`cargo run -p trpg-tools --features
   private-assets -- shuyi frame-png …`, or the `Harness` in a scratch
   test) and write the list of cuts and overlaps, with pictures kept
   local (Chapter 1's map may not be in a public picture: ADR-0118).
2. Write the guard test first; it fails on the list's cases.
3. Fix each case in its skin, picture look only, starting with the battle
   screen (most windows at once), then dialogue, then the menus.
4. The rule in `look-and-feel.md`; before and after pictures of the worst
   cases (staged on the public Quick Battle) in the PR; run the gates.

## Acceptance criteria

- [x] The guard test passes over every listed screen; it failed before
      the fixes.
- [x] No frame or title plate cut by the screen's top (or any) edge at
      800 × 512 and 1280 × 800, but Options' title plate (engine 3813,
      game 1463).
- [x] Every glyph-look snapshot unchanged.
- [x] Every case found is fixed here or named with its engine ticket.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the guard test (frames inside the screen, no overlap but
  the listed ones) over the staged screens.
- Look tests: the moved windows' frames at their new places.

## Completion notes

- **The list** (step 1): 1380, 1381 and 1433's picture-look tests, the
  battle's states and `frame-png` pictures of the Quick Battle, the test
  scene, Preparations and Options, at 800 × 512 (the Deck shows the same
  100 × 32 console × 1.5625, so the console pixels are the same there):
  - *cut by the screen's top*: the title plates of the forecast, the
    battle's and the town's shop (name and gold), the guides, the dialogue
    log, the world map's panel, a lesson box against the map's top, and
    Options (the engine's);
  - *cut by a bar painted after them*: the side panel's, the forecast's,
    the rewind list's, unit info's and a warning's frames, their bottom
    5 pixels under the battle's key help (the corner studs halved);
  - *overlapping*: a unit menu, a tip or lesson box, the objective page or
    a warning as wide as the map against the side panel; Preparations'
    three lists flush; class change's four columns flush; camp's list
    frame on its panel's; the speaker's plate on the dialogue box 3 pixels
    into the portraits' frames (1433's 395 pixels).
- **The guard** (`crates/ui/src/frames/guard_tests.rs`, a test module):
  `problems` finds each frame by its four corner pieces (and the edge
  pieces between them, so two flush windows' corners never make a third)
  and each title plate, and lists a frame or plate past the screen, a
  frame whose outline something painted later cut, a plate cut, and two
  frames that meet (unless one lies wholly in the other's inside) or a
  plate on another window's frame. `assert_apart` runs it with a list of
  windows opened over others (`Over`: a question, the sale box, unit info,
  the name entry), each named by cells inside it. It runs in every
  picture-look test that stages a screen (in 24 files) and in
  `battle/glyph/apart_tests.rs` (the map and side panel, a unit menu
  beside every tile in view, the map menu, the forecast, unit info,
  the boxes over the map, tips and lessons against the top and the
  bottom, banners, the level-up). With the fixes switched off (every
  window at its glyph place) 21 tests fail; with them all 2,173 pass.
- **The fixes**, picture look only (`frames::place` picks the place by
  look; the glyph look and every snapshot are unchanged):
  - battle: `SIDE_PANEL_FRAMED` (rows 1–28) for the side panel, the
    forecast and the rewind list, their rows moved with it;
    `MAP_BOXES_FRAMED` (1, 1, 67 × 28) for the menus, questions, notes,
    objective page, warning, tips and lessons (the tip box's room and
    the warning's wrap narrow with it); unit info a row shorter; the shop
    and the guides a row down with their lists as long (the blank row over
    the bottom border given up), so the screens' scrolling is unchanged;
  - the dialogue log and the world map's panel a row down;
  - Preparations' Loadouts lists 15, 35 and 46 wide, two columns apart;
    class change's columns 23 wide, 25 apart, from column 1;
  - camp's list drops its own frame (`frames::paint_menu_bare`);
  - the dialogue portraits and their frames 4 pixels higher than their
    row (`frames::paint_lifted`, `FRAMED_LIFT`): no whole-row place
    clears both the caption and the speaker's plate.
- **Deviation, with Nick:** I first moved the dialogue's text box a row
  down, which put its speaker plate on the first line, then showed Nick
  four whole-row layouts (portraits up, box down, box and text down,
  today). Nick: *"these are all horrible and you know it. Either there's
  still overlap or we shrink the text box and it can only fit like 2
  rows."* The sub-row lift keeps the text box as it was. `paint_lifted`
  lifts half-step pieces' `band` with them (their backend lays them out
  from it); marked `engine-friction: no engine ticket (accepted)`.
- **Engine case:** Options' panel rises to row 0 to hold this game's rows,
  its title's plate cut by the screen. Engine ticket 3813
  (ibasho-corp/shuyi-engine#818, ticket only, Nick's OK 2026-12-03);
  game 1463 runs the guard on Options once the pin passes it. Until then
  `the_engines_screens_wear_their_frames` accepts that plate and nothing
  else.
- 1431 got a dated line: Guides' plate was cut at its top left at every
  size; this may have been what Nick saw on the Deck.
- The rule is in `docs/design/look-and-feel.md`, *Windows (the picture
  look)* §9. Pictures: `docs/screenshots/1460-*-before-after.png` (the
  Quick Battle, the test scene, Preparations, the log).
- Friction: estimate 300 production lines (the ticket's, against 1380's
  per-window changes); `code-lines` counts 595 added, 519 of the PR's
  lines being `frames/guard_tests.rs`, a test module it counts as production;
  the skins' own change is about 270 (under 2×). PR size: about 2,150 changed
  lines against about 600 planned (the guard's own tests, the staged
  screens' list, the design rule and the follow-up ticket ran larger).

### For the Act 1 playtest (1064)

*The agent's starting rules* (the rule in `look-and-feel.md` §9):
- In the picture look a window with a title keeps off the top row, and
  the battle's side panel and boxes end a row above the key help.
- Windows side by side stand two columns apart (Preparations' lists,
  class change's columns, boxes against the side panel).
- Camp's list has no frame of its own inside its panel.
- The dialogue portraits sit 4 pixels higher than a whole row.

Left to judge by playing: the space the side panel and the boxes gave up
(a row each), the narrower Preparations lists, and whether the lifted
portraits look placed or drifting.
