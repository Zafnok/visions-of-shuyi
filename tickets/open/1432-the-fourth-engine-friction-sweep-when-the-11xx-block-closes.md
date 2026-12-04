---
id: "1432"
title: "The fourth engine-friction sweep: measure the game's biggest jobs against what they should take, and file the fixes"
type: research
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1168", "1170", "1172", "1178", "1180", "1182", "1184", "1186", "1195"]
nick_input: none
completed:
---

# 1432 — The fourth engine-friction sweep

## Context

**Sweep trigger:** milestone `11xx`

The `engine-friction` skill's *Sweep* starts a sweep when a milestone of
`docs/ROADMAP.md` closes. 1174 scheduled this one for the `11xx` block
(the engine): it waits, `blocked_by` every other open `11xx` ticket, so
it is picked up when the block closes instead of when a session happens
to notice. `cargo xtask friction-check` fails once the block has no open
ticket left but this one and no sweep ticket names it; this file is the
one that names it. While it is open, the area trigger stays quiet (a
sweep covers the whole game). The `11xx` block is full, so this ticket
is in `14xx`.

The earlier sweeps were 1153 (the 15 largest screens, 2026-10-19),
0506's (the playtest area, 2026-10-22) and 1397 (the whole game, on
Nick's request, 2026-11-27). This one follows 1153's model, with the
whole-game slices of 1397 where they suit better (its section in
`docs/engine/friction.md`, *How this sweep ran*).

## Nick input

None.

## Scope

**In:**
- **Pick the candidates.** `cargo xtask code-lines --tree` (1172) lists
  the game's screens, skins, scenes and flows by production size. Take
  the 15 largest, plus:
  - the dialogue screen and its skin, the battle map scene and the map
    skins, the combat picture stage, the cinematics' shot kinds, the
    options screen (the reference pattern, the low end) and the Playdate
    front end, as 1153 did;
  - every row the last sweep (1397) filed that is not yet done when this
    starts (at writing: 1170, 1180, 1207, 1274, 1222, 1182 and
    1400–1420): measure what is left of each;
  - the log's rows after the last `(sweep)` row, by area
    (`cargo xtask friction-check` prints the count per area).
- **For each candidate:** name its job in one sentence; write the
  estimate as the skill's step 1 says, with a reference; measure; read
  the code for the signals (workarounds, copied engine code, the same
  boilerplate a third time). Do not refactor anything here.
- **Review every candidate at 3× or more, or with a signal,** with the
  `engine-friction` skill. Write a row in `docs/engine/friction.md` for
  every candidate, `(sweep)` after the ticket id, its Area and `—` for
  Net, including the ones under 2× (outcome "under 2×"), so the next
  sweep has a baseline; then a section for this sweep under *Sweeps*,
  the findings ranked by ratio × how many screens would shrink.
- **File the findings** (`engine-change` skill, *Ticket and follow-up*):
  engine tickets in one ticket-only engine PR, each with its generic
  shape and the leak test passed; a game ticket per engine ticket that
  deletes the workaround, blocked by it; game tickets for game-side
  structures. Group findings that share one engine fix. Mark the code
  each engine ticket replaces (`engine-change` §2, step 3). Check the
  engine's open tickets first: a finding one already holds gets a note.

**Out (do not do):**
- Any refactor or engine change (the filed tickets do them).
- Tickets for candidates under 3× with no signal.
- Putting any filed ticket on the Act 1 critical path (ADR-0063 §7).

## Implementation steps

1. List and measure the candidates; write a scratch table first.
2. Estimate each with a reference, then review the ones that trigger.
3. Write the log rows and the *Sweeps* section.
4. File the engine tickets in the engine repository, and the game
   tickets here.
5. Summarize in the Completion notes: the top five findings with ratio,
   outcome and ticket ids.

## Acceptance criteria

- [ ] `docs/engine/friction.md` has a `(sweep)` row for every candidate
      (15 largest plus the named ones), each with Area, estimate,
      measured, `—` for Net, ratio and outcome.
- [ ] Every candidate at 3× or more, or with a signal, has outcome 1, 2
      or 3 with a filed ticket, or outcome 4 with a reason.
- [ ] Every filed engine ticket passes the leak test, and every
      workaround-removal ticket here has its `engine#NNNN` in
      `blocked_by`.
- [ ] `cargo xtask friction-check` passes (the new `(sweep)` rows start
      the area count again).
- [ ] `cargo xtask ticket-lint` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (research: docs and tickets only).

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Two changes (REDUND-2). (1) The sweep checks the game's open tickets as well as the engine's for each finding (1429 puts this into engine-friction step 3): 1421, filed by #892, duplicated 1185, and #913 dropped 4 commits (323 lines) and merged `main` 3 times. (2) Start this sweep only once #892's "ready to delete now" list is worked: of the 26 tickets 1400–1425 the two sweeps of 11-28 filed, 4 are done.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
