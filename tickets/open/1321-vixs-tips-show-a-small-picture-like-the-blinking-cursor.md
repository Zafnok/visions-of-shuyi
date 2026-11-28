---
id: "1321"
title: "Vix's tips show a small moving picture of what they name"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: blocked
blocked_by: ["0469"]
blocks: ["1064"]
nick_input: answer-first
completed:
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

- [ ] A view test: the cursor lesson's view has its picture, and it
      plays (its staged cursor moves).
- [ ] A look test: the box draws the picture beside the text.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- View and look tests for the tip box (the loader's are 0469's).

## Lesser targets

Playdate: none (0469). GBA: no target.

## Completion notes

