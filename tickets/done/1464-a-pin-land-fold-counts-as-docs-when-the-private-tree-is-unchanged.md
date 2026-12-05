---
id: "1464"
title: A pin Land fold counts as docs when the private tree is unchanged
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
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
- [x] A pin change whose tree differs still runs the full set (the guard
      test shows both cases).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the classifier on a fold-shaped diff with equal and with
  different trees.

## Completion notes

- **What changed.** The tree comparison moved out of `changes.yml` into
  `.github/actions/private-assets/same-tree.sh <game> <base> <head>
  <private>`: it reads `assets-private.rev` and the pin files at both
  commits, resolves each side's effective pin with `resolve.sh` (pin files
  in file-name order, as the private-assets action does) and compares the
  root trees. With no pin files on either side it keeps the old cheap fetch
  (commit objects only, `--filter=tree:0`); otherwise it fetches the
  commits' history without file contents (`--filter=blob:none`) and merges
  in a sparse checkout of no files, so only a merge's own files are
  fetched. `changes.yml` now calls it whenever every non-docs path is
  `assets-private.rev` or under `assets-private.d/` (was: exactly
  `assets-private.rev`), and still counts any error, or no key, as code.
  ADR-0014's pin bullet and the note in `gates.rs` say so.
- **The test** is in `crates/xtask/src/gates/tests.rs` (`pin_fold`), next
  to the classifier's other tests, rather than `workflow_guard` or
  `ci_rules`: it runs `changes.yml`'s whole `classify` step with bash on
  scratch repositories (a private one with a base, a branch and the
  merge-commit landing private-land.yml makes; a game one with a merged pin
  file then the fold) and checks `code=false` for the fold and `code=true`
  for a fold to a main that holds more. It also checks the trees were
  really compared (the step's `Effective pin` line), not skipped by an
  error. To run it without GitHub, the step takes `PRIVATE_REPO_URL`, a
  local private repository, which CI never sets.
- **With 1468's tileset pack** (merged meanwhile): when private-land.yml
  packs a changed tileset onto the private main before folding, the fold's
  tree differs from the effective pin's, so that fold (and a `[pin] Pack
  the tileset` one) still runs everything: a real content change. A fold
  whose pack is unchanged is docs.
- **Not yet checked:** the first acceptance criterion (three `[pin] Land`
  runs under 10 job-minutes) can only be read after this merges, on the
  next folds; it is left unticked here.
- The classifier's mirror in xtask (`gates.rs`) reads every `<name>=false`
  line as an output, so the new flag takes `yes`/`no`.
- Engine friction: estimate 70 production lines; measured about 120 (80
  in `same-tree.sh`, the rest `changes.yml`; 1 Rust line), 1.7×, under 2×.
- `assets_pin.rs` is marked for engine#3445: its `bash()` became
  `pub(crate)` for the test, noted with `same-tree.sh` in 1402's Context.

### For the Act 1 playtest (1064)

Nothing for the playtest: CI only, nothing a player sees.
