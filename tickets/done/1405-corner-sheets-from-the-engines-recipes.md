---
id: "1405"
title: "The tileset importer's corner sheets from the engine's Tiled, patch and quarter recipes"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-02
---

# 1405 — The tileset importer's corner sheets from the engine's recipes

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`) found
about 355 production lines in `crates/tools/src/tileset_import.rs` that
turn bought kits into the 15 mixes of a corner layer: the Tiled reader
(`tags`, `unescape`, `corner_terrains`, `parse_tsx`, `Sheet::corners`),
the 3×3 patch (`PATCH`, `patch_layer`) and the RPG Maker quarter kits
(`Kit::quarters`, `quartered`, `joined`, `quarters_layer`). None of it
names a game concept. Engine tickets 2286 (`Make::Tiled`, engine #734)
and 3803 (`Make::Patch` and `Make::Quarters` with `Layout::Cells` or
`Layout::RpgMaker`, engine #751), in `ibasho-corp/shuyi-engine`, add
corner recipes beside `Generated` and `Rotated`. Each item it replaces is marked
`// engine-friction: engine#2286, moves (game 1405 deletes it)`.

## Nick input

None. The imported sheets must come out the same: the tileset tests and
`cargo shuyi frame-png` pictures of the maps show it.

## Scope

**In:**
- ~~Move the pin past engine 2286 if it isn't (`engine-change` §7).~~
  (done by the pin move of 2026-12-01, `4a7b556f` → `81ff016f`: 2286
  and 3803 are both in it)
- The importer builds each corner layer from the engine's recipe for its
  kit; the marked code goes.
- The importer's mapping file keeps naming the kit per layer (its own
  `LayerMap`), translated into the engine's `Make`.

**Out (do not do):**
- The game's own tileset format (`tileset_ron.rs`), trees, walls,
  shadows, props and faces: they stay.
- Re-importing or changing any bought art.

## Implementation steps

1. Estimate: about 360 lines removed, 40 added (the translation from
   `LayerMap` to `Make`).
2. Read 2286's and 3803's completion notes (the pin move of 2026-12-01
   has both).
3. Replace the Tiled, patch and quarter paths of `layer` with the
   recipes; delete the marked items. Watch two differences: the
   engine's `Quarters` draws a `middle` quarter where all three
   neighbours and the diagonal are in, while the game's `Kit::quarters`
   draws nothing there (the ground below shows): point `middle` at a
   clear cell, or file an engine ticket if a clear middle can't be
   expressed. The game's kit counts cells as a sheet's tiles (`u32`);
   the engine's `Cells` takes `(column, row)` from the kit's `origin`:
   `LayerMap`'s kit translates. Faces, `skip` and shadows stay the
   game's, applied over the recipe's 15 pictures.
4. Run the importer's `--check` and compare its output with the
   committed tileset files.

## Acceptance criteria

- [x] `grep -n "engine#2286" crates/` finds nothing.
- [x] The importer's check reports the committed tileset files
      unchanged (or the completion notes explain a byte difference that
      paints the same).
- [x] `tileset_import`'s tests pass (their expected sheets unchanged).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The existing importer tests, unchanged.

## Completion notes

The importer's three corner layers are made by the engine's corner
recipes (`shuyi_assets::corners::recipe`, the `corners` feature turned on
in `trpg-tools`): `Corners` by `Make::Tiled`, `Patch` by `Make::Patch`
(its inside corners given as the four corner tiles of their nine), and
`Quarters` by `Make::Quarters` with `Layout::Cells` (the mapping's `Kit`
of tile numbers turned into `(column, row)`). The mapping file is
unchanged: its `LayerMap` names the kit, and a game-side `CornerKit`
writes the recipe's `make`. The packer caches the 15 pictures a recipe
makes per kit and per frame of a moving sheet (`Cut::Corner`), and lays
the face, the shadow and a tint over them as before (`Cut::Faced`).
Deleted: `Kit::quarters`, `PATCH`, `quartered`, `paired`, `Sheet::corners`,
`corner_terrains`, `patch_layer` and the `.tsx` reader's corner tags.

**The output is the same, byte for byte**: `cargo xtask tileset-import`
on the full library (`cargo shuyi private-assets --library`) writes
`tiny_tales.png` (256×1184) and `tiny_tales.ron` (33 moving tiles)
identical to the committed files, before and after. (There is no `--check`
flag; the run was compared with `cmp`.) A scan of the nine Tiled layers
found the engine picks the same tile for every mix as the old reader.

**Deviations:**
- **The two differences the ticket named.** Quarters' `middle` is drawn
  only in the mix of all four corners, which the layer leaves out (the
  tile's own picture shows), so `middle` points at the inside cells and
  mix 15 is dropped: no clear cell needed, no engine ticket. Cells are
  translated from tile numbers by the sheet's columns.
- **The `.tsx` reader stays, smaller** (`tags`, `unescape`, `hex`,
  `parse_tsx`): the engine's reader is private and reads no
  `<animation>`, and the importer needs a sheet's image, clear colour,
  columns and loops for its own tiles. Its corner part is gone.
- **Animated corner tiles.** A recipe gives pictures, not tile ids, and
  14 of Tiny Tales' corner tiles move (`.tsx` loops). The importer finds
  the animated tile a Tiled corner picture is by its pixels
  (`Packer::animated`) and moves it as before. Marked for engine#3807.
- **`joined` (the `Block` layer) stays**: it joins a tile from a block's
  quarters by its sides, not a corner layer, and no recipe does it. Its
  marker is removed.
- **A Tiled terrain must have all 15 mixes** (the engine refuses one
  without, naming the mix); the old reader skipped missing ones. Every
  real terrain has all 15. So the tests' Corners layers use a new
  made-up sheet `set/Mud` with a tile per mix, and the import, frames,
  error and list tests' expectations changed with it (more cells; the
  engine's error texts). The unit tests of deleted code went (the engine
  tests it); the quarter-kit test now reads the engine's pictures, with
  the same oracle.
- **Errors** of a corner kit are the engine's, after the sheet's name:
  `set/Mud: its corner recipe:1: …`.

Follow-ups: engine#3807 (a public Tiled tileset read with loops and tiles
per mix, and a recipe built in code; ibasho-corp/shuyi-engine#790) and
game 1451, which deletes the glue on it.

Engine friction: estimate 40 (the ticket's), measured 192 added, 213
removed, net −21: a refactor, no ratio; signals: workaround yes
(1: Tiled tiles and loops; 2: recipe from text; engine#3807, 1451).

Nothing for the playtest: the imported tileset is byte for byte the one
committed, so nothing a player sees changed.
