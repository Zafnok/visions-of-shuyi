---
id: "1382"
title: "The UI kit's menu cursor, gauges and icons in the picture look"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["1380"]
nick_input: none
completed: 2026-12-03
---

# 1382 — The UI kit's menu cursor, gauges and icons in the picture look

## Context

1379 decides, for the picture look, the menu cursor and focused row
(question 3), the gauges (question 4: HP on the side panel, forecast and
fight, EXP) and whether lists show icons (question 5).
`docs/design/look-and-feel.md`, *Windows (the picture look)*, holds
the answers. 1380 builds the importer (`cargo xtask ui-import`,
`assets-src/ui/`) and the data file (`assets/ui/frames.ron`) this
ticket adds to.

**What 1379 picked** (*Windows (the picture look)*, questions 3 to 5):

- **Cursor** (Nick: *"yes hand + highlighted row"*): the focused row on
  Pixel Quest's `Panels/Titles/F-UI_Title C.png` (dark red; slices 6, 4,
  6, 4), its text white; and a white glove pointing right at it,
  andreyin's CC0 *Hand cursor*
  (`library/opengameart/cursors/andreyin_hand_cursor0000.png`, 27x20
  drawn pixels), at **half the font's pixel** at window scale 2 (the
  font's pixel at scale 1), hanging over the window's left edge, and
  **nudging** toward the row and back (*"the nudge is good"*; starting
  rule: 0, 1, 2, 3, 2, 1 screen pixels, about 0.6 s a cycle, still while
  a key is held to scroll). Nick may swap the picture later for a more
  "professional" hand: keep it one file.
- **HP gauges** everywhere (side panel, forecast, fight box): Pixel
  Quest's `Dynamic Bars/F-UI_DynamicBar_A1.png` made symmetric (its right
  half, from column 70, mirrored to the left), cut at its plain middle so
  the caps show once; the slot (rows 11 to 15) filled by the HP left,
  **green above half, yellow down to a quarter, red at a quarter or
  less** (Nick: *"HP green for high hp, yellow mid hp, red low hp"*; the
  thresholds are a starting rule), fill strips `Dynamic Bars/F-UI_GreenBar.png`,
  `F-UI_GoldBar.png` (or a yellow recolour) and `F-UI_RedBar.png`.
- **Icons** (*"yes, weapons and items"*): ELV Games' Rogue Adventure item
  icons (`library/elv-games/icons/rogue-adventure-items/`), 16x16 at the
  font's pixel, before each weapon or item name.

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

Today the focused row is a gold bar behind the text (`Wait` in the unit
menu). HP is a flat green bar on the side panel (the map's unit bars
have their own rules, look-and-feel *Units on the map*). There are no
icons in lists.

## Nick input

None (1379 decided). If 1379 answered "no" to a part (for example no
icons), that part is dropped here and the completion notes say so.

## Scope

**In:**
- **Cursor:** the pack's pointer and/or row highlight as sprite items
  on every list and menu that draws a focused row (the engine's list
  widget if it draws it: then the engine change goes through
  `engine-change`), animated only if the pack's cursor is (its frames,
  drawn from the time alone, `shuyi-animate`).
- **Gauges:** the HP bars of the side panel, the forecast and the fight
  box, from the bar picked above (frame + fill cut to the value, its
  colour by the HP left).
- **Icons:** a weapon's or item's icon before its name in the side
  panel and the item, equip and shop lists (spells and arts only if their
  item has one). Each icon named in a data file
  (`assets/ui/icons.ron`: weapon type or item kind → picture), a
  missing one means no icon.
- Their importer entries in `assets-src/ui/`, re-run, pin moved.

**Out (do not do):**
- The map's cursor and range tiles (look-and-feel *Cursor*; MattWalkden's
  pieces are not this ticket).
- The map's unit HP bars (0441's rules stay).
- Frames (1380, 1381); the font (1386); the world map's icons (1082);
  class icons (1006); button pictures in hints (0255).
- The **EXP bar and the volume sliders** (1388 decides them; it adds them
  here if this ticket is still open) and the **stat icons** (1387, the
  same way). Without them, the EXP bar and the sliders keep today's look.

## Implementation steps

1. Estimate the lines (ADR-0092): about 700 (cursor 150, gauges 250,
   icons and their data 300), measured with `cargo xtask code-lines`.
2. Add the pieces to `assets-src/ui/` and `frames.ron` (or `icons.ron`),
   run `ui-import`, push and pin.
3. Cursor, then gauges, then icons, each falling back to today's look
   in the glyph look or without the art.
4. `frame-png` the unit menu, the forecast, the fight, the shop and
   results in both looks; check the bars at 0, 1, half and full HP.

## Lesser targets

Playdate: unchanged. `reduced`/`minimal`: a still cursor (its first
frame) in `reduced`; glyph cursor and bars in `minimal` (ADR-0131).

## Acceptance criteria

- [x] The focused row of every menu shows the chosen cursor in the
      picture look (a Harness test reads its sprite item). Every menu and
      list the game paints; the engine's own screens are 1453 (below).
- [x] HP bars are drawn from the pack, filled to the value in the
      colour of its band (unit tests of the fill width and colour at 0,
      1, a quarter, half and full).
- [x] Icons show before each listed weapon and item; a content test
      fails on a weapon or item kind without one.
- [x] Glyph-look and no-art snapshots unchanged.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: gauge fill widths; icon lookup.
- Snapshot / integration: Harness tests for the cursor and bars'
  sprite items; content test for `icons.ron`.

## Completion notes

- **Estimate** (ADR-0092): about 700 production lines (cursor 150,
  gauges 250, icons and their data 300), judged by 1380's frames (880
  lines for the importer, the data and nine windows). Measured: 661 added
  (`cargo xtask code-lines`), under 2×. PR size about 2,000.
- **Pin:** `assets-private.rev` was already past `b68863cc`; the new
  pictures are the private repository's branch
  `t1382-ui-kit-cursor-gauges-icons` and its pin file.
- **Importer** (`cargo xtask ui-import`): three new steps, `clear` (a
  colour made clear: the hand's grey ground), `symmetric` (the columns
  from one rightwards, mirrored to their left: the gauge) and `cut` (a
  rectangle: the hand, a fill's one column, an icon of its sheet).
  New pictures: `focus.png`, `gauge.png`, `gauge_green.png`,
  `gauge_gold.png`, `gauge_red.png` and nine `icons/*.png` (private), and
  `assets/ui/hand.png` (public: CC0).
- **Data:** `assets/ui/frames.ron` gains `cursor` and `gauge`, and the new
  `assets/ui/icons.ron` names an icon per weapon kind and kind of item
  (format in `assets/ui/README.md`), read by `trpg_content::frames` and
  `frames::icons` (a missing weapon kind or item kind fails its check; a
  missing picture means no icon, no cursor or no gauge).
- **Cursor** (`crates/ui/src/frames/cursor.rs`): `focus_row` puts the bar
  under the focused row, its text white, and the hand over the window's
  left edge. On every menu the game paints (`frames::paint_menu_in`: the
  unit menu and its lists, the map menu, the unit list, the camp, Game
  Over, the mode select, the save menu, the title, the world map's list)
  and the lists it paints by hand: the shop, the guides, the rewind
  list, Preparations' lists, the save slots. Not on the engine's own
  screens (Options, key bindings, the layout picker, profiles, the
  questions' answers, name boxes): they need an engine hook, **1453**.
- **Gauges** (`crates/ui/src/frames/gauge.rs`): the side panel, unit
  info, the forecast (its lost HP see-through red while it blinks
  shaded), the fight box and the fight's stage. The map's unit bars keep
  0441's rules.
- **Icons** (`crates/ui/src/frames/icons.rs`): the side panel's weapon
  line, the Item and Equip lists (`BattleMenuView::icons`), the shop
  (`ShopLineView::icon`); arts, spells and skills have none.
- **Deviation, the hand's size and nudge:** a sprite stands on console
  pixels (two screen pixels at scale 2), so the hand is its 28 × 20
  picture at 14 × 10 console pixels, exact at scale 2 but half the
  font's pixel at scale 1 too (1379's rule: the font's pixel), and its
  nudge is 0, 1, 1, 2, 1, 1 console pixels (0 to 4 screen pixels; 1379's
  rule: 0 to 3). Both wait for an engine way to place a sprite in screen
  pixels: **1454**. The hand stands still on the `reduced` tier, while
  idle motion is off, and from rest each time the focus moves (so a held
  key keeps it still); on `minimal` the glyph cursor and bars stay.
- **Credits:** Pixel Quest's row and entry gain the bar and the gauge
  ("a bar made symmetric"); new rows and entries for andreyin's *Hand
  cursor* (CC0, credited anyway) and ELV Games' *Item Icons 16x16
  Pixelart [Rogue Adventure]*. The private-assets test's list of art
  titles was behind (1381's Dragon Regalia, Pixel Quest's "two panels"):
  brought up to date with this ticket's.
- **Pictures checked by eye** with `frame-png --features private-assets`
  (the unit menu, the Equip list, the forecast in both halves of its
  blink), kept local.
- Tickets filed: **1453** (the cursor on the engine's own screens),
  **1454** (the hand at half the font's pixel at every scale).

### For the Act 1 playtest (1064)

*The agent's starting rules:*

- **Icons by kind:** a sword, a spear, an axe and a bow for those
  weapons, a leather glove for gauntlets, a breastplate for armor, a
  ring for accessories, a red potion for consumables (vulneraries and
  elixirs alike), a blue gem for seals (ELV's sheet, picked by the agent).
- **The HP gauge's fill** in the forecast: the HP after the fight in its
  band, the HP the fight takes see-through red while the blink is shaded,
  else in the band of the HP now (as the glyph bar does).
- **A gauge with HP left keeps at least one pixel lit**, everywhere.
- **The hand** stands a console pixel short of the bar at rest and
  nudges up to two console pixels toward it (see the deviation above).
- **A focused disabled row** keeps its dim text on the bar.

What to judge by playing: the hand's size and nudge, the gauge on the
side panel's row (its caps reach a few pixels into the rows above and
below), and whether the icons read at 16 pixels.
