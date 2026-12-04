---
id: "1465"
title: The dependency cache stops rebuilding cold, and 0198's win-back is re-measured
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1465 — The dependency cache stops rebuilding cold, and 0198's win-back is re-measured

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
CI-5, bucket *CI cost*; its siblings are 1464, 1466 and the 0177
amendment).

The 11-28 retro priced 0171's cache guard at about 30 job-minutes per
full CI run, and 0198 (#917) was meant to win it back. Its timing box
(`tickets/done/0198`, line 73: Windows and macOS test legs within 1 minute
of 13.8 / 11.6) was never ticked.

Measured on 10 full `main` runs before (11-26 to 11-27) and 10 after
(12-02 to 12-04), all jobs: the mean went from 103.0 to 95.7
job-minutes, but #901 removed coverage (16.9) and added sonar (1.3). Net
of those, a full run went from 86.1 to 94.3, about 8 job-minutes worse.
The test legs did fall (Windows 19.8 → 16.1, macOS 16.6 → 13.8, Ubuntu
13.0 → 12.5). The new deps-cache job added 9.3 on average: it rebuilt cold in 3 of the 10 runs
(47208202063 37.8, 46949586513 31.9, 46968317821 11.6). Other jobs
rebuilt cold at times too (run 47240450954: tickets 10.0, no-std 9.8,
bench 14.8).

## Nick input

None.

## Scope

**In:**
- Find why the deps cache misses. Candidates: the key changes with
  `Cargo.lock` (engine pins move it), or eviction under the repository's
  10 GB cache limit (`gh api repos/ibasho-corp/visions-of-shuyi/actions/cache/usage`,
  and the mutants `--iterate` caches' share).
- Fix the cause found (a stabler key, a restore-keys fallback, or pruning
  the caches that crowd it out), within ADR-0117 §4's rule that a saved
  cache holds no private outputs.
- Re-measure 10 `main` runs against the 10 "before" runs above, all jobs,
  and tick or amend 0198's box in the Completion notes.

**Out (do not do):**
- Reverting 0171's guard.
- Changing the test legs themselves.

## Implementation steps

1. Read the deps-cache job and its key in `ci.yml`, and the rust-cache
   settings in the other jobs.
2. List the repository's caches by size and age; find which key the 3
   cold runs missed.
3. Fix it, extend `workflow_guard.rs` if the key's shape changes, and run
   the gates.
4. After merge, measure 10 full `main` runs and write the table in the
   Completion notes.

## Acceptance criteria

- [ ] The Completion notes name the cause of the cold rebuilds, with the
      cache listing behind it.
- [ ] 10 full `main` runs after the fix average under 86 job-minutes net
      of sonar, or the notes say why not and what is left.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflow_guard.rs` if the key changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
