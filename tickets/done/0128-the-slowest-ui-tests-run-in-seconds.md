---
id: "0128"
title: The slowest ui tests run in seconds, checking just as much
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 0128 — The slowest ui tests run in seconds, checking just as much

## Context

The unmutated `trpg-ui` test run under nextest on CI has grown from about
95 s (2026-10-04) to 232 s (2026-10-15). Ticket 0127 found that 32 tests
of 5 s or more take 486 of its 814 thread-seconds. They slow down every
`cargo test` (the `test` jobs of `ci.yml`, coverage, the local gates) and
every mutation run that reaches them. Ticket 0127 moves them to the end of
the mutation run; this ticket makes them cheap.

The slowest, from the unmutated run of PR #287's mutation run
(run 38796893781, artifact `mutants-pr-1-…`, `log/baseline.log`), debug
build, seconds:

| Test | s |
| --- | --- |
| `it`: `map_skin::the_skin_never_changes_the_game` (`crates/ui/tests/it/map_skin.rs`) | 90 |
| `screens::battle::path::tests::steered_paths_are_legal_and_follow_the_cursor` | 38 |
| `it`: `title_cinematic::a_press_in_the_silence_keeps_the_menu_past_the_loop` | 26 |
| `dialogue::tests::no_embedded_scene_shows_someone_who_is_gone` | 20 |
| `map_view::sprite::ground::tests::every_tile_of_the_map_has_one_picture_of_its_own_and_none_spills` (now Shuyi Engine's, see *Out*) | 19 |
| `map_view::sprite::tests::sprite_skin_paints_only_the_area` | 19 |
| `map_view::sprite::tests::sprite_units_skin_paints_only_the_area` | 19 |
| `map_view::glyph::tests::glyph_skin_paints_only_the_area` | 19 |
| `map_view::sprite::tests::tiles_lie_inside_the_area_edge_to_edge` | 19 |
| `map_view::sprite::units::tests::a_picture_is_centred_and_stands_on_the_hp_bar` | 19 |
| `screens::title::tests::the_next_launch_never_shows_the_same_backdrop` | 18 |
| `it`: the other `title_cinematic::…` tests and the `dialogue_log::…` tests | 6–12 each |
| `harness::tests::the_title_music_clock_counts_up_and_wraps_at_the_track_length` | 10 |

Many are proptests (256 cases by default) that redo expensive setup in
every case: e.g. `no_embedded_scene_shows_someone_who_is_gone` calls
`trpg_content::load_embedded()` (parses all the game's content) in each of
its 256 cases.

## Nick input

`None.`

## Scope

**In:**
- The tests in the table, and any shared test helper that makes them slow
  (`ctx()`, `sized()`, `sheets()`, content loading, harness runs).

**Out (do not do):**
- Checking less (CLAUDE.md rule 5): no fewer proptest cases, no
  `#[ignore]`, no narrower input strategies, no deleted assertions. If a
  test can only get faster by checking less, leave it and say why in the
  completion notes.
- Changing game code to make a test faster, unless the change is a plain
  speed-up with no change in behaviour (then name it in the PR).
- Turning on optimisation for the workspace crates in the `dev`/`test`
  profiles: it slows every mutant's build (ADR-0073).
- The mutation workflow (ticket 0127).
- `every_tile_of_the_map_has_one_picture_of_its_own_and_none_spills`:
  it moved to Shuyi Engine with the tactics kit's sprite ground (1115),
  so it runs in the engine's suite, not this one.
- `map_view::sprite::tests::tiles_lie_inside_the_area_edge_to_edge`:
  1232 deletes it (a copy of the grid kit's test, from the game/engine
  boundary audit of 2026-11-03). **Either order with 1232:** if 1232 is
  done, it is gone; if not, leave it to 1232 rather than speed it up.
  1232 keeps `sprite_skin_paints_only_the_area`,
  `sprite_units_skin_paints_only_the_area` and
  `glyph_skin_paints_only_the_area` (they paint this game's units), so
  they stay this ticket's. 1231 deletes none of the table's tests (its
  tests are `trpg-content`'s), and 1218 keeps
  `no_embedded_scene_shows_someone_who_is_gone`.

## Implementation steps

1. Time the suite locally with `cargo test -p trpg-ui -- --report-time`
   or `cargo nextest run -p trpg-ui` (nextest prints each test's time; it
   is not `cargo mutants`, which must not run on Nick's machine). Write
   the before numbers down.
2. For each test in the table, find where the time goes (a quick
   `std::time::Instant` print, or reading the test). Typical fixes:
   - Setup that does not depend on the proptest inputs (loading content,
     building a skin, decoding an atlas) moves out of the case into a
     `std::sync::LazyLock` / `OnceLock` shared by the cases.
   - A harness test that plays many frames one at a time: check whether
     the harness can step in bigger slices with the same assertions
     (ticket 0205's harness, `crates/ui/src/harness.rs`).
   - A check that repaints a whole buffer for every case where one paint
     plus a comparison would do.
3. Keep every assertion and every input the test had. Re-run and write
   the after numbers.

## Acceptance criteria

- [x] Each test in the table runs in under 5 s locally in a debug build,
      or the completion notes say why it can't without checking less.
- [x] No test lost cases, inputs or assertions (the PR description lists
      each test changed and what moved).
- [x] The completion notes have before/after times for each test, and the
      unmutated `ui` test time from the PR's own mutation run if it has one.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit / property: the existing tests, unchanged in what they check.

## Completion notes

**Where the time went.** Nearly all of it was `Ctx::embedded()`, which
parses every file of the game (about 50 ms in a debug build, far more
under load) and was called in each of a proptest's 256 cases, twice in
`steered_paths_are_legal_and_follow_the_cursor`, and 400 times in
`the_next_launch_never_shows_the_same_backdrop`. The rest was
`map_skin::the_skin_never_changes_the_game` playing its 63-second script
ten times, one after another.

**What changed** (no case, input or assertion removed; every test checks
what it did):

- `harness::embedded()` (new): `Ctx::embedded()` with the content loaded
  and checked once per test program and per bundle, then cloned for each
  call (a clone is about 3 ms). It is kept by bundle because a test may
  read another build's (`bundle::reading`, the demo's): the first version,
  kept once per process, failed `demo::the_demo_ends_after_chapter_1_…`.
  The `Harness` (`embedded_ctx`) and the unit tests' `screen::tests::ctx()`
  use it, so every test built on either gets it: the map skins'
  proptests, the path and title tests, and the other slow ones outside
  the table that use `ctx()` (`the_playdate_skin_paints_only_the_area`,
  `lessons::…any_order_closes_the_lesson_exactly_when_all_are_ticked`,
  `the_info_hint_keeps_the_name_up_to_the_help_rows_room`).
- Game code, a plain refactor with no change in behaviour: the load and
  key check of `ShuyiCtx::embedded` moved into
  `screen::embedded_content()`, so the cache and the game use one path.
- `no_embedded_scene_shows_someone_who_is_gone`: the content and its
  `Cast` (neither depends on the case) are built once in a `LazyLock`,
  not in each case.
- `the_skin_never_changes_the_game`: the ten plays (glyph at both zooms,
  `sprite`, `test_auto` and `sprite_units` at both, two skins at dusk)
  run at once, a thread each, then are compared in the same order with
  the same messages.

**Times**, local debug build, nextest, one test at a time (`-j1`), s.
The machine was shared with another busy process, so they vary by about
±1 s from run to run:

| Test | before | after |
| --- | --- | --- |
| `map_skin::the_skin_never_changes_the_game` | 24.7 | 4.5–5.7 (7.9 once under load) |
| `path::steered_paths_are_legal_and_follow_the_cursor` | 47.2 | 2.9 |
| `title_cinematic::a_press_in_the_silence_keeps_the_menu_past_the_loop` | 3.8 | 1.6–2.8 |
| `dialogue::no_embedded_scene_shows_someone_who_is_gone` | 15.6 | 2.2 |
| `sprite::sprite_skin_paints_only_the_area` | 15.7 | 2.5 |
| `sprite::sprite_units_skin_paints_only_the_area` | 18.0 | 3.8 |
| `glyph::glyph_skin_paints_only_the_area` | 14.6 | 1.8 |
| `sprite::tiles_lie_inside_the_area_edge_to_edge` | 20.4 | 2.5 |
| `sprite::units::a_picture_is_centred_and_stands_on_the_hp_bar` | 25.0 | 2.2 |
| `title::the_next_launch_never_shows_the_same_backdrop` | 16.6 | 1.4 |
| `harness::the_title_music_clock_counts_up_and_wraps_at_the_track_length` | 0.7 | 1.1–1.8 (unchanged code; noise) |
| outside the table: `playdate::the_playdate_skin_paints_only_the_area` | 16.9 | 1.4 |
| outside the table: `lessons::any_order_closes_the_lesson_exactly_when_all_are_ticked` | 31.1 | 1.7 |
| outside the table: `battle::the_info_hint_keeps_the_name_up_to_the_help_rows_room` | 19.1 | 1.4 |

The whole `trpg-ui` suite under nextest, all in parallel: 25 tests of
5 s or more before, 4 after (`voice::a_music_volume_plays_at_that_percent_of_full`
and three that were slow only because they ran beside others). The
suite's wall time didn't move here (69 s, 71 s), since 24 cores run the
2,656 test processes and the other process was busy; CI's 4-core
runners and its mutation run gain more, since a mutant that reaches
these tests now costs seconds, not minutes. This PR runs no mutation
run of its own before merging, so there is no unmutated time from one
yet.

**`the_skin_never_changes_the_game` is near the 5 s line, not safely
under it.** In threads it takes as long as its slowest play, the
`test_auto` tileset at dusk: about 4 s alone, the 1,800 frames of each
30-second wait each painting the tileset's ground and its shade. Going
lower means fewer frames (fewer or shorter waits: checking less) or a
faster sprite ground paint, which is the engine's (`shuyi_ui::grid::sprite`).

The `title_cinematic` and `dialogue_log` tests of the table already ran
in 1–3 s before this ticket (another change since 0127 made them fast).
`tiles_lie_inside_the_area_edge_to_edge` (left to 1232) got faster only
through the shared `ctx()`; the test itself is untouched.

Nothing for the playtest: test speed only, no game behaviour changed.
