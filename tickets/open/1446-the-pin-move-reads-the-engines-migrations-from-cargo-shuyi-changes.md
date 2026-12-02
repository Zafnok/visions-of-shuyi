---
id: "1446"
title: "The pin move reads the engine's migrations and their call sites from `cargo shuyi changes`"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1446 — The pin move reads the engine's migrations and their call sites from `cargo shuyi changes`

## Context

Found by the engine pin move of 2026-12-01 (`4a7b556f` → `81ff016f`,
issue #928), reading engine PR #700 (engine ticket 3456). The engine's
CLI now has `shuyi changes [--from <sha>] [--to <sha>] [--feed <file or
URL>] [--json]` (`crates/cli/src/contract/changes.rs` at the pin): for
each entry of the engine's change feed past the game's pin (read from
`Cargo.lock`, or `--from`), its API lines, its `Breaking:` and
`Behaviour:` lines, and its migrations, each with the code before and
after and the call sites of its `find` strings in the game's `*.rs` and
`Cargo.toml` files (file, line, column). It fetches the feed from the
engine's site with `curl` (`--feed` gives it as a file instead).

Today the `engine-pin` skill's step 3 finds a *Breaking* row's call
sites from the compiler's errors after pinning, and searches the game for
each `Behaviour:` line by hand. `changes` gives both before the pin
moves. The watcher (`crates/engine-watch`, ADR-0096) stays: the feed has
no PR labels, unblocked game tickets or `engine-friction` markers, which
the issue's report is built from.

## Nick input

None.

## Scope

**In:**
- `.claude/skills/engine-pin/SKILL.md`: step 2 also runs `cargo shuyi
  changes --to <main's commit>` on `main` before the pin moves and keeps
  its answer (`--json` beside the report); step 3 starts each *Breaking*
  row from its migrations' call sites and each `Behaviour:` search from
  the answer's lines, and still runs the gates for what the feed missed.
- `pwsh -File scripts/sync-agent-skills.ps1` after the edit.

**Out (do not do):**
- The watcher, the pin ledger (`docs/engine/pins.md`) and `cargo xtask
  engine-pin --check`.
- Any engine change (a gap in the feed is an engine ticket,
  `engine-change`, "ticket and follow-up").

## Implementation steps

1. Estimate: about 15 lines of the skill.
2. On `main`, run `cargo shuyi changes --from 4a7b556f --to 81ff016f`
   (add `--json` for the full answer). If the feed starts later than
   `4a7b556f`, say so and compare what it has.
3. Compare its answer with the fixes the 2026-12-01 pin PR made (its
   ledger section in `docs/engine/pins.md`): the root `Cargo.toml`'s kit
   features for #689; the `Step::IfTest` and `Step::Set` arms and the
   `@if` error text in `crates/content/src/dialogue*`; the format
   registry test for #738 (`crates/content/src/formats/tests.rs`); the
   story-variable refusal (`parse_dlg`, #763). Note in the Completion
   notes what it found and what it missed.
4. Edit the skill's steps 2 and 3 as **In** says, keeping what the
   comparison showed it misses as a by-hand check.
5. `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

## Acceptance criteria

- [ ] `engine-pin`'s step 2 runs `cargo shuyi changes` before the pin
      moves, and step 3 uses its call sites and `Behaviour:` lines.
- [ ] The Completion notes list what `changes` found and missed for
      `4a7b556f` → `81ff016f`.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: none (a skill's text).
- Property: none.
- Snapshot / integration: the run in step 2, its answer summarized in
  the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
