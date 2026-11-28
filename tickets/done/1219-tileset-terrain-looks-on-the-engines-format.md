---
id: "1219"
title: "Tileset terrain looks on the engine's format: look.rs and the terrain half of the tileset checks go"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 1219 — Tileset terrain looks on the engine's format

## Context

The game/engine boundary audit of 2026-11-03 found that
`crates/content/src/tileset/look.rs` (191 production lines: `LookFile`,
`LayerFile`, `CornersAt`, `SidesAt`, `Looking`, `missing`,
`name_problem`) and the terrain half of `tileset.rs` (`Checker::inside`,
`grid_rect`, `inside`, the `tile_px` and `looks` rules of
`own_problems`, the look loop of `parse_tileset`) name nothing of this
game but `TILE_LOOKS`, the terrain lookup and the words "not in
terrain.ron". `docs/engine/boundary.md` contradicts itself: line 170
marks `tileset/look.rs` E, line 177 keeps the format here "because the
terrain names are this game's", which 1116's terrain resolver for maps
made stale.

[engine#2243](https://github.com/Zafnok/shuyi-engine/blob/main/tickets/open/2243-terrain-tiles-for-a-tileset-as-a-format.md)
adds `shuyi_assets::tileset::{TerrainTilesDef, LookDef, LayerDef,
TileRules}`, their `problems` and `resolve`, and `ImageRect::cell` and
`ImageInfo::holds`. This ticket moves the tileset loader onto them. The
tileset files don't change: their fields are the engine's spelling.

**2026-11-25, from 1318:** `TILE_LOOKS` (`crates/content/src/map.rs`)
gained a third look a map can name, `rogue_adventure`; in `look.rs` only
a test's expected message changed (the list of names). engine#2243 takes
the look names a map may give from the game, so it covers this.

**2026-11-26, from 1361 (ADR-0133):** `LayerFile::Corners` in `look.rs`
gained `size` (pixels, each side in the tile side range, every picture
inside the image), `offset` and `skip` (real terrains), set on
engine#3246's `CornerLayer` after `new`; `Looking::mixes` takes the
picture size. engine#2243's `LayerDef::Corners` had only `of` and
`tiles`; Zafnok/shuyi-engine#607 (Nick's OK) adds the three fields and
their checks to its scope.

**2026-11-26, from 1356 (ADR-0134):** `LookFile` in `look.rs` gained an
optional `trees` (`tileset/trees.rs`: the trees standing on a look's
forest, their frames and stills), read with `Looking`'s `sized` and
`terrains` (now `pub(super)`). engine#2243's `LookDef` doesn't have it
and needn't: trees are this game's own data riding in a look. When this
ticket moves the loader onto `LookDef`, it reads `trees` beside it (or
takes it out of the look before the engine reads the rest), and keeps
`trpg_content::tileset::Trees` and its checks as they are.

**2026-11-27, from 1378:** `LookFile` in `look.rs` and the file's top
level gained `props` (the pictures a map places by name), written with
the engine's own `PropAt` (engine PR #620, in the pin), so the files
already have the engine's field names and shape; `Looking::prop` checks
a name, the size's sides and the picture inside the image, as
`LookDef`'s `problems` and `resolve` do. This ticket deletes the game's
props reading with the rest of `look.rs`. `frames.rs` (the game's own,
ADR-0131) now moves a prop at its size and swaps `Look::props` in
`look_at`; it stays. `map::check_props` (a map's placed names against
its tilesets' looks) stays in this ticket.
**Either order with 1409:** if 1409 is done, `check_looks` already
does that check: hand it the engine's looks this ticket keeps; if not,
keep `check_props` working on the new type (1409 then moves it to the
engine's `check_looks`).

## Nick input

None. Nothing a player sees changes; an unknown terrain's error text
does (the engine's words).

## Scope

**In:**
- ~~The pin past engine#2243.~~ Done by the pin move of 2026-11-27 (`docs/engine/pins.md`).
- **Props, either order with 1378.** Engine PR #620 (2281), in the pin
  since the same move, reads a look's `props` in the terrain-tiles
  format (`TerrainTilesDef`, each `LookDef` its own; the pictures a map
  places by hand, engine 3247). If 1378 is done, the game's `LookFile`
  reads `props` too: take the engine's in their place and delete the
  game's reading and checks of them with the rest of `look.rs`. If not,
  there is nothing of the game's to delete; add a line to 1378 that its
  props come from the engine's format.
- `TilesetFile`'s `layers` and `looks` typed with the engine's `LayerDef`
  and `LookDef`; when `terrain`, `image` and `tile_px` are all written, a
  `TerrainTilesDef` built from them, checked with `problems(&TILE_RULES)`
  and resolved with `resolve`.
- `look.rs` deleted; `grid_rect` and `inside` replaced by
  `ImageRect::cell` and `ImageInfo::holds` in the unit-picture checks.
- The tests of moved checks deleted; the game keeps its own.
- `docs/engine/boundary.md` lines 170 and 177.
- **Either order with 1222:** if 1222 is done, drop `tileset/look.rs`
  from the line-170 row it left; if not, remove `tileset/look.rs` from
  that row here (1222 then removes `portrait.rs`).
- **Either order with 1233:** if 1233 is done, edit the tileset rows as
  it left them; if not, edit lines 170 and 177 as they stand (1233
  keeps this ticket's wording).

**Out (do not do):**
- Changing a tileset file, `assets/tilesets/README.md`'s format, units,
  walking sheets or `LEAD_PICTURES`.
- Moving the tileset into the registry (`formats.rs`): its units need the
  class and character tables.

## Implementation steps

1. ~~**Pin** past engine#2243~~ (done by the pin move of 2026-11-27 (`docs/engine/pins.md`)); read its API,
   `props` included.
2. In `crates/content/src/tileset.rs`: a `TILE_RULES:
   TileRules<'static>` of `map::TILE_LOOKS` and `SIDE_PX`; the terrain
   map `BTreeMap<String, TerrainId>` from `refs.terrain` (each
   `TerrainDisplay`'s id with `id_of`); in `parse_tileset`, the def's
   `problems` and `resolve` errors joined to the unit problems; keep
   `own_problems`' id, `unit_px` and "terrain needs `image`/`tile_px`,
   layers and looks need `terrain`" rules.
3. Re-export `CornerLayer, Layer, Look, MIXES, TileLayer, mix, mix_name,
   parse_mix` from `shuyi_assets::tileset` (xtask's `tileset_import`
   uses `mix` and `parse_mix`). Delete `tileset/look.rs`.
4. Tests: delete `a_tileset_reads_its_layers_and_its_other_looks`,
   `a_layer_names_real_terrain_and_real_mixes_inside_the_image`,
   `every_look_has_a_tile_for_every_terrain_and_a_name_a_map_can_give`,
   the rectangle cases of `every_rectangle_lies_inside_the_image`, and
   look.rs' test; keep `the_embedded_test_tileset_loads`, the unit and
   coupling tests, and add one that an unknown terrain in a layer comes
   back with the tileset's file.
5. Boundary rows (above): `tileset.rs` keeps units and the file's
   coupling; the ground's format is the engine's.
6. **Measure** with `cargo xtask code-lines`: estimate about 230
   production lines removed and 35 added; about 250 test lines removed.

## Acceptance criteria

- [x] `shuyi-engine.rev` is at or past the commit that closed engine#2243.
- [x] `crates/content/src/tileset/look.rs` doesn't exist;
      `grep -n "fn grid_rect\|fn inside" crates/content/src/tileset.rs`
      finds nothing.
- [x] Every tileset in `assets/` and `assets-test/` loads unchanged
      (`the_embedded_test_tileset_loads`, the all-assets test).
- [x] An unknown terrain in a layer is reported with the tileset's file
      (a test).
- [x] All gates in the `run-gates` skill pass, including
      `cargo xtask ticket-lint --check-engine`.

## Tests required

- Unit: the kept tileset tests and the new terrain-error test.
- Integration: the all-assets test.

## Completion notes

- `TilesetFile`'s `layers`, `props` and `looks` are the engine's
  `LayerDef` and `PropAt`; a look of `looks` is the game's `LookFile`
  (the engine's `LookDef` fields and the game's own `trees`, since
  `LookDef` denies unknown fields). When `image`, `tile_px` and
  `terrain` are all written, `TilesetFile::terrain_tiles` builds a
  `TerrainTilesDef`, checked with `problems(&TILE_RULES)` (`TILE_LOOKS`,
  `SIDE_PX`) and, when the image is in the bundle, resolved with
  `resolve` against the terrains by name. The engine's errors come back
  after the game's (units, coupling), with the tileset's file.
- `tileset/look.rs` is deleted; `grid_rect` and `inside` gave way to
  `ImageRect::cell` and `ImageInfo::holds`; `Checker::inside` is
  `Checker::report_outside` (the units', the moving cells' and the
  trees' rectangle check). `own_problems` keeps the id, `unit_px` and
  the coupling rules; `tile_px`'s sides and the looks' names are the
  engine's now.
- **Deviation:** the trees borrowed `Looking`'s `sized` and `terrains`;
  they now have their own small reader, `trees::Reading`, with those
  two methods moved over. Their checks and messages are unchanged
  ("not in terrain.ron" stays for trees: they are the game's data).
- **Props (1378 was done):** the game's props reading and checks went
  with `look.rs`; `map::check_props` is untouched (1409 still open), on
  the engine's `Look` as before.
- Tests deleted as the ticket listed, plus `grids_start_at_their_origin_and_saturate`
  (the grid cell and `holds` are the engine's), `a_corner_layer_may_size_move_and_skip_its_pictures`
  and `a_look_reads_the_props_a_map_may_place_and_checks_them` (the
  engine's format reads and checks both now). Kept the "layers, props and
  looks need `terrain`" cases inside `terrain_its_size_and_the_image_come_together`;
  `every_rectangle_lies_inside_the_image` is `every_unit_picture_lies_inside_the_image`;
  added `an_unknown_terrain_in_a_layer_comes_back_with_the_tilesets_file`.
- Error text that changed: an unknown terrain in a look or a layer says
  "is not one of the game's terrains" (the engine's words); missing
  tiles are listed by terrain name order.
- `docs/engine/boundary.md`: the `tileset/look.rs` row (1233 had split
  it from `portrait.rs`, so 1222 has nothing of this ticket's to drop)
  is "E → moved"; `tileset.rs` is "M → cut", with what stays.
- Friction: estimate 35, measured 128 added / 335 removed (3.7×),
  outcome 4 (accept), row in `docs/engine/friction.md`: the trees'
  reader moved, and the game's `LookFile` copied into the engine's def.

### For the Act 1 playtest (1064)

Nothing for the playtest: no tileset file changed and every one loads
to the same looks; only an error's wording differs.
