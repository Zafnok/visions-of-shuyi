---
id: "0488"
title: "The seize point stays visible when a unit stands on it"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
blocks: ["1064"]
nick_input: none
completed: 2026-11-28
---

# 0488 — The seize point stays visible when a unit stands on it

## Context

Nick's playtest of the Act 1 build (2026-11-08):

> "ch3's throne is extremely hard to see and requires using cursor over
> the tile to identify while it's occupied by the boss"

Chapter 3's objective is `Seize(pos: (16, 3), by_lord: true)`
(`assets/battles/ch03.ron` ~:60). The tile is the `throne` (`'K'` in
`assets/maps/ch03.map`, legend ~:24), the prior's seat: the boss
(`greywater_prior`, Stationary, `ch03.ron` ~:44) sits on it from turn 1,
with a Hound swordsman at (17, 3) and a warden guard at (18, 4) beside him.

How the tile looks:

- **Glyph look:** the throne is `♔♕` (`assets/data/terrain.ron` ~:88, fg
  `fort`, bg `floor_bg`). A unit's two letters replace a tile's glyphs
  (`crates/ui/src/map_view/glyph/units.rs`, `draw_unit`, which keeps the
  cell's background), so with the boss on it the tile is a unit on a floor
  background like any other.
- **Picture look:** Tiny Tales has no throne; the stand-in is a chair
  (`assets-src/tilesets/tiny_tales.ron` ~:35); the boss's sprite covers it.
- Nothing in the map scene says which tile is the objective. The only
  place that names it is the map menu's Objective line, "Seize the
  {place}" (`crates/ui/src/screens/battle/map_menu.rs` ~:237–248,
  `ui.ron` ~:574), and the terrain panel when the cursor rests there.

There is a pattern for this: an escape map's exit area is always tinted in
the map scene (`BattleScreen::add_ranges`,
`crates/ui/src/screens/battle/mod.rs` ~:2303–2309, range `range::EXIT`,
colour `exit_area`, `crates/ui/src/map_view/scene.rs` ~:41), under every
other range, and each map skin paints it: the glyph skin tints the tile's
background (which a unit's letters keep), the picture skin lays its
overlay, and the Playdate's one-bit skin fills it with its marked glyph
(`map_view/playdate.rs`, `ONE_BIT`, `RangeLook::Fill`).

## Nick input

None. Verified by the scene tests below and `cargo shuyi frame-png`
pictures of Chapter 3's turn 1 in the glyph look, the picture look and
the Playdate's in the PR. The mark's colour is *the agent's starting
rule* (ADR-0038: a skin's look, from the palette), and goes on the Act 1
playtest's checklist (1064).

## Scope

**In:**
- A new scene range `range::SEIZE` (colour name e.g. `seize_point`,
  `UiColor::SeizePoint`, `crates/ui/src/color.rs`), added to
  `range::ALL`. Its letter in the scene's text must not clash with
  `d m a h e`.
- `add_ranges` tints a `Seize` objective's tile with it, always, under
  every other range (as the exit area), whoever stands on it.
- Its colour in every palette: `assets/data/palette.ron` and
  `assets/data/palettes/{moonlit,painterly,parchment,playdate}.ron`. Pick
  a colour that stands apart from the move, attack, heal, danger and
  exit colours and from the throne's and gate's backgrounds (look at
  the frame-png pictures; `ascii-art` skill for the glyph look).
- Every map skin paints it through the range it already paints (glyph,
  picture, one-bit). If one of them skips ranges under a unit, fix that
  skin for this range.
- One sentence for the seize point's mark beside the exit area's
  (`docs/design/turn-structure.md` ~:397, "The map marks an exit area")
  and in `docs/design/look-and-feel.md`'s battle map section.

**Out (do not do):**
- Better throne art (picked in 0471, imported by 0460). Either order: the
  mark is independent of the tile's picture; if 0460 is done first, take
  the pictures with its throne.
  *2026-11-27 (0460 done):* the throne is now drawn two tiles tall, its
  back on the tile above the seize point and its arms a few pixels onto
  the tiles beside: check the mark against that picture.
- The objective line naming the place (0331) and the objective shown when
  a battle starts (0481). Either order; neither touches the map scene.
- Marking other objectives (a boss, a defend point).

## Implementation steps

Expected size: about 40–60 production lines (a range, a colour, one tint
in `add_ranges`, palette entries), plus tests.

1. Write the failing test first: on Chapter 3's battle, the scene's tints
   at (16, 3) contain the seize range on turn 1, with the boss on it.
2. Add the range, the colour and the tint.
3. Check each skin paints it under a unit; take the three pictures.
4. Update `scene/tests.rs` (`ranges_are_named_by_their_colours`), the
   sprite skin's per-range test (`map_view/sprite.rs` ~:937 loops over
   `range::ALL`), the palette tests and snapshots.

## Acceptance criteria

- [x] On Chapter 3's battle at turn 1, `h.tints_at((16, 3))` contains
      `range::SEIZE` while the prior stands there (Harness test, like
      `the_exit_area_is_on_the_map` in `screens/battle/act1_tests.rs`).
- [x] A battle with another objective has no seize tint (test).
- [x] With a unit selected, its move range still shows over the seize
      tint on other tiles, and the seize tile keeps its tint under the
      ranges' order (test of the scene's layer order).
- [x] Every palette has `seize_point` (the palette check passes).
- [x] `frame-png` pictures of Chapter 3 turn 1 around the throne, in the
      glyph look, the picture look (`--features private-assets`) and the
      Playdate skin, are in the PR.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the scene's ranges (`map_view/scene/tests.rs`).
- Integration: the Harness test on Chapter 3.
- Snapshot: the map snapshots that show a Seize battle, updated.

## Completion notes

- New scene range `range::SEIZE` (colour `seize_point`, `UiColor::SeizePoint`,
  letter `s` in the scene's text), in `range::ALL` and the palette's
  required colours. `BattleScreen::add_ranges` tints a `Seize` objective's
  tile with it first, beside the exit area, under every other range.
- `seize_point` in every palette: teal (`#1a8a8a` Earthy, `#187878`
  Moonlit, `#1c8e86` Painterly, `#78c8c0` Parchment); the Playdate's
  `#a0a0a0`, drawn as vertical lines (`VLines`, a pattern no other role
  uses). Purple was ruled out: it is a buffed unit's background.
- The glyph skin and the picture skin already painted the range under a
  unit (the glyph look keeps the tile's background behind a unit's
  letters; the picture look lays its overlay under the sprite). **The
  Playdate's skin did not**: a unit's tile replaces the cell's fill. Fixed
  for this range: a unit on a seize-tinted tile is drawn
  `RING_PX` (2) pixels in from each side, so a ring of the point's lines
  stays round its tile (`playdate/units.rs`, `draw_unit`'s `ring`).
- Tests: Chapter 3's throne tinted under the prior at turn 1; no seize
  tint on an escape map or the Quick Battle; on a Seize Quick Battle the
  point's tint lies under a selected unit's move range, which still shows
  elsewhere; the Playdate's ring, pixel by pixel; the range names and
  letters; the sprite skin's per-range test (now counting `range::ALL`).
  Snapshots updated: the debug sampler's palette, two flow snapshots of a
  Seize battle and the Playdate battle (the throne's tile).
- **Deviation:** the exit area's sentence ("The map marks an exit area")
  moved to the private `story/design/turn-structure.md`; the seize
  point's mark isn't story, so its sentence is in the public
  `turn-structure.md` (objective lines) and `look-and-feel.md`, *Range
  tiles*, instead.
- Pictures (Chapter 3, turn 1, around the throne):
  `docs/screenshots/0488-glyph.png`, `0488-picture.png` (with the bought
  art and 0460's two-tile throne), `0488-playdate.png`.

### For the Act 1 playtest (1064)

- *The agent's starting look:* the seize point is teal in every theme
  (vertical lines on the Playdate, with a ring of them round a unit
  standing on it). In the picture look the boss's sprite covers most of
  the tile, so only a teal edge round it shows: check it reads on
  Chapter 3's throne.
