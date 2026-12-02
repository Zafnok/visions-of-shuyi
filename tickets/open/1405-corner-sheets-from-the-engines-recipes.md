---
id: "1405"
title: "The tileset importer's corner sheets from the engine's Tiled, patch and quarter recipes"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `grep -n "engine#2286" crates/` finds nothing.
- [ ] The importer's check reports the committed tileset files
      unchanged (or the completion notes explain a byte difference that
      paints the same).
- [ ] `tileset_import`'s tests pass (their expected sheets unchanged).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing importer tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
