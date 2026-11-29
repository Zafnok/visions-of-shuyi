---
id: "0198"
title: Win back the thirty job-minutes per run the cache guard added
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 0198 — Win back the thirty job-minutes per run the cache guard added

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T4, bucket *CI cost*; its siblings are the amendments to 0155, 0185 and
1255).

#741 (ticket 0171) turned off target caching wherever the private content
is checked out (all 20 `cache-targets` lines are `false`), so private bytes
never land in a cache (ADR-0117 §4). Every job stepped up at once at its
merge, including jobs that run no tests. Median successful job times:

| Job | Before (min) | After (min) |
| --- | --- | --- |
| test (windows) | 13.4 | 19.4 |
| test (macos) | 11.4 | 16.7 |
| test (ubuntu) | 8.5 | 13.9 |
| coverage | 12.4 | 16.4 |
| bench | 6.5 | 10.0 |
| playdate | 4.4 | 7.0 |
| wasm | 2.5 | 4.8 |

That is about 30 job-minutes per full run, about 6,100 in the window and
5–9 minutes on every PR's slowest leg. 0171's own notes (line 320) said to
measure the merged runs again; nobody did. 0174 put it out of scope.

## Nick input

None.

## Scope

**In:**
- Re-measure first: 10 merged `main` runs before 2026-11-18 against 10
  recent ones, per job. If the gap is under 10 job-minutes, record the
  numbers in the Completion notes and stop.
- Otherwise pick one: (a) a cache of the dependencies only, saved by one
  `main` job with no private checkout and restored read-only everywhere
  else; or (b) `cache-targets: true` with the private and workspace
  outputs deleted before the save. Record why in ADR-0117 §4.
- Extend `crates/xtask/src/workflow_guard.rs` so an unguarded save still
  fails its test.

**Out (do not do):**
- Any change that lets a cache hold private content.
- Other CI savings (0155, 0185, 1255 hold those).

## Implementation steps

1. Measure with `gh api repos/Zafnok/visions-of-shuyi/actions/runs/<id>/jobs`.
2. Change `.github/workflows/ci.yml` (and the other workflows the guard
   covers) for the chosen option.
3. Update `workflow_guard.rs` and its test; amend ADR-0117 §4.

## Acceptance criteria

- [x] The before/after table, with run ids, is in the Completion notes.
- [ ] The Windows and macOS test legs are within 1 minute of their
      pre-#741 medians on 5 `main` runs after the merge (or the ticket
      stopped at the measuring step, with the numbers).
- [x] The guard test still fails a cache save of private outputs.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflow_guard.rs`'s tests cover the new cache step.

## Completion notes

**Measured first** (2026-11-28): the median of each job's successful
time on 10 successful `ci.yml` pushes to `main` before #741 merged
(2026-11-18 02:26) and the 10 latest. Before: 44217092185 44215211952
44204633781 44200173805 44189384598 44182629906 44179122560 44169924386
44158502019 44127063704. After: 46193526192 46192030112 46187583649
46185003827 46182757394 46180868895 46180163546 46177662570 46124764512
46112314992.

| Job | Before (min) | After (min) | Change |
| --- | ---: | ---: | ---: |
| test (windows) | 13.8 | 23.6 | +9.8 |
| test (macos) | 11.6 | 17.6 | +6.0 |
| test (ubuntu) | 10.0 | 14.3 | +4.3 |
| bench | 7.2 | 9.7 | +2.5 |
| playdate | 4.4 | 6.8 | +2.4 |
| wasm | 2.3 | 4.4 | +2.1 |
| no-std | 1.0 | 1.8 | +0.8 |
| clippy | 1.1 | 1.8 | +0.7 |
| docs | 0.8 | 1.5 | +0.7 |
| export, fmt, tickets | 4.3, 0.4, 1.7 | 4.2, 0.4, 1.3 | about 0 |

The `coverage` job of the "before" runs (11.0) is now `test`'s Ubuntu
leg, and `shuyi-checks` (3.2) and `sonar` (1.3) are new since, so they
are left out. The jobs in both sum to **+37.6 job-minutes** a run (the
median run went 71.3 → 92.7), over the 10-minute bar: the fix went
ahead.

**Option (a)**, why in ADR-0117 §4's new amendment: a new `deps-cache`
job (`ci.yml`; Windows, macOS and Ubuntu for `test`, Ubuntu for
`bench`) checks out no private file, builds what `test` and `bench`
build on the public files, and saves that `target/` on `main` under
`deps-test` / `deps-bench`, only when the key is new (`lookup-only`, so
a run whose key exists takes seconds). `test` and `bench` restore it
with `save-if: false`. It covers the jobs worth about 22 of the 38
minutes; `playdate`, `wasm`, `no-std`, `clippy` and `docs` keep
`cache-targets: false` (about 7 minutes between them, each a small
cache of its own for little gain). The bench leg builds the profile the
engine's `crates/cli/src/bench.rs` names (`shuyi-bench` and three
settings); if the engine changes it, `bench` only misses the cache.

**Guard**: `workflow_guard.rs` passes a rust-cache step in a job with the
private files only with `cache-targets: false` or the literal
`save-if: false`; the `cache-workspace-crates`/`cache-all-crates`
"false" pair, which saved `target/`, no longer passes (no workflow used
it). The new test fails five wordings of a save (the `main`
expression, `true`, none, the old pair, `"true"`) and passes them in a
job without the private files. `ci_rules`' save-on-main rule (0174) also
takes `save-if: false`, and `gates.rs` lists `deps-cache` as CI-only.
`content-change`'s rule and 1297's Context say the same.

Not checked before the merge: the second criterion (Windows and macOS
`test` within a minute of 13.8 and 11.6 on 5 `main` runs after it) can
only be read once `deps-cache` has saved on `main`; this PR's own run
builds the caches' contents (a workflow changed) without saving them.

Follow-up: engine#3443 (which game 1400 ports) did not accept a
restore-only `save-if: false` step; with Nick's OK it is amended in
shuyi-engine PR 692, and 1400's Context says so.

Engine friction: none: CI configuration and its test, about 30
production lines as estimated.
