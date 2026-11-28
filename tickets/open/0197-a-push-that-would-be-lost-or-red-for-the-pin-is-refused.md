---
id: "0197"
title: A push that would be lost on a merged branch, or red for want of the engine pin, is refused
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0197 — A push that would be lost on a merged branch, or red for want of the engine pin, is refused

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T2 and T5, bucket *Lost work and parallel sessions*; its siblings are the
amendments to 1358 and 0144).

- **Lost work.** #841 (ticket 1358, 331 lines) was stacked on #840 and
  merged into #840's branch two hours after #840 had merged, so it never
  reached `main` (commit 66b14b8d is not an ancestor of `main`). The same
  day commit 8b84697f was pushed to #823's branch 4 minutes after #823
  merged, and #830 had to file it again 4.3 hours later.
- **Red for want of the pin.** #828 kept pushing after its red was traced
  to engine#567, which wasn't at the pin yet: about 1,000 avoidable
  job-minutes. engine-change §7 already asks for a draft; nothing checks
  it. A build against the local engine checkout
  (`.cargo/engine-patch.toml`) can't pass CI either.

The pre-push hook (ticket 0145, #908) runs `cargo xtask gates --fast`
(`crates/xtask/src/gates.rs`), so the checks go there.

## Nick input

None.

## Scope

**In:**
- `gates --fast` refuses a push when the current branch's PR has merged
  (`gh pr view --json state,mergedAt,baseRefName`), and warns when its
  base isn't `main` and the base's PR has merged ("retarget to main").
- `gates --fast` refuses a push while `.cargo/engine-patch.toml` is
  active or `Cargo.lock` names the local engine checkout.
- Without `gh` or the network, both `gh` checks print one warning line and
  pass (the hook never needs the network to succeed).
- work-ticket's stacking sentence (about line 136) gains one clause:
  retarget the top PR to `main` when the bottom one merges.
- engine-change §7's "If you open it early, open it as a draft" becomes
  one line: once a red is traced to an engine fix not at the pin,
  `gh pr ready --undo` and push nothing until the pin PR merges.

**Out (do not do):**
- An ancestry test of merge commits: squash merges make every stacked PR
  fail it (5 of the 7 since #575 are fine).
- Re-landing #841: that is ticket 1358's job.
- A weekly listing of stacked PRs merged after their base. Add it only if
  a loss happens again after this ships.

## Implementation steps

1. In `crates/xtask/src/gates.rs`, add a `push_guard` step to the fast
   set, with the `gh` call behind a small trait so tests feed it answers.
2. Read `.cargo/engine-patch.toml` and `Cargo.lock` for the checkout path
   `cargo xtask engine` writes (`docs/engine/README.md`).
3. Edit the two skill sentences above; run
   `pwsh -File scripts/sync-agent-skills.ps1`.

Expected size: about 150 production lines and 120 of tests.

## Acceptance criteria

- [ ] A test feeds a merged PR and sees the push refused with a message
      naming the PR.
- [ ] A test feeds a stacked PR whose base merged and sees the warning.
- [ ] A test with an active engine patch sees the push refused.
- [ ] With no `gh`, the step warns and passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the guard's decisions in `crates/xtask/src/gates/tests.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
