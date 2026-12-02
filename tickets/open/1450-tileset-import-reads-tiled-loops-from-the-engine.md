---
id: "1450"
title: "The tileset importer reads a Tiled sheet's tiles and loops, and makes its recipes, through the engine"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: []
nick_input: none
completed:
---

# 1450 — The tileset importer reads Tiled loops and makes recipes through the engine

## Context

1405 moved the importer's corner layers (`crates/tools/src/tileset_import.rs`)
onto the engine's corner recipes (engine 2286, 3803). Its engine-friction
review (`docs/engine/friction.md`, 2026-12-02) left two pieces of glue:

1. **A recipe made from text.** `shuyi_assets::corners::recipe::Recipe` is
   `#[non_exhaustive]` with a private source, so the only way to build one
   is `recipe::parse` of RON text: the importer writes `make` as a string
   (`CornerKit::make`, about 30 lines) and parses it. An engine
   constructor (`Recipe::from_make(file, make)` or `Make::sheet_reading`)
   would let it build the `Make` itself. *Outcome 2, ergonomics.*
2. **Tiles and loops of a `.tsx`.** The engine's `.tsx` reader
   (`corners/tsx.rs`) is private and reads no `<animation>`, and a recipe
   gives pictures, not tile ids. So the importer keeps its own reader
   (`tags`, `unescape`, `hex`, `Tsx`, `parse_tsx`, about 100 lines) for a
   sheet's image, clear colour, columns and loops, and finds the tile a
   corner picture is by its pixels (`Packer::animated`) to let it move
   as the `.tsx` animates it. A public read of a Tiled tileset (its image,
   `trans`, size, columns, each tile's corners and loop), and the tile id
   of each mix of a `Tiled` recipe, would delete both. *Outcome 1, engine
   feature.* Leak test: names no game concept; any game with Tiled's
   animated water or lava tiles wants it unchanged.

Both are marked `// engine-friction: 1450` in the importer.

**Blocked:** the engine ticket for these is filed only with Nick's OK
(engine steps need it). When it exists, its id goes in `blocked_by` and
this ticket's status goes back to `todo`.

## Nick input

None (the engine ticket needs his OK first; the work itself has no design
question).

## Scope

**In:**
- Build the corner recipes with the engine's constructor; delete
  `CornerKit::make`'s text.
- Read each Tiled sheet's image, clear colour, columns and loops, and a
  Tiled recipe's tile per mix, from the engine; delete the importer's
  `.tsx` reader and `Packer::animated`.

**Out (do not do):**
- The picture edits (1406), the game's tileset format.
- Re-importing or changing any bought art.

## Implementation steps

1. Move the pin past the engine ticket (`engine-change` §7) if needed.
2. Replace the marked items; keep the importer's output byte for byte.
3. Run `cargo xtask tileset-import` (with `cargo shuyi private-assets
   --library`) and compare with the committed tileset files.

## Acceptance criteria

- [ ] `grep -rn "engine-friction: 1450" crates/` finds nothing.
- [ ] The importer writes the committed tileset files unchanged.
- [ ] `tileset_import`'s tests pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing importer tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
