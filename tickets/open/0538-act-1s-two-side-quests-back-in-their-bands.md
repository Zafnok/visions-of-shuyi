---
id: "0538"
title: "Act 1's two side quests back in their bands"
type: tuning
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0528"]
blocks: ["1064"]
nick_input: none
completed:
---

# 0538 — Act 1's two side quests back in their bands

## Context

Ticket 1072 built Act 1's two side quests, *The Company Ledger*
(`side_company_ledger`) and *Letters Home* (`side_letters_home`), and
autobalanced them. Neither ended inside every band: the Ledger's
Hardcore was one point under (Casual / Normal / Hardcore 46 / 51 / 49),
and Letters Home's Casual and Normal pulled opposite ways (76 too easy,
43 too hard; 1072's Completion notes). Since then the Ledger's Normal
has fallen far: `main`'s CI run 46811154181 (2026-12-02, seeds 1–100)
gives

| Battle | Casual | Normal | Hardcore | Bands |
| --- | --- | --- | --- | --- |
| side_company_ledger | 50 | 6 ✗ | 50 | 30–55 / 50–75 / 50–75 |
| side_letters_home | 71 ⚠ | 39 ✗ | 61 | 30–55 / 50–75 / 50–75 |

0528 (enemies on open ground close in) found this while it re-ran every
battle it changed. It did not retune them: they were out of their bands
before it, and their bot runs take hours (Nick, 2026-12-02, on the run
time; ticket 0537 is about making them cheaper). 0528's PR has their
numbers with its rule (CI's `play (side_company_ledger …)` and
`play (side_letters_home)` jobs): start from those, not the table above.

Each side quest fields the reference army of its `bots_army` line
(`docs/playtesting.md`, *The army*; the Ledger `(chapter: "ch04", level:
10)`, Letters Home `(chapter: "ch06", level: 12)`), so no other battle's
recording moves them, and tuning them moves no other battle.

## Nick input

None. Verified by the bots' bands; what is left to judge by playing goes
on the Act 1 playtest's checklist (1064), under `### For the Act 1
playtest (1064)` in the Completion notes.

## Scope

**In:**
- Find why the Ledger's Normal fails (the `try` lines of `cargo run
  --release -q -p xtask -- playtest side_company_ledger --bot normal`:
  who falls, on which turn, to whom; the items used), as 0529 did for
  Chapter 5. A bot fault is fixed in the bots (with a test in
  `crates/bots`), never by changing the bands.
- Bring both side quests inside their bands on seeds 1–100 and 101–200
  by the battles' own numbers: `cargo shuyi autobalance --stage <id>`,
  or by hand (levels, placements, `ai`: `Hold` keeps a unit in place
  wherever it stands, ticket 0528).
- Record their replay fixtures again if the change breaks them
  (`side_quests::record_letters_home`,
  `side_quests::record_the_company_ledger`).
- The numbers in `docs/playtesting.md`.

**Out (do not do):**
- The bands or the success rules (`targets.ron`).
- The player's units, classes or the reference army (`bots_army`).
- The story battles and their guards (0876).
- How fast the bots run (0537).

## Implementation steps

1. Read 1072's Completion notes (its autobalance passes), 0528's (the
   `Guard` rule and `Hold`) and `docs/playtesting.md` (*Reading the
   report*, *Autobalancing*).
2. Run both battles with `--bot all --threads 16`, seeds 1 and 101, and
   read the failing tries.
3. Fix a bot fault if there is one; then tune the Ledger, then Letters
   Home. Screen a change with one bot and fewer tries first (`--bot
   normal --runs 50`), and run all three bots on both seed ranges only
   for the change you keep.
4. Record the fixtures again if needed; run
   `cargo test -p trpg-ui --test it --no-fail-fast -- side_quests`.

## Acceptance criteria

- [ ] `side_company_ledger` and `side_letters_home` show no ✗ or ⚠ on
      seeds 1–100 and 101–200, or the Completion notes say which lever was
      tried and why it stops short.
- [ ] `side_quests` tests pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a test in `crates/bots` for a bot fault, if one is fixed.
- Integration: the `side_quests` replay tests; the bots' runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
