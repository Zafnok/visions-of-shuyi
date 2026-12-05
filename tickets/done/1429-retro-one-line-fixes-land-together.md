---
id: "1429"
title: The retros' one-line process fixes land together, with no net growth of the skills
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 1429 — The retros' one-line process fixes land together, with no net growth of the skills

## Context

This ticket was filed by the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T9) as one work-ticket step. The retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
bucket *One-line process fixes, landed together*) widened it. Its
siblings there are 1464–1469 and the amendments of 0155, 0182 and 1432.

That second retro found the cause: one-line fixes asked for "now" were
parked as amendments inside larger tickets nobody worked (0182, 0155,
0535). Every one slipped a full window. This ticket gathers the one-liners
of both retros so one small PR lands them.

1. **Exit paths** (the 11-28 retro's T9). #786 (1308) fixed the music at
   a scene's end; #787 (1309) then fixed it after Cancel, 3.2 h later,
   after Nick re-checked.
2. **The next ticket without a name** (12-04 PRIO-1). Chapters 6–8's
   battles (0852–0854) were ready and idle for a third window. The
   11-28 retro's interim line sits unapplied at `tickets/open/0182:215`.
3. **Measurable layout gets a test** (12-04 CHURN-1 and T1). §5b sends
   any "look" to the playtest, so a plate cut by the screen (1380's notes)
   and a crop picked for one box size (0469) went there. Nick found them,
   and #981 and #982 fixed them: 3,357 changed lines.
4. **Wait for every Mutants shard** (12-04 CI-4 and T3).
   `cancel-in-progress` drops the remaining shards' results when a fix is
   pushed early (#859: 5 rounds over about 4 h; #956: 3 where 2 would do).
5. **Sweeps check the game's open tickets** (12-04 REDUND-2). 1421
   duplicated 1185 and dropped 4 commits (323 lines). engine-friction step
   3 checks only the engine's tickets.
6. **The weekly Mutants schedule goes** (0155, asked by the 11-17 and
   11-28 retros). It is the 10th scheduled run with no result.
7. **The retro tracks what it carried** (12-04 PRIO-2). It reports each
   carried-over item with its age, and never parks a one-line fix as an
   amendment.

## Nick input

None.

## Scope

**In** (each a sentence in an existing paragraph, not a new paragraph):
- `.claude/skills/work-ticket/SKILL.md`
  - §1: without a named ticket, take the oldest ready ticket with
    `blocks: ["1064"]` and `nick_input: none` (the oldest by when it
    became ready). This replaces "Prefer the lowest number on the Act 1
    critical path…", until 0182's `next-tickets` replaces it.
  - §4: a change that decides when something starts or stops (a sound, a
    hint, a highlight, a mode) lists each way the state is left (it ends,
    Cancel, pause, mode change, covered by a screen, the trigger ending in
    the same frame), and gives each a Harness test or a line in the PR
    saying why not.
  - §5b: narrow "a look" in the playtest bullet. A layout fact that can
    be measured gets a test before the PR: whole on screen, no overlap,
    the subject inside its crop at every box size the data is used in.
    A new framed screen runs #982's `frames::guard_tests` check. Only
    taste goes to 1064.
- `.claude/skills/run-gates/SKILL.md`, the mutants paragraph (about line
  170): "push tests for misses only after `mutants (diff)` has reported
  every shard, fixing every MISSED line in one push". Merge this into the
  existing "nobody pushes again while a MISSED line…" sentence.
- `.claude/skills/engine-friction/SKILL.md` step 3: change "check the
  engine's open tickets first" to the engine's **and the game's** open
  tickets (grep `tickets/open` for each symbol or file a finding names;
  amend the ticket or write "either order with NNNN").
- `.claude/skills/retro/SKILL.md` §5:
  - "Check the previous retro's tickets" also counts its amendments done
    and lists each carried-over item with its age in windows.
  - "Covered → amend" says that a one-line skill or workflow fix is never
    parked inside a larger ticket: it goes in a small ticket of its own.
- `.github/workflows/mutants.yml`: delete the `schedule:` lines (8–9).
  0155 keeps the sharded weekly run.

**Out (do not do):**
- 0182's `next-tickets`, 0155's sharded weekly run, 1466's iterate cache.
- Any new paragraph or section in a skill.

## Implementation steps

1. Record `wc -l` of the four `SKILL.md` files.
2. Make the edits above. For each rule in, shorten or replace a sentence
   in the same paragraph (the retro's *A rule out for each rule in*
   table).
3. `pwsh -File scripts/sync-agent-skills.ps1`; run the gates.

## Acceptance criteria

- [x] The four skills' total `wc -l` is no higher than before (both
      numbers in the notes).
- [x] `grep -n "oldest ready" .claude/skills/work-ticket/SKILL.md` finds
      the §1 line.
- [x] `grep -n "schedule:" .github/workflows/mutants.yml` finds nothing.
- [x] `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (skill and workflow text). `workflow_guard.rs`
  must still pass without the schedule. If it tests the schedule, update
  that test.

## Completion notes

Done in one PR, each rule in a sentence of an existing paragraph:

- `work-ticket` §1: the oldest ready ticket with `blocks: ["1064"]` and
  `nick_input: none` replaces "the lowest number on the Act 1 critical
  path", until 0182's `next-tickets`. §4: a change that decides when
  something starts or stops gives each way out a Harness test or a PR
  line (merged into the pr-size and acceptance paragraph). §5b: only
  taste goes to 1064; a measurable layout fact gets a test, and a new
  framed screen runs `frames::guard_tests`.
- `run-gates`: push tests for misses only after `mutants (diff)` reports
  every shard, all `MISSED` lines in one push (merged into the 0199
  sentence).
- `engine-friction` step 3: check the engine's and the game's open
  tickets.
- `retro` §5: the previous retro's amendments are counted too, with each
  carried-over item's age; a one-line fix gets a small ticket of its own.
- `mutants.yml`: the `schedule:` trigger is gone; the weekly jobs'
  condition is now `workflow_dispatch` alone. A dated line in 0155's
  Context says it puts the schedule back. ADR-0014's gate table still
  says "weekly"; 0155 restores that, so it was left.

The four skills' total `wc -l`: 1,088 before, 1,088 after (374, 186, 359,
169 each, unchanged). Lines out to pay for the rules in: the §1 candidate
list folded into one sentence, the §5b "Sign-off" bullet to one line, the
retro's #751 example and "so the backlog stays clean".

`workflow_guard` has no rule about the schedule; nothing to update.

Nothing for the playtest: process text only.
