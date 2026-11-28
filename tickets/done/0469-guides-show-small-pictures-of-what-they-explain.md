---
id: "0469"
title: "Guides show a small picture of what each topic explains"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed: 2026-11-28
---

# 0469 — Guides show a small picture of each topic

## Context

Guides (map menu → Guides, 0458) lists every lesson and tip as text.
Chapter 1 playtest round 3 (0804, 2026-10-16):

> "Also it would be good if the guide had rendered mini screens showing
> what does what. This might not be possible for small screen devices like
> playdate"

Fire Emblem Engage's and Three Houses' tutorial lists show a still image
per topic (check before citing). Nick didn't ask for this before the next
playtest, so it's not in the Act 1 playtest's `blocked_by` (1064).

Pictures must follow ADR-0038: a picture is a rendered frame of the real
game's screen (made from a scene by the skins), not hand-drawn cells; and
bought art shows only in builds that have it (ADR-0040).

**Waits for the engine carve and the Playdate port** (Nick, 2026-10-16),
so `blocked_by` has 1118 and 1050.

**Re-gated 2026-10-21 (0129):** the carve is done and 1050 was folded
into the Act 1 playtest (1064), so neither 1118 nor 1050 is in
`blocked_by` any more.

## Nick input

**Decision** (`ask-nick`) with mockups: still pictures vs short loops;
where in the Guides layout; on the Playdate, none or a smaller one-bit
picture.

**Widened 2026-11-22** (Nick, after watching a new player play Chapter 1:
"We should embed images or sprites into the guides (options menu) and
vix tips where appropriate like for example she said "this is your
cursor" why don't we show the blinking cursor (animated) in the tip bar
itself"): ask also which of Vix's tips and lessons show a picture in the
tip box, where in the box, and which pictures move (the cursor's blink
at least). Since then on the Act 1 critical path (in 1064's
`blocked_by`, Nick's pick, 2026-11-22). 1321 builds the tip box's side and waits for this answer;
the Playdate's version follows 1314's graphics tiers if it is done
(either order: if not, record the Playdate answer and 1321 leaves a
`TODO(1314)`).

## Scope

**In:** the question; a way to render a topic's picture from a small
staged battle scene (a unit, an enemy, the cursor) at build time or run
time; pictures for every lesson and tip; Guides showing them.

**Out (do not do):** new topics.

## Implementation steps

1. Mockups; ask Nick.
2. Stage scenes per topic (data, reusing the battle map scene).
3. Render and show them in Guides' view and skin.

## Acceptance criteria

- [x] Nick picked; recorded in `tutorial.md`.
- [ ] Every topic has its picture; Guides shows it. (15 of 24: the other 9 need a staged battle, ticket 1427; Guides shows each one that has.)
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: each topic's staged scene builds (read from the scene).
- Snapshot: Guides with a picture.

## Completion notes

**Nick's answer** (2026-11-28, mockups of Guides with the picture under
or above the text, live / acted / still, Vix's box with the picture
beside the checklist or an arrow to the real cursor, the Playdate with
none or a one-bit page): **under the text; acted loops for every topic;
every lesson and tip in Vix's box, beside the text; no pictures on the
Playdate.** Recorded in `docs/design/tutorial.md`, *A picture of each
topic*, with each topic's loop as *Claude's starting rules*.

**Built:**

- `data/guide_pictures.ron` (`trpg_content::guide_picture`): per topic,
  the battle it's staged in, the cell its crop is centred on, and steps
  (`Wait`, `Act` an action, `Show` a cell). Checked against the lessons,
  tips, battles and actions; one picture a topic; a loop of more than 0
  and at most 8 seconds. The public file is an empty stand-in; the game's
  own (private `content/`) stages 15 topics in Chapter 1's opening.
- `screens::battle::guides::picture::Picture`: plays one in a `Game` of
  its own over a copied, silent `Ctx` (no tips, lessons, storage or
  sound; the player's settings, look, theme, layout), restarting the
  battle each loop, and crops its frame (ADR-0136, new).
- Guides plays the highlighted topic's picture under its text, 32 × 12
  cells in a thin frame. None below the `Full` graphics tier (the
  Playdate).
- 1321 (Vix's box) is rescoped onto this player; 0469's question was
  widened for it before asking, as 1321 asked.

**Deviations:**

- Every topic has a picture **except** 9 that Chapter 1's turn 1 can't
  show: Rewind, Swapping weapons, Spells that change tiles, Magic, Low
  HP, Level up!, Weapon kinds, and the two export tips (not in a battle). They
  need a staged battle: **follow-up 1427**. The acceptance box "every
  topic has its picture" is not met for those 9.
- The `Show` step wasn't planned: an attack's forecast is in the side
  panel and its fight full-screen, so a fixed crop couldn't follow it.

**Follow-up tickets:** 1427 (the 9 topics).

### For the Act 1 playtest (1064)

*Claude's starting rules* (Nick may veto):

- What each topic's loop acts out (the table in `tutorial.md`). Finding
  your units only cycles the units (a unit's details are full-screen and
  don't fit the crop).
- A loop lasts at most 8 seconds, then starts over; pictures are silent.
- The picture is 8 × 6 map tiles (32 × 12 cells), in a thin frame under
  the text.
- In the glyph look the map doesn't zoom, so *Zooming the map*'s picture
  shows nothing changing there.
- Each picture plays the player's own look and theme. With combat
  animations on, the attacking loops show the fight's stage; off, the
  map's quick fight.
