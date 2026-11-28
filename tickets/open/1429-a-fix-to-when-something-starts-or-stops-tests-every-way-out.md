---
id: "1429"
title: A fix to when something starts or stops tests every way out of that state
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1429 — A fix to when something starts or stops tests every way out of that state

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T9, bucket *Tests*; its siblings are 0199 and 1428).

#786 (1308) fixed the music at the end of a scene; Nick then heard it keep
playing after Cancel, and #787 (1309) fixed that 3.2 hours later,
extending the test to Cancel, resume, replay and end (191 lines, 2 Story
kit deploys, 2 extra checks by Nick). #777 (1305, the selected unit) then
#784 (1307, +359/−35, the unit under the cursor) is a likely second case.

## Nick input

None.

## Scope

**In:**
- One step in work-ticket's verification: when a change decides when
  something starts or stops (a sound, a hint, a highlight, a mode), list
  each way the state is left (it ends, Cancel, pause, mode change, covered
  by a screen, the trigger ending in the same frame) and give each a
  Harness test or a line in the PR saying why not.
- If the engine's `shuyi-test` skill has a checklist, propose the line
  there instead (as an engine ticket through `engine-change`) and keep
  the game's line to a pointer.

**Out (do not do):**
- New test tooling.

## Implementation steps

1. Edit `.claude/skills/work-ticket/SKILL.md`'s verification step; run
   `pwsh -File scripts/sync-agent-skills.ps1`.
2. A rule out for the rule in: shorten one sentence of the same step.

## Acceptance criteria

- [ ] work-ticket's verification step names the exits list.
- [ ] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (skill text only).

## Completion notes

*(Filled in by the session that completes the ticket.)*
