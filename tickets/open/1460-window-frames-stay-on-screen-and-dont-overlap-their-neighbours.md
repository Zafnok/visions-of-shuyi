---
id: "1460"
title: "Window frames stay on screen and don't overlap their neighbours"
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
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

- [ ] The guard test passes over every listed screen; it failed before
      the fixes.
- [ ] No frame or title plate cut by the screen's top (or any) edge at
      800 × 512 and 1280 × 800.
- [ ] Every glyph-look snapshot unchanged.
- [ ] Every case found is fixed here or named with its engine ticket.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the guard test (frames inside the screen, no overlap but
  the listed ones) over the staged screens.
- Look tests: the moved windows' frames at their new places.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
