---
id: "1464"
title: A pin Land fold counts as docs when the private tree is unchanged
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1464 — A pin Land fold counts as docs when the private tree is unchanged

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
CI-1, bucket *CI cost*; its siblings are 1465, 1466 and the 0177
amendment).

Since 0195 (#883, ADR-0135) each PR that changes private files carries
`assets-private.d/<branch>.rev`, and `private-land.yml` folds it into
`assets-private.rev` with an automatic `[pin] Land …` commit on `main`.
ADR-0135 §4 (lines 56–66) says the fold changes no content: the private
`main` then holds exactly what the effective pin held.

But `.github/workflows/changes.yml:150` counts a push as docs-only only
when the changed code paths are exactly ` assets-private.rev`. A fold also
deletes `assets-private.d/<branch>.rev`, so every fold counts as code and
runs the full set. Raw jobs of 4 Lands: CI 93.5–100.7 job-minutes, CodeQL
9.6–10.1, Security 1.7–1.9, Playtest page 1.2–6.2 (Playtest itself is
already skipped). There were 15 Lands from 11-28 to 12-04, about
1,500–1,900 job-minutes a week, each holding about 20 runner slots right
after a merge.

1402 (the pin files onto the engine) mentions the fold but not its CI
cost.

## Nick input

None.

## Scope

**In:**
- In `changes.yml`'s detect step: when every changed path is
  `assets-private.rev` or under `assets-private.d/`, resolve the
  effective private commit before and after (`.github/actions/private-assets/resolve.sh`
  on base and head) and compare their root trees. Equal trees make the
  push docs-only, as a pin-only bump to the same tree already is.
- A guard test in xtask's workflow tests (`workflow_guard` or `ci_rules`)
  that feeds a fold-shaped diff to the classifier.

**Out (do not do):**
- Changing `private-land.yml` or the fold itself.
- Skipping anything for a fold whose trees differ (that is a real
  content change and runs everything).

## Implementation steps

1. Read `changes.yml` around line 150 and `resolve.sh`.
2. Add the tree comparison for pin-only diffs (both files), falling back
   to "code" on any error (no token, a missing commit).
3. Add the guard test; run the gates.
4. After merge, check the next 3 `[pin] Land` runs and record their
   job-minutes in the Completion notes.

## Acceptance criteria

- [ ] A `[pin] Land` commit's CI run is docs-only: under 10 job-minutes in
      all workflows (3 runs listed in the notes).
- [ ] A pin change whose tree differs still runs the full set (the guard
      test shows both cases).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the classifier on a fold-shaped diff with equal and with
  different trees.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
