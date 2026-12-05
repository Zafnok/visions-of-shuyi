---
id: "1467"
title: Open tickets stop naming the old repository owner, and ticket-lint refuses it
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 1467 — Open tickets stop naming the old repository owner, and ticket-lint refuses it

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
reader 4's F3, bucket *Backlog and process*; its sibling is the 0181
amendment).

The repositories moved to the `ibasho-corp` organization. #948 renamed
37 files, but it kept history as it was and counted open tickets as
history. On `origin/main` on 2026-12-04, 40 files in `tickets/open` hold 42
matches of `Zafnok/visions-of-shuyi…` or `Zafnok/shuyi-engine`. For
example, 0185 names `repos/Zafnok/shuyi-engine/` API paths, and 0773 runs
`gh pr view -R Zafnok/visions-of-shu…`. HTTPS and the API follow the
transfer's redirect, but SSH doesn't, which is what broke #948's own CI
(2 failed attempts). An agent that copies a command from a ticket gets
the old name.

## Nick input

None.

## Scope

**In:**
- Replace the old owner with `ibasho-corp` in `tickets/open/` (the
  repository names are unchanged).
- `cargo xtask ticket-lint` errors on `Zafnok/visions-of-shuyi` or
  `Zafnok/shuyi-engine` in an open ticket or a file under
  `.claude/skills/` (both are instructions agents run). `tickets/done/`
  and `docs/research/` stay as written: they are history.

**Out (do not do):**
- Editing done tickets, ADRs or reports.

## Implementation steps

1. `grep -rlE 'Zafnok/(visions-of-shuyi|shuyi-engine)' tickets/open .claude/skills`
   and replace in place (LF line endings).
2. Add the lint case in `crates/xtask/src/tickets.rs` beside the
   bare-mention check, with a test.
3. Run `cargo xtask ticket-lint` and the gates.

## Acceptance criteria

- [x] The grep above finds nothing (this ticket is in `tickets/done/` by
      then, so its own quotes don't count).
- [x] A test shows ticket-lint refusing an open ticket with the old owner
      and accepting a done one.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint case.

## Completion notes

- Replaced the old owner with `ibasho-corp` in 40 open tickets (42
  matches; repository names unchanged). No file under `.claude/skills/`
  named it.
- `cargo xtask ticket-lint` now errors on `Zafnok/visions-of-shuyi` or
  `Zafnok/shuyi-engine` in an open ticket's text (beside the bare-mention
  check) and in any file under `.claude/skills/` (`check_skills_old_owner`,
  a missing folder is fine). Done tickets and `docs/` are not checked.
- Tests: an open ticket with the old owner is refused, a done one is
  accepted, a skill file with it is refused with its path.
- No deviations, no follow-up tickets.
