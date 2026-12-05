---
id: "1466"
title: A merge of main keeps the mutants iterate list, and the append-only logs merge by union
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 1466 — A merge of main keeps the mutants iterate list, and the append-only logs merge by union

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
CI-3, bucket *CI cost*; its siblings are 1464, 1465 and the 0177
amendment).

`mutants.yml`'s `--iterate` cache key holds the merge base (lines ~40–47:
"a rebase or a merge of main drops it, and the next run tests every
mutant again"). From 11-26 to 11-28, 23 merge-of-`main` heads cost 6,180
of 27,086 PR job-minutes (23%), 269 each, Mutants 2,285 of that. After
11-29 (0174, 0144) the rate fell to 16 merges in 41 PRs, about a third.
work-ticket already says to merge `main` only for a real conflict.

The conflicts that force those merges include `docs/engine/friction.md`
(16 commits in the window; #936 merged `main` twice for it) and the pin
ledger `docs/engine/pins.md`. Both are append-only tables.

## Nick input

None.

## Scope

**In:**
- Key the iterate cache by PR (branch) instead of merge base, and on a
  merge of `main` keep the caught list for mutants in files the merge did
  not change. Mutants in files the merge touched are tested again.
- `.gitattributes`: `docs/engine/friction.md merge=union` and
  `docs/engine/pins.md merge=union`. Git's built-in union driver applies
  to local merges, which is how sessions merge `main`. GitHub's merge
  button ignores it, which is fine: those merges have no conflict to
  resolve.

**Out (do not do):**
- Splitting the logs into one file per row (only if union merges turn out
  to garble rows; then file it).
- Changing when sessions merge `main` (work-ticket already says).

## Implementation steps

1. Read `mutants.yml`'s cache key and its save step, and run-gates'
   mutants paragraph.
2. Change the key; on restore, drop the caught entries whose file appears
   in `git diff --name-only <old-base> <new-base>`.
3. Add the two `.gitattributes` lines; check a local merge of two rows
   appended at the same place keeps both.
4. Update run-gates' line about "a rebase or a merge of main starts
   over" to match.

## Acceptance criteria

- [ ] On a PR that merges `main`, the next Mutants run tests only the
      mutants in files the merge touched plus the PR's new ones (a run
      linked in the notes).
- [x] A local merge of two branches that each append a `friction.md` row
      ends with both rows and no conflict.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflow_guard.rs` covers the new key's shape.

## Completion notes

- `mutants.yml`: the iterate cache's key is now
  `mutants-iterate-pr<N>-run<run>-<attempt>` (restore prefix
  `mutants-iterate-pr<N>-run`: the `-run` keeps PR 12 from restoring PR
  123's). The cache also holds `base.txt`, the merge base the list was
  made on. The plan job runs the new `scripts/mutants-iterate-trim.sh`
  on what it restored: same base, the list stays; another base, each
  mutant in a file `git diff --name-only <old> <new>` names is dropped
  (tested again); no `base.txt` (a cache from before this change) or a
  base the clone lacks, the list is emptied.
- **Deviation:** the shards and the save job used to restore the cache
  by the plan's exact key, which would hand them the untrimmed list. The
  plan now uploads the trimmed list as a one-day artifact
  (`mutants-iterate-<run>`, mutant names only, as the cache held) and
  both download it, so all three read the same list and the save job
  doesn't put the dropped mutants back.
- `.gitattributes`: `merge=union` on `docs/engine/friction.md` and
  `docs/engine/pins.md`. Checked in a scratch repository: two branches
  that each insert a row after the log table's last row merge with both
  rows and no conflict.
- run-gates' mutation paragraph says what a merge of `main` now keeps.
- `workflow_guard::iterate_key_problems` checks the key's shape (PR and
  run, never the base, the exact restore prefix, a restore and a save
  step), with unit tests and a test on the real `mutants.yml`.

- **First criterion not shown on this PR.** Its diff has no mutants
  (`workflow_guard.rs` compiles only for its tests), so its Mutants run
  ([47451710348](https://github.com/ibasho-corp/visions-of-shuyi/actions/runs/47451710348))
  ran the new restore and trim steps (`Cache not found for input keys:
  mutants-iterate-pr992-run47451710348, mutants-iterate-pr992-run`)
  and saved nothing, and a merge of `main` here would have nothing to
  keep. The trim itself was checked in a scratch repository: a moved
  base drops only the mutants of the changed file (and not a
  `a/x.rsz` beside `a/x.rs`), the same base keeps the list, and a
  missing or unknown base empties it. The first PR with mutants that
  merges `main` shows it in its plan job's log: `base moved <old> ->
  <new>: N files changed, K of M caught mutants tested again`.

Nothing for the playtest: CI and merge settings only.
