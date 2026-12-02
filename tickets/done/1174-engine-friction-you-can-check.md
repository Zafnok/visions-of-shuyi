---
id: "1174"
title: "Engine friction you can check: an area column, a trigger check in the gates, and net lines for refactors"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 1174 — Engine friction you can check

## Context

ADR-0092 and the `engine-friction` skill turn engine friction into work
in two ways: a review on a ticket (at 3× or more, or on a signal) and a
**sweep** of the whole game (1153 was the first). A sweep starts when

1. a milestone in `docs/ROADMAP.md` closes (the last open ticket of its
   block moves to `tickets/done/`), or
2. `docs/engine/friction.md` has three rows on the same engine area,
   since the last sweep, with outcome "accept" or a ratio from 2× to 3×.

"The session that sees the trigger" writes the next sweep ticket. Nick
asked on 2026-10-20 whether there was a long-term plan for this. There
isn't one yet, and three gaps make the rule depend on luck:

- **The three-rows trigger can't be checked.** The log has no area
  column. The area is a judgment made when the row is written, and
  nothing counts rows per area since the last sweep. The rows since 1153
  (1159 screen stack 2.1× accept, 1160 list cursor 2.7× accept, 1161
  game-side 3.1×, 1162 menu 10.4×, 1163 question 5.1×, 1165 drawing
  3.9×, 1167 grid skin 5.2×) touch different areas, so no sweep
  triggered. If they had touched the same area, nobody would have
  noticed.
- **The milestone trigger relies on a session noticing.** The `11xx`
  block closes after the remaining carve tickets (1166, 1168–1173 and
  this one), and nothing schedules the second sweep for that moment.
- **Refactors log false overruns.** `cargo xtask code-lines` counts a
  changed line as one removed and one added, and the ratio uses the
  *added* column. 1160, 1161, 1162, 1163, 1165 and 1167 were refactors
  whose production lines **fell**, yet four of them measured 3.1× to
  10.4× and needed "accept" reviews. Their notes repeat the same lesson
  ("count the lines a move rewrites") without changing the rule. Once
  the area trigger is counted, this noise would start sweeps.

This ticket closes all three: an `Area` and a `Net` column in the log,
a `cargo xtask friction-check` in the gates that fails when a sweep is
due and none is filed, a net column in `code-lines` with a refactor
rule, and the second sweep written now as a ticket that waits for the
`11xx` block.

The game/engine boundary audit of 2026-11-03 (finding records#5) read
the rows by engine crate and found two groups that met the log's own
"three accept rows" rule with no review logged: `shuyi_ui` widgets and
drawing (1160, 1162, 1163, 1165) and `shuyi_assets` loading (1169,
1176, 0509). Under this ticket's finer areas and its refactor rule
neither would fire (each of those rows but 0509 has a negative net),
but nobody judged their leftovers, so step 7 runs that one short review
per group here, once the columns exist.

2026-11-17 friction sweep ([report](../../docs/research/friction-2026-11-17.md), *Processes that slow us
down*): this ticket's check folds into 0181. `friction-check` (a sweep is
due and none is filed) runs inside 0181's `cargo xtask check-pr`, in one
CI job with the checks of 0151, 1257 and 1239, not as a command of its
own. What stays here: the `Area` and `Net` columns and their backfill,
`code-lines`' net column, the refactor rule, the ADR-0092 amendment, the
second sweep ticket and step 7's reviews; with the `Area` column, add the
area count to `check-pr`. Either order with 0181: if this is worked
first, write the check as the function 0181's command will call.

## Nick input

None.

## Scope

**In:**
- `docs/engine/friction.md`: an `Area` column and a `Net` column,
  a fixed list of areas, every existing row backfilled (step 1).
- `cargo xtask code-lines`: a `net` column (added − removed) per crate
  and in the totals (step 2).
- The refactor rule in the `engine-friction` skill (step 3).
- `cargo xtask friction-check` (new `crates/xtask/src/friction_check.rs`),
  run by the `run-gates` skill and CI beside ticket-lint (step 4); since
  the 2026-11-17 line, a function 0181's `check-pr` calls in its CI job
  (whichever lands second wires it).
- A short amendment to ADR-0092 saying why this gate is allowed when a
  gate on the ratio is not (step 5).
- The second sweep ticket, written now and blocked by the rest of the
  `11xx` block, plus its line in `docs/ROADMAP.md` (step 6).
- One short review of each group the 2026-11-03 audit flagged, logged
  as two rows (step 7).

**Out (do not do):**
- A gate on any ratio, estimate or line count (ADR-0092 rejects one;
  `friction-check` reads the log's outcomes and the ticket folders, not
  the diff).
- `code-lines --tree` (ticket 1172). Either order works: both edit
  `crates/xtask/src/code_lines.rs`, and whichever lands second rebases
  over the other. If 1172 is done first, its tree mode has no diff and
  gets no net column.
- Running a sweep. The sweep ticket written in step 6 runs it.
- The leftovers other tickets already hold, which step 7 only reads as
  held: 1185 (the four yes/no prompts, the battle and class change's
  shared dialog painter, `Pen::cut` and the inline cuts), 1186 and
  engine#2233 (`bundle::parsed`), 1220 and engine#2244 (0509's RON
  scanner), and 0068 (whether a PC name is cut with `…`).
- Changing what counts as a production line.

## Implementation steps

Expected size: about 250 production lines (`friction_check.rs` about
200: a Markdown table reader, two checks and the messages; `code_lines.rs`
about 15; `main.rs` about 10), plus tests and docs. A refactor rule
applies to none of it: it is new code.

### 1. The `Area` and `Net` columns

In `docs/engine/friction.md`:

1. Add a short section **Areas** above the table with the fixed list.
   One row's area is the engine module its job leaned on, or `game` when
   the work was game-side only, or `tooling` for the repository's tools:

   | Area | What it covers |
   | ---- | -------------- |
   | `screen stack` | screens, push and pop, results, `covered`/`uncovered` |
   | `list cursor` | the list cursor and scroll windows |
   | `menu` | menus and menu items |
   | `question` | the question widget |
   | `text box` | the dialogue text box, paging, typed text |
   | `drawing` | panels, meters, centred and cut text, `px_rect` |
   | `grid skin` | the tactics kit's grid scene and skins |
   | `options` | the options screen and its rows |
   | `screens` | the engine's ready-made screens (options, key bindings, profiles, name entry) |
   | `bundle` | the asset bundle, loaders, formats, word wrap in assets |
   | `cinematic` | the cinematic timeline and shots |
   | `frame time` | frame time, clocks, skippable timers |
   | `platform` | the platform shell and backends (desktop, web, Playdate) |
   | `audio` | the audio player |
   | `game` | game-side work with no engine area |
   | `tooling` | xtask, `shuyi-cli`, the gates |

   A new area is added to this list in the PR that first needs it,
   never invented in a row.
2. Add `Area` after `The job` and `Net` after `Measured`. A row may name
   several areas separated by `;`, like the Outcome cell; each counts.
   `Net` is game production lines added − removed from
   `cargo xtask code-lines` (`+67`, `−151`), or `—` for a sweep row
   (a sweep measures the tree, not a diff).
3. Backfill every row. Use this table; check the net numbers against
   each row's own note (or by running `cargo xtask code-lines --base
   <the PR's merge base>` on the merged PR's commits) and fix any that
   disagree:

   | Row | Area | Net |
   | --- | ---- | --- |
   | 1151 | `tooling` | +312 (check: it may have removed a few) |
   | 1153 battle `mod.rs` | `screen stack` | — |
   | 1153 cinematics | `cinematic; bundle` | — |
   | 1153 `map_view*` | `grid skin` | — |
   | 1153 `mode.rs` | `menu; game` | — |
   | 1153 dialogue | `list cursor; text box` | — |
   | 1153 preparations | `list cursor; question` | — |
   | 1153 profile | `screens` | — |
   | 1153 class change | `list cursor; question` | — |
   | 1153 progress | `frame time` | — |
   | 1153 save | `list cursor; question; screen stack` | — |
   | 1153 battle glyph and view | `drawing` | — |
   | 1153 title | `screen stack; audio` | — |
   | 1153 `flow.rs` | `screen stack; game` | — |
   | 1153 info | `drawing` | — |
   | 1153 options | `options` | — |
   | 1153 stage | `drawing` | — |
   | 1153 Playdate | `platform; audio` | — |
   | 1160 | `list cursor` | −48 |
   | 1158 | `screen stack` | −96 |
   | 1159 | `screen stack` | +67 |
   | 1161 | `game` | −151 |
   | 1162 | `menu` | −68 |
   | 1163 | `question` | −24 |
   | 1165 | `drawing` | −6 |
   | 1167 | `grid skin` | −196 |
   | 1169 | `bundle` | −111 |
   | 1173 | `bundle` | +70 (208 added, 138 removed) |
   | 1171 | `game` | −7 |
   | 1176 | `bundle` | −5 (9 added, 14 removed) |
   | 0509 | `bundle` | check: most of its 652 added lines are new |
   | 0510 | `bundle` | from its row's note |

   Either order with 1220, which adds the 0510 row: if 1220 is done,
   backfill its row like the rest; if not, leave it out here, and 1220
   writes it with both columns.

   Rows added by tickets merged after this one was written get filled the
   same way.
4. Change the opening paragraph: the three-rows trigger is checked by
   `cargo xtask friction-check`, which counts the rows after the last
   `(sweep)` row.

### 2. `code-lines` prints net

In `crates/xtask/src/code_lines.rs`, `table` gets a third column `net`
(`added as isize − removed as isize`, printed with its sign: `+67`,
`−151` written as `-151` in ASCII, `0`), on every crate row and both
totals. Update `the_table_has_a_row_per_crate_and_totals` and add a
case where removed is larger than added. The doc comment of `run` and
the skill's step 2 name the column.

### 3. The refactor rule

In `.claude/skills/engine-friction/SKILL.md`, step 2 *Measure*:

- The measure stays the **added** column of `total (game)`, and the
  ratio stays added ÷ estimate.
- **New rule: when `net` of `total (game)` is zero or negative, the
  ratio triggers nothing.** The change made the game smaller, so the
  extra added lines are rewritten lines, not glue. The PR line says
  "Engine friction: estimate N, measured M, net −K: a refactor, no
  ratio", and no log row is written unless a signal (step 3) fired;
  a signal still triggers the review at any net.
- Why this rule and not "estimate the changed lines": the 1161, 1162,
  1163, 1165 and 1167 notes each said to estimate the rewritten lines
  and the next estimate still missed. A rule the tool decides beats a
  habit. Applied to the log, it would have skipped 1160, 1161, 1162,
  1163, 1165 and 1167 and kept 1159 (+67), the one that grew.
- The ratio table gets a first line: "net ≤ 0 | nothing on the ratio;
  signals still apply".

Also in the skill:

- **Step 7** (the log row): the row has `Area` (from the list in
  `docs/engine/friction.md`, `;` for several) and `Net`; the example row
  shows both.
- **Step 3**, the fourth signal: "`cargo xtask friction-check` reports
  it" replaces counting by hand.
- **Sweep, When a sweep runs**: both triggers are checked by
  `cargo xtask friction-check` in the gates; it fails until the sweep
  ticket is filed. The sweep ticket's Context has one line
  `**Sweep trigger:** milestone \`11xx\`` or `**Sweep trigger:** area
  \`menu\`` (several triggers, several lines). It is how the check finds
  it.
- **Sweep, How a sweep runs, step 4** (Log): each `(sweep)` row has an
  Area and `—` for Net.
- **Worked examples 1 and 2**: their log rows gain an Area (`text box`;
  `scene`, which joins the list if the example keeps it, or use
  `cinematic`) and a Net.

### 4. `cargo xtask friction-check`

New `crates/xtask/src/friction_check.rs`, wired in `main.rs` like
`ticket-lint` (either order with 1235: if it is done, through its
`report_problems`; if not, like `ticket-lint` today, and 1235 moves
it). It reads `docs/engine/friction.md`, `docs/ROADMAP.md`
and the files in `tickets/open/` and `tickets/done/`. No git, no
network, no diff.

1. **Read the log.** Parse the first table whose header row starts
   `| Date | Ticket |`. Find columns by header name, not position. Fail
   with a clear message on a row whose `Area` names an area not in the
   *Areas* list, or with an empty Area or Net.
2. **Area trigger.** Take the rows after the last row whose Ticket cell
   contains `(sweep)`. A row **counts** when its Outcome cell starts with
   `accept` or `4` (any of its findings is outcome 4, `4:` after a `;`
   too) or its ratio is ≥ 2 and < 3, **and** its Net is `—` or above
   zero (the refactor rule). Count per area (`game` and `tooling` count
   like any other). A row whose Ticket cell contains `(area review)`
   (step 7) restarts the count of each area it names. At three or
   more on one area, the trigger fires unless **an open sweep ticket**
   exists: a file in `tickets/open/` with a `**Sweep trigger:**` line
   (any area: a sweep covers the whole game).
3. **Milestone trigger.** Read the block column of the *Milestones*
   table in `docs/ROADMAP.md` (`00xx`, `01xx`, … `11xx`). A block is
   **closed** when `tickets/open/` has no ticket of that block other
   than sweep tickets (the sweep ticket of `11xx` lives in `11xx`
   itself). For a closed block, the trigger fires unless a ticket in
   `tickets/open/` **or** `tickets/done/` has `**Sweep trigger:**
   milestone \`NNxx\`` for it. Today no block is closed, so nothing
   needs a baseline list; if a block closed before a sweep ticket
   existed, its sweep is simply due.
4. **Message** on a fire, one per trigger, then exit code 1:

   ```text
   friction-check: a sweep is due: three rows on "list cursor" since the last sweep (1160, 1175, 1180) count as accept or 2×–3×.
   Write the next sweep ticket now, in this PR, with the write-ticket skill: copy 1153 as the engine-friction skill's Sweep section says, and put "**Sweep trigger:** area `list cursor`" in its Context.
   ```

   and for a milestone: "…the `05xx` block has no open tickets left and
   no sweep ticket names it…". On success it prints one line:
   `friction-check: no sweep due (areas since the last sweep: screen stack 1, …)`.
5. **Fail, not warn.** A warning in a CI log is what the current rule
   already is: nobody reads it. Failing costs one ticket file, written in
   the PR that tripped it, which is exactly the skill's "the session that
   sees the trigger writes the sweep ticket": the PR that writes the
   third row, or that moves a block's last ticket to `done/`, is the one
   that turns red. It never asks for a ratio or a line count, so it can't
   be gamed by padding an estimate (the reason ADR-0092 rejects a ratio
   gate).
6. **Gates.** Add `cargo xtask friction-check` to the `run-gates`
   skill's list (after `engine-pin --check`, with a comment) and to
   `.github/workflows/ci.yml` as a step after "Run ticket lint" in the
   same job.
7. **Tests** (unit, in the module, over strings and a temporary folder):
   - three counting rows on one area with no open sweep ticket fire;
     the same with an open sweep ticket pass;
   - a row with a negative Net doesn't count; a 2.5× row and an
     `accept` row with Net `—` count; a 1.5× row with outcome `3:` doesn't;
   - rows before the last `(sweep)` row don't count, nor rows on an
     area before an `(area review)` row that names it;
   - a row with two areas counts for both;
   - an unknown area fails with its name in the message;
   - a block with only a sweep ticket open is closed; a closed block
     passes when a done ticket names it and fails when none does;
   - and one test that runs the check on the repository itself and
     passes (it is the acceptance criterion below).

### 5. ADR-0092

Add an *Amendment (1174)* section, following the `write-adr` skill's
rule for amending: the log has Area and Net; a negative net turns off
the ratio; `friction-check` is a gate on whether a due sweep is
**filed**, not on any number, so the "no CI gate on the ratio" decision
stands.

### 6. Schedule the second sweep

Write the second sweep ticket with the `write-ticket` skill, the next
free `11xx` number, titled "The second engine-friction sweep: measure
the game's biggest jobs against what they should take, and file the
fixes":

- copy 1153 as the skill's *Sweep* section says (its two changes: the
  trigger in its Context, and the last sweep's filed rows not yet done
  among its candidates);
- `**Sweep trigger:** milestone \`11xx\`` in its Context;
- `blocked_by`: every other open `11xx` ticket at the time (today 1166,
  1168, 1169, 1170, 1171, 1172, 1173 and 1174 itself), so it is picked
  up when the block closes; `1172` is needed first anyway (its
  `--tree`);
- `model: opus-5.5 / gpt-6.1-sol`, `effort: high`, like 1153.

Then in `docs/ROADMAP.md`, the line this ticket's PR added (*The
engine*, step 2) names the sweep ticket's number in place of "the
second sweep". A new `11xx` ticket written later adds itself to the
sweep's `blocked_by` (say so in the skill's *When a sweep runs*).

### 7. Review the two groups the 2026-11-03 audit flagged

Follow the `engine-friction` skill's review (outcomes 1 to 4) for each
group, on the leftovers the rows' notes give, checked by the audit:

- **Widgets and drawing** (areas `list cursor; menu; question; drawing`):
  1160, the Playdate centers an even scroll window rounding the other
  way from `Scroll::Centred`; 1162, lists of data names translated when
  they open (about 20 lines); 1163, `AskView` has no third line or
  message row, so three questions keep their own painter (an optional
  message line would let 1185's shared painter shrink); 1165,
  `meter_cells` (`screens/battle/units.rs:47`) rounds by its own rule,
  not `meter_fill`'s, and `print_clipped` (`screens/battle/glyph.rs:271`)
  cuts hard where `print_cut` adds `…`.
- **Loading** (area `bundle`): 1169's `bundle::parsed` and 0509's RON
  scanner, both held (Scope, Out); judge only whether anything else is
  left.

Log one row per group, Ticket `1174 (area review)`, Net `—`, the
outcome of each leftover, and its follow-up. The likely engine
ergonomics are an optional message line on `AskView`, a hard-cut mode
on `print_cut` (after 0068) and a rounding choice on `meter_fill`,
about 35 game lines in all, so "accept" is a fair outcome for any of
them. Each one not accepted gets an engine ticket and a game follow-up
by the `engine-change` skill's *Ticket and follow-up*.

## Acceptance criteria

- [x] `docs/engine/friction.md` has an *Areas* list, and every row of its
      table has an `Area` from that list and a `Net`.
- [x] `cargo xtask code-lines` prints a `net` column on every row and on
      `total (game)`; the table test covers a negative net.
- [x] The `engine-friction` skill's steps 2, 3 and 7, its *Sweep*
      section and both worked examples match the new rule and columns.
- [x] `cargo xtask friction-check` passes on this branch, printing the
      per-area counts; each unit test in step 4.7 passes.
- [x] Adding three counting rows on one area to a copy of the log (a unit
      test) makes it fail with the message in step 4.4.
- [x] The `run-gates` skill and `.github/workflows/ci.yml` run
      `cargo xtask friction-check`.
- [x] ADR-0092 has the amendment.
- [x] The second sweep ticket exists in `tickets/open/` with its
      `**Sweep trigger:**` line and the `blocked_by` in step 6, and
      `docs/ROADMAP.md` names it.
- [x] `docs/engine/friction.md` has the two `1174 (area review)` rows of
      step 7, each leftover with an outcome, and every engine ticket they
      file has its game follow-up.
- [x] `cargo xtask ticket-lint` passes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `friction_check.rs` (step 4.7) and the `code_lines.rs` table
  test.
- Integration: the check run on the repository's own files passes.

## Completion notes

**What was done.**
- `docs/engine/friction.md`: an *Areas* list and `Area` and `Net`
  columns, every row backfilled (94 rows). The nets of the rows before
  this ticket were measured on each PR's squash commit with
  `code_lines::count` (a throwaway test, not kept); they match the
  ticket's table within a line or two (1162 −69, 1163 −25, 0509 +654).
  The opening paragraph says what counts and that `friction-check`
  counts it.
- `cargo xtask code-lines` prints `net` (`+2`, `-5`, `0`) on every row
  and both totals; a new test covers a negative net.
- `cargo xtask friction-check` (`crates/xtask/src/friction_check.rs`):
  both triggers, the messages of step 4.4, the per-area counts on
  success. `check(repo_root)` returns the line or the problems, for
  0181's `check-pr` to call. It runs in the gates' *tickets' checks*
  (after `engine-pin --check`) and in CI's `tickets` job after the
  ticket lint. `changes.yml` lists `docs/ROADMAP.md` and
  `docs/engine/friction.md` as read by xtask, which the xtask test of
  Markdown files the code reads requires.
- The refactor rule, the Area and Net of a row, the check as the fourth
  signal and in *When a sweep runs*, the `**Sweep trigger:**` line and
  the worked examples' rows in the `engine-friction` skill; a line in
  `run-gates`.
- ADR-0092's amendment and its index row.
- The next sweep, **1432**, with `**Sweep trigger:** milestone \`11xx\``
  and `blocked_by` every other open `11xx` ticket; the roadmap names it.
- The two `1174 (area review)` rows of step 7.

**Deviations.**
- **The second sweep already ran.** Since this ticket was written, 1397
  (2026-11-27, on Nick's request) swept the whole game and called
  itself the third (0506's was the second). So the scheduled sweep is
  the fourth, and "the last sweep" the check counts from is 1397's rows:
  only seven rows follow them (tooling 1, voice 1 count).
- **The `11xx` block is full**, so the sweep ticket is 1432 (from
  `ticket-next`; since 0144, `next-id`), and the skill says to number a sweep with
  `next-id` rather than "in `11xx`". The milestone check reads
  blocks from the roadmap and doesn't care where the sweep ticket's
  number is. Its `blocked_by` is today's open `11xx` tickets (1168,
  1170, 1172, 1178, 1180, 1182, 1184, 1186, 1195), not the list of the
  ticket's step 6, which had changed; 1174 itself is left out, since
  this PR closes it.
- **Six more areas** joined the list for rows logged after the ticket
  was written: `fonts`, `tactics rules`, `motion`, `input`, `voice`,
  `playtest` (the ticket allows a new area in the PR that first needs
  it). `drawing` also covers text padded in cells, `grid skin` the kit's
  moving tiles and effects, and `tooling` the tool program and the
  importers.
- **The `write-ticket`/`write-adr` amendment rule** the ticket names
  doesn't exist; the amendment follows ADR-0117's dated
  *Amendment (date, ticket)* paragraphs.
- **Step 7 filed nothing.** Every leftover is held by an open ticket
  (0068, 1170, 1418; 1186, 1223, 1270), done by 1220 the same day (0509's RON scanner), or accepted as under about
  20 lines with one user. 1185 (done) had already given the questions
  their shared painter, and 1397 filed the full-screen question (1418).
- An open sweep ticket quiets the area trigger, as step 4.2 says ("a
  sweep covers the whole game"). 1432 is open from today until the
  `11xx` block closes, so the area trigger stays quiet until then; the
  success line names the open sweep so that is visible. If that wait
  turns out long, a later ticket can make a sweep with unmet
  `blocked_by` not count.

**Engine friction:** estimate 250 (the ticket's own split: a table
reader, two checks and messages, beside `tickets.rs`' lint), measured
349 (net +346), 1.4×, under 2×; signals: workaround no · third copy no ·
budget no.

**PR size:** estimate 1,200, measured about 1,240.

Nothing for the playtest: no game change (process tooling and docs).
