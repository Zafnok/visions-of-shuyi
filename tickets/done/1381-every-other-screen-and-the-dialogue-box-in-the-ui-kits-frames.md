---
id: "1381"
title: "Every screen the game paints itself in the UI kit's frames"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["1380"]
nick_input: none
completed: 2026-11-29
---

# 1381 — Every screen the game paints itself in the UI kit's frames

## Context

1380 builds the picture frames (engine nine-slice frame, `cargo xtask
ui-import`, `assets/ui/frames.ron`, the frame name → `PanelLook`
helper) and puts the battle's windows on them. The look is in
`docs/design/look-and-feel.md`, *Windows (the picture look)*, decided
by 1379. This ticket puts every other window of the PC game on the same
frames. The game will then have one look outside the map.

**Split on 2026-11-29** (with Nick's OK): the engine paints the boxes of
Options, key bindings, the profile screen, the dialogue text box (and its
speaker's plate) and the question box itself, and none of its skins takes
a frame (engine pin `4a7b556`); the portrait frames need a 1.5x zoom the
engine's whole-number `NineSlice::zoom` doesn't have. engine#3280 adds
both; 1433 frames those windows and the portraits after it. This ticket
frames every window the game paints itself, all on 1380's `panel` frame,
so it needs no new picture and no pin move.

**What 1379 picked for these screens** (the table and Nick's words in
*Windows (the picture look)*; pictures in the private repository's
`library/`):

| Window | Picture | Slices (l, t, r, b) | Fill |
| ------ | ------- | ------------------- | ---- |
| Menus and other screens' boxes | Pixel Quest `F-UI_Panel_H.png` (as the side panel) | 22, 33, 22, 32 | its plum |
| Full-screen Options | Pixel Quest `F-UI_Panel_H.png` | 22, 33, 22, 32 | **slate grey-blue**: the panel's cool pixels recoloured, the gold kept (1379's mock: hue 215 degrees, saturation x0.45) |
| Dialogue box | Pixel Quest `F-UI_Panel_G.png` | 22, 29, 22, 27 | its plum |
| Dialogue portraits | tiopalada's *Dragon Regalia* `library/tiopalada/ui/dragon-regalia/20240707dragon9SlicesA.png` (CC0): its blue fill made the windows' plum, its top-right 72x72 corner mirrored to the other three | 34, 38, 34, 38 | plum |
| Speaker, portrait and title name plates | Post-Baroque `UI_TitleB1.png`: 16-pixel end caps, a plain body (column 60, rows 8 to 24) as wide as the name | | its dark |

Nick on the portraits: *"dragon regalia 1.5x mirrored as shown but with
the portraits pushed up a bit so they dont overlap the dialogue box. also
ensure the names fit inside the nameplates"*. So: the portrait frames are
drawn at **1.5x the font's pixel** (at window scale 2; the nearest whole
screen pixel at other scales, the font's pixel at scale 1); the portrait
windows move up (1379's mock: 40 screen pixels at scale 2) so their
frames clear the dialogue box; each name and its plate sit inside the
portrait's frame, the name between the plate's caps. Fills are solid.

**The kits are in the private repository from commit `b68863cc` on**
(its PR #42, `library/barely-games/`, `library/tiopalada/`,
`library/opengameart/`, `library/untied/`, `library/hypnobius/`). When
1379 merged, `assets-private.rev` was older (moving it then would have
carried other tickets' unmerged content), and `cargo shuyi private-assets
--library` checks out the pinned commit. So first check that the pin is at
or past `b68863cc`; if not, check out the private repository's `main` in
`assets-private/` and move the pin (`cargo shuyi private-assets --pin`) in
this ticket's PR, once no open public PR still needs an older pin for its
private content.

## Nick input

None (1379 decided the look). Pictures in the PR from `frame-png` with
`private-assets`, kept local; anything left to judge by playing goes on
the Act 1 playtest's checklist (1064).

## Scope

**In:** each box the game paints, on 1380's helper and its `panel`
frame (Pixel Quest `F-UI_Panel_H`, as the side panel, as 1379 names for
menus and other screens' boxes):
- **Dialogue:** the log (`dialogue/log/glyph.rs`), the guide's tip and
  lesson box (`tips/glyph.rs`, also the title's note).
- **Menus:** title menu, mode select (and the familiarity question, which
  shares its skin), the save prompt (with the language list and the
  voices question, which share it), the save slots, save import, credits.
- **Between battles:** preparations' lists (its shop is 1380's), camp,
  town (1380's shop: a test only), results, class change, lead select,
  game over's menu, the world map's panel and lists.
- Screens without a box keep none: the chapter card, the files' place
  line.

**Out (do not do):**
- Battle windows (1380); the cursor, gauges, icons (1382); the font.
- Options, key bindings, the layout picker, the profile screen, the
  dialogue text box and its speaker's plate, the question box, the
  portrait frames and their plates, and the new frames they need
  (`options`, `dialogue`, `portrait`): 1433, after engine#3280.
- The Playdate's skins; the title's logo and backdrop (ADR-0059);
  the world map's place icons (1082).
- Any change to a window's contents, size or place.

## Implementation steps

1. Estimate the lines (ADR-0092): about 600 (each screen's look moved
   onto the helper: a few lines per box, about 30 boxes, plus tests;
   after the split about 20 boxes).
   Measure with `cargo xtask code-lines`. If past about 2,000 changed
   lines, split by the groups above (`write-ticket`) before coding.
2. Screen by screen, the `glyph.rs` skin's `panel` calls take the
   helper's `PanelLook`. Screens without a box keep none.
3. `frame-png` each screen in both looks and check by eye: text inside
   frames on its cells, nothing cut off, in each language pack
   (`test` pack included).

## Lesser targets

Playdate: unchanged. `reduced`/`minimal` tiers: as 1380 decided.

## Acceptance criteria

- [x] Every screen in *In* draws the picture frame in the picture look
      (a Harness test per screen reads its sprite items).
- [x] Glyph-look and no-art snapshots unchanged.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: one Harness test per screen for the frame's
  sprite items; existing snapshots unchanged in the glyph look.

## Completion notes

- **Split** (Nick's OK, 2026-11-29): the engine paints Options, key
  bindings, the profile screen, the layout picker, the dialogue text box
  and the question box itself and takes no frame, and the portraits need a
  1.5x frame the engine can't draw. Engine ticket 3280 (shuyi-engine PR
  #721, ticket only) adds both; game ticket 1433 frames those windows and
  the portraits after it. engine 2338 got the matching "either order"
  line.
- **Framed** on 1380's `panel` frame (Pixel Quest `F-UI_Panel_H`, its
  plum): the dialogue log (title on the plate), the guide's tip and lesson
  boxes and the title's note, the title menu, mode select (and the
  familiarity question), the save prompt's menu (and the language list
  and voices question), the save slots, save import, credits,
  Preparations' lists, camp (sections, the list's panel and the list in
  it), results, class change (the columns and the question), lead
  select's two portrait boxes, game over's menu, and the world map's
  panel and list (both of its looks, the list's tab title on a plate).
  The town's shop was already 1380's. The chapter card and the files'
  place line have no box.
- **New helpers** in `crates/ui/src/frames.rs`: `paint_menu` (a menu
  widget in a named frame) and, for the title's fade-in, `paint_menu_fading`
  and `paint_fading`: `GlyphBuffer::dim` dims cells only, so a window that
  fades in is painted into a buffer of its own and comes over with its
  cells, its pointer areas and its pictures faded to the same brightness
  (marked `engine-friction: no engine ticket (accepted)`). The first
  version copied only the border cells from a plain panel, which would
  have erased a scrolled menu's marks; CI's mutation tests found its
  untested lines.
- **Tests:** a picture-look test per screen (sprite items by picture and
  rect, `assert_framed`; the menus by the hit area each records,
  `assert_menus_framed`), the fading menu, and the town's shop.
  `assert_framed` now counts only the sprites within the window's frame,
  and `assert_plated` the plate nearest the text, so screens with several
  framed windows test each. All 2,659 existing ui tests (snapshots
  included) pass unchanged.
- 1418's Context got a dated line: the save prompt's menu it moves to the
  engine now wears the frame.
- Friction: about 120 production lines estimated after the split, 153
  added (1.3×, under 2×). PR size 1,025 changed lines, about 450 of them
  the tickets (this one moved, 1433 new).
- 1211's Context got the same line for the credits' panel.
- Pictures checked by eye with `frame-png --features private-assets`
  (title, its note, mode select, lead select), kept local.

- **1433's part in the same PR** (2026-12-02): once the engine pin passed
  engine#3280 (2026-12-01), Nick asked for the engine's screens, the
  dialogue box and the portraits here too; 1433's completion notes say
  what was done, and it moves to `done/` with this ticket.

### For the Act 1 playtest (1064)

*The agent's starting rules*:
- A window's focus no longer shows in its border in the picture look
  (the picture has no focus colour): class change's chosen column keeps
  its lit name, lead select's chosen lead its lit label and undimmed
  portrait, Preparations' focused list its bar. 1382's cursor may help.
- Camp's list keeps its own framed box inside the framed panel, as the
  glyph look nests them.
- Lead select's portrait boxes take the screens' panel frame, not the
  dialogue portraits' Dragon Regalia (that table row names dialogue).
- The title menu's and note's frames fade in with them.

Left to judge by playing: whether the nested camp box reads well, and
the frames on small menus (mode select's two rows cut the corners).
