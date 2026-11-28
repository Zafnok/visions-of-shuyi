---
id: "0199"
title: Mutation misses in the battle screen get module tests, and test-only modules behind a compound cfg are skipped
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0199 — Mutation misses in the battle screen get module tests, and test-only modules behind a compound cfg are skipped

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T7 and T8, bucket *Tests*; its siblings are 1428, 1429 and the amendments
to 0176, 0177 and 1214).

- About 30 of the 60 PRs that changed Rust needed a mutant-fix commit. 9
  of about 30 misses were in `crates/ui/src/screens/battle/mod.rs` (#755,
  #754, #783, #784, #837) or `battle/glyph.rs` (#742, #754, #828); #783 and
  #837 went red twice on the same miss. About 25 extra test-only commits
  each re-ran CI, Playtest and Mutants. 0150 (#874) added the local
  `--in-diff --list` step on 11-28, so this window is the baseline.
- #801 lost one whole 4-shard round (10–19 minutes a shard) to `lab()` in
  `range_contrast_tests.rs`, a test-only module behind a compound `cfg`
  that mutants still mutated; it got a hand-written `exclude_re`.

## Nick input

None.

## Scope

**In:**
- run-gates' mutants paragraph (lines 147–160): one merged sentence: a new
  guard, negation or comparison in `battle/mod.rs` or `battle/glyph.rs`
  gets a unit test in that module's tests, and nobody pushes again while a
  MISSED line from the last run is unaddressed. Drop its separate "most PRs
  that needed a second round…" sentence (a rule out for the rule in).
- `.cargo/mutants.toml`: `exclude_globs` for `range_contrast_tests.rs` and
  `crates/core/src/testing.rs`; remove the `exclude_re` for `lab()`.
- A test in xtask that lists modules declared under `cfg(all(test, …))`
  and fails on one missing from `exclude_globs`.

**Out (do not do):**
- `harness.rs` (behind `cfg(any(test, feature = "harness"))`): it is built
  outside tests and stays mutated.
- Changing how CI shards mutants (0150, 0155).

## Implementation steps

1. Edit `.cargo/mutants.toml`; check with `cargo mutants --list` that the
   two files no longer appear.
2. Add the test next to the other repository checks in `crates/xtask`.
3. Edit run-gates' SKILL.md; run `pwsh -File scripts/sync-agent-skills.ps1`.

Expected size: about 40 production lines and 40 of tests.

## Acceptance criteria

- [ ] `cargo mutants --list` names nothing in the two excluded files.
- [ ] The new test fails on a stand-in `cfg(all(test, …))` module that
      isn't listed.
- [ ] The next retro counts PRs with a mutant-fix commit against this
      window's baseline (about 30 of 60).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the new xtask test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
