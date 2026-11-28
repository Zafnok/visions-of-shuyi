---
id: "0198"
title: Win back the thirty job-minutes per run the cache guard added
type: infra
milestone: M0 Foundation
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] The before/after table, with run ids, is in the Completion notes.
- [ ] The Windows and macOS test legs are within 1 minute of their
      pre-#741 medians on 5 `main` runs after the merge (or the ticket
      stopped at the measuring step, with the numbers).
- [ ] The guard test still fails a cache save of private outputs.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflow_guard.rs`'s tests cover the new cache step.

## Completion notes

*(Filled in by the session that completes the ticket.)*
