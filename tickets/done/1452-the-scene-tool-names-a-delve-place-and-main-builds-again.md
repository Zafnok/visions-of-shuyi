---
id: "1452"
title: The scene tool names a delve place, and main builds again
type: bug
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-02
---

# 1452 — The scene tool names a delve place, and main builds again

## Context

Two PRs merged to `main` on 2026-12-02 crossed: #962 (ticket 1277,
dungeon delves) added `NodeKind::Delve { delve }` to
`crates/core/src/worldmap.rs`, and #965 (ticket 1202) added the world
map's `places` to the scene tool, `crates/tools/src/game_tools/scene.rs`
(`world_map`), with an exhaustive `match` on `NodeKind` written before
`Delve` existed. Each PR was green on its own; together `trpg-tools`
doesn't compile (`E0004`, non-exhaustive patterns: `&NodeKind::Delve { .. }`
not covered). From `main` at `7d137c9a` CI is red on clippy, test (every
OS), wasm, playdate, export and shuyi-checks, so every open PR fails too,
and `cargo shuyi` itself (which builds `trpg-tools`) can't run. Found
while rebasing ticket 1095's branch.

## Nick input

None.

## Scope

**In:**
- The `NodeKind::Delve { .. } => "delve"` arm in the scene tool's world
  map `places`.
- `delve` in the scene tool's documented place kinds
  (`docs/engine/README.md`, the `world map` row).
- A test that a delve place on the test world map reads `kind: "delve"`.

**Out (do not do):**
- A `world_map.kind.delve` text for the world map's own place panel
  (`crates/ui/src/screens/world_map.rs` falls back to "empty" for a delve
  through its `_` arm); that is player-facing text, not this bug.
- Any change to how CI catches crossed merges (a merge queue).

## Implementation steps

1. `crates/tools/src/game_tools/scene.rs`, `world_map`: add
   `NodeKind::Delve { .. } => "delve",` to the `kind` match.
2. `docs/engine/README.md`: add `delve` to the `world map` row's list of
   place kinds.
3. `crates/tools/src/game_tools/tests.rs`: a test that saves on the test
   world map, sets the `test_delve` flag in the save (it shows the hidden
   Old Mine, `mine`), loads it and reads the mine's place as `delve`.

## Acceptance criteria

- [x] `cargo check --workspace --all-targets` compiles on the branch.
- [x] `the_scene_names_a_delve_place` passes in `trpg-tools`.
- [x] The README's `world map` row names `delve`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the scene tool's test above, through the harness and a
  save, as 1202's world-map tests do.

## Completion notes

Done as planned: one arm in the scene tool's `places`, `delve` in the
README's `world map` row, and `the_scene_names_a_delve_place`, which
saves at Millbrook, sets `test_delve` in the save so the hidden Old Mine
shows, loads it and reads the mine's `kind` as `delve`. The world map's
own place panel still calls a delve "empty" through its `_` arm; that is
player-facing text and stays out of this bug (Scope, Out).

### For the Act 1 playtest (1064)

Nothing for the playtest: a dev tool's output only, no gameplay change.
