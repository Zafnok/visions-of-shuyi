---
id: "1321"
title: "Vix's tips show a small moving picture of what they name"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["0469"]
blocks: ["1064"]
nick_input: answer-first
completed: 2026-12-02
---

# 1321 — Vix's tips show a small moving picture of what they name

## Context

Nick, after watching a new player play Chapter 1 (2026-11-22):

> "We should embed images or sprites into the guides (options menu) and
> vix tips where appropriate like for example she said "this is your
> cursor" why don't we show the blinking cursor (animated) in the tip bar
> itself"

0469 already covers pictures in Guides (map menu → Guides): a picture
per topic rendered from a small staged battle scene, with a decision on
stills vs short loops and the Playdate's version. Nick's note now says
he wants them **moving** where it helps, and **in the tip box too**.
0469's decision is widened to cover the tip box (its text updated in the
same PR as this ticket), and this ticket shows its pictures in the tip
box and the lesson box.

Today `TipView` (`crates/ui/src/tips/view.rs`) holds a title, an optional
portrait, a heading, text lines, `how` lines and the close hint: no
pictures. The tip box is painted by `tip_box::glyph::paint` and the
Playdate skin. Pictures follow ADR-0038 (sprite items or a frame of the
real scene painted by the skins, never per-pixel cells) and bought art
shows only in builds that have it (ADR-0040).

**Answered in 0469 (Nick, 2026-11-28; `docs/design/tutorial.md`, *A
picture of each topic*):** every lesson and tip shows a picture in the
box, the same acted loop as its Guides page (a few seconds of the topic
happening in a small staged battle, then again), beside the checklist or
the text, in the room the box has (mockup T1); none on the Playdate (or
any target whose graphics tier is below `Full`). The picture is 0469's
staged picture (its data and its player), at a smaller crop.

## Nick input

**Answer first:** 0469 (answered 2026-11-28, above).
Nothing to check after merge: `frame-png` strips in the PR; what's left
to judge in play goes on 1064's checklist.

## Scope

**In:**
- `TipView` gains an optional picture: the tip's or lesson's
  `guide_pictures.ron` loop, played by 0469's
  `screens::battle::guides::picture::Picture` (a battle in a game of its
  own, ADR-0136) and cropped smaller (`Picture::crop`) to fit beside the
  text; the box keeps its size. The tip box, unlike Guides, is over a
  battle that is playing: start the picture when the box opens and drop
  it when it closes.
- No new data: a tip or lesson shows its Guides picture (0469's
  `guide_pictures.ron`, by its id); the topics 1427 stages get theirs
  when it lands.
- The glyph and sprite skins of the tip box draw it; the box makes room
  for it without moving the text Nick already reviewed beyond a reflow.
- None below the `Full` graphics tier (the Playdate), as 0469 decided:
  `picture::shown` already says so.

**Out (do not do):** new tip text (dialogue writing is paused); Guides'
pictures (0469).

## Implementation steps

1. The `TipView` field, played while the box shows.
2. Skins; the tip box's layout with a picture.
3. `frame-png` strips of the cursor lesson at 0 and 500 ms.

## Acceptance criteria

- [x] A view test: the cursor lesson's view has its picture, and it
      plays (its staged cursor moves).
- [x] A look test: the box draws the picture beside the text.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- View and look tests for the tip box (the loader's are 0469's).

## Lesser targets

Playdate: none (0469). GBA: no target.

## Completion notes

**Built:**

- `TipView` and `LessonView` gain `picture`: the frame now of the tip's
  or lesson's Guides picture (0469's `guide_pictures.ron`, by its id),
  cropped to 16 × 8 cells (`tips::glyph::PICTURE_CELLS`, 4 × 4 map
  tiles, the face's size).
- `screens::battle::guide_picture::BoxPicture`, held by the battle's
  `Guide`: at each frame's end it plays the picture of the box on screen
  (0469's `Picture`), starting it as the box opens or changes and
  dropping it when the box closes or a screen goes over the battle. A
  copy of the battle starts its own afresh (a staged game can't be
  copied).
- The tip box's skin (`tips::glyph`, which both the glyph and the
  picture looks and the Playdate's battle skin use) paints it at the
  box's top right, the face left and the text between. The box widens by
  the picture's place; text that no longer fits wraps again in the room
  left (30 cells beside face and picture). No picture below the `Full`
  graphics tier (`picture::shown`).
- `docs/design/tutorial.md`'s starting rule on the box's picture says
  how it sits.

**Deviations:**

- The design doc said the picture fits "without making the box bigger".
  A box sized to short text has no room beside it, so the box widens by
  the picture's place, never past the map view; a lesson's box stays
  within half the map (tested on every tip and lesson), so it still
  clears the cursor. Recorded as a starting rule.
- The rewind screen keeps a copy of the rewind lesson's box, which
  would show a frozen frame, so it shows that box without a picture.
  (Rewind's picture is 1427's anyway.)
- The out-of-battle tip box (`TipScreen`, the export tips) shows no
  picture: those tips have none and 1427 decides whether they can.
- Two existing snapshots of a box's text (`ch01_lessons`' Combat Arts
  box, `language`'s forecast tip) now take the pictures away
  (`Harness::without_guide_pictures`): the game's own pictures are
  staged on Chapter 1, whose map may not be in a public snapshot
  (ADR-0118).
- The PR's `frame-png` strips are of the cursor lesson staged on the
  public Quick Battle (a throwaway edit of the private picture file, not
  committed): Chapter 1's map may not be in a public picture (ADR-0118).

Engine friction: estimate 120 production lines, measured 114 (0.95×),
under 2×.

### For the Act 1 playtest (1064)

*Claude's starting rules* (Nick may veto):

- In Vix's box the picture is 4 × 4 map tiles (the size of her face), at
  the box's top right, her face on the left and the text between.
- The box gets wider for it; a long line wraps to two rows beside it.
- The picture starts from its first frame each time the box opens, and
  stops when the box closes.
