---
id: "1398"
title: Decide which chapters' ambience and drifting effects the Act 1 playtest waits for
type: design-decision
milestone: M7 Chapter 1 & game flow
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1398 — Decide which chapters' ambience and drifting effects the Act 1 playtest waits for

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T3, bucket *Act 1 path and Nick's questions*; its siblings are the
amendments to 0182, 0184 and 0147).

241 tickets now say they block the Act 1 playtest (1064): 100 open, 141
done. About 50 joined in the window. Among the open ones are 28
per-chapter ambience and drifting-effect tickets for Chapters 2–8:

- ambience decisions 1325–1331 and builds 1336–1342;
- drifting-effect decisions 1363–1369 and builds 1371–1377.

That is 14 questions for Nick and 14 builds, while Chapters 6–8's battles
(0852–0854) aren't built yet. Chapter 1's own (1324, 1335, 1362, 1370)
are not in question.

## Nick input

**Decision**, through the `ask-nick` skill, bundled with 0184's first
session. In design terms: before you play Act 1 end to end, should every
chapter already have its own background sounds and drifting effects, or is
Chapter 1's enough, with the rest added after you've played? Show him the
counts above and options from real games (for example, games whose early
builds carried final audio only in the first area). Never decide it here.

## Scope

**In:**
- Ask the question; record the answer in `docs/design/`.
- If the answer is "Chapter 1's is enough": remove `blocks: ["1064"]`
  from 1325–1331, 1336–1342, 1363–1369 and 1371–1377, and update
  `docs/ROADMAP.md`'s critical path.
- Either way, add one line to `tickets/README.md`: a polish ticket for a
  chapter joins 1064's chain only once that chapter's battle exists; and a
  `cargo xtask ticket-lint` warning (not an error) on one that doesn't.

**Out (do not do):**
- Answering for Nick, or building any ambience or effect.

## Implementation steps

1. Run `ask-nick` with the question above.
2. Edit the tickets' frontmatter and the ROADMAP per the answer.
3. Add the README line and the lint warning in `crates/xtask`.

## Acceptance criteria

- [ ] Nick's answer is in `docs/design/` with the date.
- [ ] The 28 tickets' `blocks` lines match it.
- [ ] `cargo xtask ticket-lint` warns on a stand-in polish ticket for a
      chapter with no battle.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint warning in xtask's ticket-lint tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
