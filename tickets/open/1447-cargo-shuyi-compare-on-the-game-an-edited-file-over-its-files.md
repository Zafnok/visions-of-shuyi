---
id: "1447"
title: "`cargo shuyi compare` on the game: Trpg lays an edited file over its files"
type: infra
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1447 — `cargo shuyi compare` on the game: Trpg lays an edited file over its files

## Context

Found by the engine pin move of 2026-12-01 (`4a7b556f` → `81ff016f`,
issue #928), reading engine PR #762 (engine ticket 3713). The engine's
CLI now has:

- `clip [<out.gif>] [steps] [--from N] [--to N] [--stride N]`: a span of
  a headless run's frames as a looping GIF;
- `compare [<out.gif>] --file <path> --field <name> --a <ron> --b <ron>
  [steps]`: one replay played twice, a field of one of the game's RON
  files at value `a`, then `b`, the two clips side by side in one GIF,
  with a table of the scene's numbers at the end of each run, the
  differing first (`crates/cli/src/contract/clip.rs` at the pin).

`clip` already works on the game through `Trpg::session`
(`crates/tools/src/game_tools.rs`). `compare` needs
`GameTools::session_edited` (`crates/cli/src/game.rs` at the pin), whose
default answers that the game doesn't support it. The engine's own
`BasicTools::session_edited` (`crates/cli/src/basic.rs`) shows the
shape: read the file's text from the bundle, run `edit` on it, lay it
over the game's files as an owned layer (`Layer::owned("compare", ..)`),
start the harness on that.

The game tunes values in RON with Nick watching (`work-ticket` §4b, `cargo
shuyi run --watch`). When he can't sit for it, `compare` shows two values
from one replay in a PR or on a page for him; `clip` puts a moving
picture in a PR.

## Nick input

None.

## Scope

**In:**
- `Trpg::session_edited(options, file, edit)` in
  `crates/tools/src/game_tools.rs`: as `session`, with `file`'s text
  changed by `edit` before the game loads. `file` is its path in the
  game's files (`data/classes.ron`), read as the game reads it: the
  content's over `assets/`'s. The edited text is one owned layer over
  the game's bundle. An error names the file when it is missing or not
  text, and passes `edit`'s error on.
- Tests: comparing a value against itself on the test chapter gives
  identical halves; a data-table stat at two values gives differing
  numbers.
- `work-ticket`: one line in §4b naming `cargo shuyi compare` (tuning
  Nick can't sit for), and one in §4 naming `cargo shuyi clip` (a moving
  picture in a PR) beside `frame-png`; then `pwsh -File
  scripts/sync-agent-skills.ps1`.

**Out (do not do):**
- Choosing any value (a tuning ticket's job).
- The README's GIF (1403, which waits on engine 3446).
- Any engine change.

## Implementation steps

1. Estimate: about 60 production lines and 40 test lines.
2. `cargo shuyi docs session_edited`; read `BasicTools::session_edited`
   in the engine (above) and the game's `harness(&start)` and
   `trpg_content::bundle` (`layers`, `install`, `reading`).
3. The game's bundle is process-wide (`bundle::install`, installed the
   first time a file is read), and `compare` starts two sessions in one
   process. Build a bundle of the edited layer over `bundle::layers()`
   and start the harness inside `bundle::reading(..)` with it (it gives
   one thread a bundle of its own; tests use it for the Playdate's).
   Check that nothing reads a file after the harness is built (a lazy
   load would read the installed bundle); if something does, the session
   wraps each step in `reading` too.
4. Implement `session_edited` beside `session`, sharing its start
   options (`Start::of`).
5. Tests in `crates/tools` as **In** says, on the test chapter (debug
   build's test files, ADR-0057).
6. Try it on one data-table field (a class's base stat in the test
   chapter's fight), and put the GIF in the PR.
7. The `work-ticket` lines; sync the loaders.

## Acceptance criteria

- [ ] `cargo shuyi compare out.gif --file <a data table> --field <a stat>
      --a <x> --b <y> <steps>` writes a GIF and a table whose numbers
      differ; the GIF is in the PR.
- [ ] The same with `--a` equal to `--b` gives identical halves (a test).
- [ ] A missing or non-text `--file` is an error naming it (a test).
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `session_edited`'s errors (a missing file, a picture).
- Property: none.
- Snapshot / integration: the two comparisons above, through
  `GameTools` as the CLI calls it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
