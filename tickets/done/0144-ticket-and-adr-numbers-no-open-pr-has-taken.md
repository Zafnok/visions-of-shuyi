---
id: "0144"
title: Ticket and ADR numbers no open PR has taken
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 0144 — Ticket and ADR numbers no open PR has taken

## Context

`write-ticket` step 2 picks "the next unused number" from the local
`tickets/open` and `tickets/done`. Parallel sessions can't see each
other's open PRs, so they take the same number. The retro of 2026-11-08
counted four collisions in the game's last 60 PRs:

- **0759:** #532 and #533 filed the same flake under the same id, and
  CI failed on the duplicate.
- **1251, three ways:**
  - engine session's #567 held it in an open PR;
  - #568 took it from `main` and merged first;
  - pin PR #572 took 1252.
  
  #567 was redone as #578 with 1253, and the engine's references were
  rewritten.
- **ADR-0112:** #540's became 0113 in a merge commit, because ticket
  0523's PR took 0112 first.
- **Engine 3088/3089:** #536 and engine #247 renumbered them to
  3090/3091.

The engine has the same problem, at 13 renumber commits since
2026-10-22. Its twin is engine#2052.

## Nick input

None.

## Scope

**In:**
- `cargo xtask next-id ticket <block>` and `cargo xtask next-id adr`:
  the next number free on `origin/main` and in the added files of every
  open PR (`gh pr list --state open --json number,files`). With no `gh`
  access it warns that it read `main` only.
- A CI check that fails a PR adding a ticket id or ADR number another
  open PR also adds, naming the other PR. The PR opened later is the one
  that changes.
- `write-ticket` step 2 and `write-adr` use `next-id`. `work-ticket`
  re-reads the PR body for numbers after its last merge of `main`.

**Out (do not do):**
- The engine's version (engine#2052).

**Either order with 1423** (the engine's redundancy sweep of 2026-11-28): if 1423 is done, the engine's
`shuyi-process` already does this ticket's Rust part with the game's
config. Do only its skill and doc edits, or move it to `done/` as 1423
says. If not, port as planned, and 1423 deletes the port when the engine
ships its crate (engine#3448 and #3449, if Nick says yes).

## Implementation steps

1. Add `crates/xtask/src/ids.rs` reading `git ls-tree origin/main` and
   the open PRs' files.
2. Add the open-PR collision check to the tickets job, after
   `ticket-lint`.
3. Update the skills, then run `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [x] `cargo xtask next-id ticket 01` skips an id an open PR adds.
- [x] `cargo xtask next-id adr` skips an ADR number an open PR adds.
- [x] A PR adding a ticket id that another open PR adds fails, naming
      that PR.
- [ ] All gates in the `run-gates` skill pass. Not all locally: fmt,
      typos, ticket-lint, check-mentions, the skill loaders, the tickets'
      checks, deny, machete, clippy and the xtask tests pass; the
      workspace tests of `trpg-tools` and `trpg-ui` failed on the game
      content this worktree lacks (private content not checked out), and
      the later gates were left to CI, since only `xtask` changed.

## Tests required

- Unit: next-number logic over lists with gaps and open-PR names; the
  collision check over two fixture lists.

## Amended by the 2026-11-28 retro

From the [retro of PRs #736–#844](../../docs/research/retro-2026-11-28-prs-736-844.md).

Evidence from the window: 1286 (#749 and #742, repaired by #752), 0534 (#793 and #797, renumbering commit e90d1f42), 1356 (#838 and #839, merged 59 s apart, repaired by #840; #840's stack then lost #841, see 1358 and 0197), and 1306/1307, dodged by hand. Two more requirements: (1) the check reruns when a PR merges, or runs on the merge; (2) it warns when a PR edits `tickets/open/NNNN` while another open PR is working NNNN (#751 rescoped 0257 under #748: 5 merges of `main`, 38 runs, open 14.5 h). Retro and sweep sessions hold such edits until that PR merges.

## Completion notes

Done 2026-11-29. 1423 is still open, so the Rust part is ported as
planned (1423 deletes it when the engine ships its crate).

- **0131 had already built `ticket-next`**, so this ticket added what was
  left. `cargo xtask next-id ticket <block>` is `ticket-next` (kept as an
  alias) and now also counts the numbers on `origin/main` (`git ls-tree`);
  `cargo xtask next-id adr` does the same for `docs/adr/`.
- **`cargo xtask id-check`** (`crates/xtask/src/ids.rs`), a step of CI's
  `tickets` job right after the ticket lint. On a PR (`--main HEAD^1 --pr
  N`) it fails when the PR adds a ticket id or ADR number that an open PR
  opened earlier also adds, or that `main` holds under another file, and
  the message names the other PR. A number belongs to the earliest open PR
  that takes it. A file at the same path is the same file (a stacked PR
  that holds its base's ticket), never a collision.
- **Retro amendment (1), rerun on merge:** on a push to `main` the step
  runs over every open PR (`--main HEAD`) and posts each verdict as the
  commit status `ids` on the PR's head. So a PR whose number a merge just
  took turns red without a push of its own. Its own PR run posts the same
  status, which clears an old red. The job now has `pull-requests: read` and
  `statuses: write`. When a token can't post (a fork's or Dependabot's
  read-only token) it warns instead.
- **Retro amendment (2), edits under another PR:** the step warns
  (`::warning::`) when the PR edits `tickets/open/NNNN-*` while another open
  PR is working NNNN: either that PR's branch is `tNNNN-…`, or it deletes
  `open/NNNN` or renames the ticket into `done/`. The `retro` skill now
  says to hold such amendments until that PR merges.
- **What a PR "takes":** a file it adds, unless it deletes the same number
  (an archive); and a file it renames to a number `main` doesn't hold (a
  renumbering, like #405's 0855 → 0856). An archive's rename keeps its
  number, so it takes nothing.
- **Skills:** `write-ticket` step 2 and `write-adr` step 1 use `next-id`.
  `work-ticket` §6 names the CI check, and after the last merge of `main`
  re-reads the PR body for numbers that changed. `retro` holds amendments,
  as above. The §6 bullet from 0131 is replaced, not added to.

Deviations:

- `gh` unreachable in CI: `id-check` warns and passes rather than fail
  the PR on a network blip. The ticket lint on the merge commit still
  catches a collision with `main`.
- `gh pr list` returns at most 100 files per PR and 100 PRs. A bigger PR's
  101st file goes unchecked.
- The `ids` status isn't a required check (branch protection is the
  owner's setting); it shows red on the PR beside `ci-result`.

Friction: 2.0× (estimate 230, measured 459), accepted: the extra is the
two retro amendments (the status on a push to `main`, the edit warning)
and the rename and same-path rules, which the estimate left out. No engine
signal. A row in `docs/engine/friction.md`.

Nothing for the playtest: tooling only, nothing a player sees changes.
