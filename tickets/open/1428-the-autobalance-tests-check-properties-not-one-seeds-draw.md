---
id: "1428"
title: The autobalance tests check properties, not one seed's draw
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1428 — The autobalance tests check properties, not one seed's draw

## Context

From the retro of PRs #736–#844
([`docs/research/retro-2026-11-28-prs-736-844.md`](../../docs/research/retro-2026-11-28-prs-736-844.md),
T6, bucket *Tests*; its siblings are 0199 and 1429).

`crates/tools/src/game_tools/balance/tests.rs:61–70` and `:85`
(`changes.len() == 1`) and `crates/tools/tests/cli.rs:83–99` ("every
unnamed enemy -5 levels") pin what seed 51 happens to find. #814 moved
both from seed 1 to 51; `tickets/done/1346` lines 96–106 record that only
2 of the 5 seeds tried pass the assertion (seed 1 sticks at −8, seeds 21
and 61 land on −4 plus one more change). #814 went 1.8× over its estimate
partly on this seed search, and the next change to bot seeding, persona AI
or the test pack breaks both tests for no behavior reason.

## Nick input

None.

## Scope

**In:**
- The unit tests assert properties: the search ends with every bot in
  its band, the written file loads, the same seed gives the same changes,
  and the changes touch only the allowed settings.
- The CLI test checks the exit code and the report's header only.
- Drop the exact "-5 levels" and `changes.len() == 1` checks.

**Out (do not do):**
- Changing the search itself or the bands.

## Implementation steps

1. Rewrite the two tests above; run them with seeds 1, 21, 31, 51 and 61
   locally to show the properties hold for each that converges.

Expected size: about 80 test lines changed.

## Acceptance criteria

- [ ] No test names a level count or a change count.
- [ ] The properties hold for every seed of the five that finds its bands
      (listed in the Completion notes).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and integration: the rewritten tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*
