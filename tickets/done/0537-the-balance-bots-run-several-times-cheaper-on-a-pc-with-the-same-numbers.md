---
id: "0537"
title: "The balance bots run several times cheaper on a PC, with the same numbers"
type: infra
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 0537 — The balance bots run several times cheaper on a PC, with the same numbers

## Context

Nick finds the bots' balance runs far too costly on his machine. A
tuning ticket (0528, enemies close in instead of waiting) kept his
24-thread laptop at about 90% CPU for 3 hours and more. One 100-try
`--bot all` run of Chapter 1 takes about 5 minutes. Chapter 3's Hardcore
try takes minutes. Re-recording the bots' 24 winning lines per battle
(`cargo xtask bot-wins --all`) is documented as 15–30 minutes, and every
balance ticket re-runs about 10 battles on two seed ranges
(`docs/playtesting.md`).

**What must not change.** For the same content and seeds, the bots give
the same numbers: every try's measures, every recorded win, byte for
byte. `core` is deterministic (ADR-0004), the AI's choices and the
personas' choices stay identical, and the recorded wins in
`crates/bots/wins/` don't move (re-recording changes every later
battle's army). Every lever below except the last keeps this. The last
one changes the recordings and is out of scope.

**Never** run `cargo mutants` locally, and never two cargo commands at
once in one worktree (they fight over `target/`).

## Where the time goes (measured 2026-12-02)

Measured on Nick's machine: an Intel Core Ultra 9 275HX, a laptop chip
with 8 performance and 16 efficiency cores and no SMT (24 threads).
Commit `7d137c9a` (`main` before #968, which only fixed the scene
tool's build), private content at `8bb7211e`. Timers were a throwaway
patch of `std::time::Instant` and atomic counters around each call site
(`crates/bots` and `crates/core`'s `impl TurnRules for BattleState`),
never committed. It is kept outside the repository, in the side-session
notes as `bots-cost-timing.patch`. Re-making it takes about 60 lines:
one `time(slot, || …)` wrapper and a `report()` printed at the end of
`playtest` and after each battle of `bot-wins`. The engine's spans
(`shuyi-perf`) belong to a frame loop, and the headless playtest has
none. While measuring, another session's `bot-wins --all` kept the
machine at about 80% CPU. The shares and ratios below hold. The absolute
seconds would be a little lower on an idle machine.

### One Hardcore try of `ch01`

Command (the same as `cargo run --release -q -p xtask -- playtest ch01
--bot hardcore --runs 1 --seed 1`, on one thread):
`target/release/trpg-tools playtest ch01 --bot hardcore --runs 1 --seed 1 --threads 1`.
It won on turn 7 and took **11.2 s** on one core (46 decisions, 47,833
commands applied to copies).

| Part | Calls | Time | Share |
| ---- | ----: | ---: | ----: |
| Scoring a copy (`Scoring::score` → `Tally::between`) | 50,418 | 5.80 s | **52%** |
| · of it `approach(start, end)`: the goals' flow fields of **both** states, worked out again on every call | 50,418 | 3.48 s | 31% |
| · of it `danger(end)`: every enemy's `threat_tiles` and forecasts | 50,418 | 2.31 s | 21% |
| `legal_commands` (the engine's `TurnPlan::deepen`, the root's candidates, `PersonaBot::talk`) | 1,130 | 2.64 s | **24%** |
| The candidate order (`persona::order`), without its legal list | 854 | 1.30 s | 12% |
| · of it the enemy AI's own pick (`next_command`) | 854 | 0.075 s | **0.7%** |
| `apply` on copies | 47,833 | 0.41 s | 4% |
| The enemy's real phases (`BaselineBot` → `next_command`) | 54 | 0.005 s | **0.05%** |
| The rest (copies' clones, the beam's bookkeeping) | | ≈0.9 s | 8% |

Normal (seed 1, 9 turns) took 3.6 s, Casual (10 turns) 0.9 s, with the
same pattern. Scoring was 40% of Normal and 27% of Casual, the order
about 11–14%, and `next_command` about 1%.

### One `bot-wins` line of `ch01`

`target/release/trpg-tools bot-wins ch01 --lines 1 --out <scratch>`,
stopped once ch01 was recorded (Victory on turn 8, 8 Player phases of
300 tries each): **58 s**.

| Part (`crates/bots/src/record.rs`) | Calls | Time | Share |
| ---- | ----: | ---: | ----: |
| `useful(state)` (`legal_commands` and a filter) in `try_phase`, before **every** command | 12,721 | 51.5 s | **93%** |
| `next_command` for the player's side in `try_phase` | 12,721 | 1.57 s | 3% |
| `play_others` (the enemy's answer to each try) | 2,400 | 2.13 s | 4% |
| · of it `next_command` | 18,841 | 1.99 s | 4% |
| `apply`, `clone`, `worth` | | 0.21 s | <1% |

`choose` only reads the legal list for rolls 5–8 (40% of commands) and
never for the plain first try. `useful` takes no luck from `rng`, so
building it only when the roll needs it changes nothing.

### The debug build: `cargo xtask` runs the bots unoptimised

`cargo xtask <command>` runs a moved command in xtask's own profile
(`forward_args` in `crates/xtask/src/main.rs`): `cargo xtask bot-wins`
and `cargo xtask playtest` build and run `trpg-tools` **in debug**. The
workspace's own crates (`trpg-core`, `trpg-bots`) are then at
`opt-level` 0 (`[profile.dev.package."*"]` covers only dependencies),
and `next_command`'s `debug_assert!` clones the state and applies each
command again. The same work, with the same results:

| Run | Release | Debug | Debug ÷ release |
| --- | ------: | ----: | --------------: |
| Casual try, ch01 seed 1 | 0.92 s | 8.1 s | 8.8× |
| Hardcore try, ch01 seed 1 | 11.0 s | 106 s | 9.7× |
| `bot-wins` line 1 of ch01 | 58 s | 474 s | 8.2× |

`docs/playtesting.md` tells readers to run the playtest optimised, but
its `bot-wins` lines say `cargo xtask bot-wins --all`, a debug run.
0528's session ran exactly that on 2026-12-02: one `trpg-tools` in debug
used about 50 CPU-hours in under 3 hours. That is consistent with
release's documented 15–30 minutes times about 8.

### A full run's threads

0528's two release runs of `ch01 --bot all` (100 tries, 24 threads,
`target/playtest-history/ch01-all.jsonl` of its worktree) took 41.7–44.5
s per Hardcore try, 8.8–9.9 Normal and 2.9–3.7 Casual. **Hardcore is
78% of the run's core time** (about 5,400–5,700 core-seconds).

- **At full load each thread is about 3.8 times slower than one alone**
  (44 s per Hardcore try against about 11–12 s alone). Two thirds of the
  cores are efficiency cores, and a laptop lowers its clocks under
  all-core load. So the last threads add little speed and all of the
  noise and heat. This is an estimate from two runs. The ticket measures
  it (step 6).
- **The threads share the tries in fixed stripes** (`play_on_threads`,
  `skip(worker).step_by(threads)`): the run waits for the thread that
  drew the longest tries. Weighting each try of those two runs by its
  turns, stripes end at 282–293 s where an even share is 226–239 s. A
  shared queue, Hardcore's tries first, reaches about the even share:
  **about 20% less wall time** (an estimate: turns stand in for time).

### Early stopping, replayed on 0528's runs

The Wilson interval (0532) is printed only after all 100 tries. In the
replay below, a check every 10 tries from 20 on stops once the interval
is wholly inside the band or wholly outside it. It uses 99%
(z = 2.576) for the early checks, so that looking often doesn't make a
wrong stop likely, and 95% at the last.

| 0528 run | Casual | Normal | Hardcore | Core time used |
| -------- | ------ | ------ | -------- | -------------- |
| seeds 1–100 | 38/100: no stop | 26/100: stops at 40 (10/40, outside) | 24/100: stops at 20 (4/20, outside) | **29%** |
| seeds 101–200 | 35/100: no stop | 33/100: stops at 90 | 36/100: stops at 80 | **83%** |

A share inside a 25-point band rarely stops early: at 100 tries the
95% interval is about 19 points wide. The saving comes from the variants
that are clearly off, which most tuning variants are. CI's runs keep all
100 tries, since their reports are compared and reused (0173).

## The levers, ranked

Savings are on Nick's machine. Each keeps every number the same unless
it says otherwise.

| # | Lever | Saving | Same numbers? |
| - | ----- | ------ | ------------- |
| 1 | `bot-wins` and `playtest` always run optimised, however started | **8–10×** for anyone who ran them through `cargo xtask` (0528 did) | yes |
| 2 | The recorder builds its legal list only when the roll uses it | **≈55%** of a `bot-wins` run (51.5 s × 60% of 55.5 s): ch01's line 58 s → ≈27 s | yes |
| 3 | Score caches: `approach`'s flow fields by (goal tiles, movement type), worked out once per decision (the start) and once per goal set (the end; goals change only when an enemy falls or a house is saved or burned); `danger`'s threat areas by unit positions, shared by a plan's sample copies | ≈30% of `approach`'s 31% and ≈10 of `danger`'s 21%: **≈40%** of a Hardcore try (11.2 s → ≈6.7 s); ≈25% of Normal | yes (pure functions, memoised) |
| 4 | A cheaper `legal_commands`, the same list in the same order (its 24%: each candidate is validated by `check_action`; skip work proven redundant, profile first) | ≈10% of a Hardcore try if halved; more of the recorder after lever 2 | yes (equality test) |
| 5 | Early stopping, `--until-sure` (opt-in): stop an entrant once its interval is clearly inside or outside its band | **17–71%** of a tuning run (above); nothing on a variant in the band | the shares of the tries played, by design fewer |
| 6 | A shared try queue, longest-thinking entrant first | ≈20% wall time of a `--bot all` run | yes (threads change only speed) |
| 7 | A default `--threads` below every core | the machine stays usable; throughput loss measured, expected small (see above) | yes |
| 8 | A screening mode documented for trying variants: one persona, 40 tries, `--until-sure` | e.g. Normal × 40 ≈ 7% of a full run's core time (≈20 s instead of ≈5 min) | a screen, not a verdict: the variant kept gets a full run |
| 9 | Fewer recorder tries per Player phase than 300 | linear (150 → half of what is left) | **no**: every recording, and every later battle's army, changes. Out of scope |
| — | 1051, the enemy AI plans once per phase | personas: **under 1%** (the real enemy phases are 0.05% of a try, the order's pick 0.7%: a persona scores what a player sees and never plays the enemy's turn out, ADR-0095); recorder: at most its `next_command` share, **≈6%**, about 4% saved | yes |

**Together**, on Nick's machine: a full 100-try `ch01 --bot all` from
about 5 minutes to about 2.5 (levers 3, 4, 6: Hardcore's 78% of the
core time at about 60%, Normal's at about 75%, then 20% less wall time
from the queue). A tuning screen of a
variant takes well under a minute (5, 8). `bot-wins --all` goes from
3 hours and more, as started through `cargo xtask`, to under 15 minutes
(1, 2).

**1051 is not most of the fix.** The brief that filed this ticket
expected it might be, since `next_command` replans every unit on every
command. On the PC it is a small share of both runs: the personas spend
their time scoring copies and listing legal commands, the recorder
listing legal commands. 1051 is still worth doing for the Playdate,
its purpose. **Either order works.** This ticket isn't blocked by 1051
and doesn't block it. If 1051 lands first, measure again before step 5:
the recorder's `next_command` share is then about half.

## Nick input

None. Verified by the equality tests and the timings below. Nothing in
the game changes. The bots' bands, settings and recordings stay as they
are.

## Scope

**In:**
- Lever 1: `cargo xtask bot-wins` and `cargo xtask playtest` (and
  `cargo xtask playtest --merge`) build and run `trpg-tools` with
  `--release` whatever profile xtask was built in. Its first build takes
  a few minutes. Say so once on stderr when the release binary is older
  than the sources, so nobody thinks it hangs. If forwarding these
  commands in release turns out wrong for a reason found while working
  (a test that relies on the debug profile, say), the alternative is
  `[profile.dev.package.trpg-core]` and `trpg-bots` at `opt-level = 2`.
  Choose one and record why in the Completion notes.
- Lever 2 in `crates/bots/src/record.rs` (`try_phase`, `choose`).
- Lever 3 in `crates/bots/src/persona.rs` (`Tally::between`, `approach`,
  `danger`, `Goals`), keeping `Scoring`'s results identical.
- Lever 4 if the profile shows a clear redundancy in
  `crates/core/src/legal.rs`. The list and its order stay as its module
  docs say.
- Levers 5–7 in `crates/tools/src/playtest.rs` (`Options`,
  `play_on_threads`) and the `--help` text. Lever 7 applies to
  `bot-wins` too (`bot_wins.rs` passes the same default to `pool::run`).
- Lever 8 as a section of `docs/playtesting.md`, *Trying a variant
  cheaply*. It gives the commands and what a screen can and can't say.
  Fix the `bot-wins` lines there to say how they run optimised, and
  update the per-try times and the "about 5 minutes" there.

**Out (do not do):**
- Lever 9, and anything else that changes a choice, a try's measures or
  a recording: no change to the personas' settings, the AI's weights,
  the recorder's 300 tries, `KEPT` or `worth`.
- Early stopping in CI's playtest workflow (`.github/workflows/playtest.yml`):
  its reports are compared and reused by hash (0173).
- 1051 (its own ticket, above).
- The engine's `autobalance` threads default: it is the engine's
  (`shuyi-cli`). If its all-cores default bites as the playtest's did,
  write an engine ticket with the `engine-change` skill. It needs Nick's
  OK before an engine PR.
- Moving the playtest runner to the engine: that is 1207's job, and
  1180 moves the scoring. **Either order works.** If 1180 is done when
  this is worked, lever 3's caches go in the engine's copies of
  `approach`/`danger`/threat areas, through the `engine-change` skill. If
  1207 is done, levers 5–7 are the engine's playtest runner's
  (engine#2532's), the same way. If neither is, do them here, and add a
  line to 1180 and 1207 that they carry them over (the caches, `--until-sure`,
  the queue, the thread default).

## Implementation steps

1. **Baseline.** In a fresh worktree run `cargo shuyi private-assets`,
   then build release once. Record the `seconds per try` of these on an
   otherwise idle machine (close other sessions' runs, or note the load):
   `playtest ch01 --bot hardcore --runs 1 --seed 1 --threads 1` (and
   normal, casual); `playtest ch01 --bot all` (100 tries, default
   threads); `bot-wins ch01 --lines 1 --out <scratch>` stopped after
   ch01 (or `--lines 1` of a battle late enough on the way to record
   only a few). Save every `--json` report and recording as the
   equality oracle.
2. **Lever 1** (`crates/xtask/src/main.rs`, `forward`/`forward_args`): a
   list of the heavy commands that always forward with `--release`, its
   unit test beside `forward_args`' tests, and `--help` and
   `docs/playtesting.md` lines.
3. **Lever 2**: compute `useful(state)` inside `choose` only for rolls
   5–8 (pass a closure or compute it after the roll). Keep the RNG calls
   exactly as today. The recording of step 1 must come out
   byte-identical.
4. **Lever 3**: a per-decision cache in `Scoring` (interior mutability,
   or a cache passed through the order and scoring, whichever the
   engine's `Evaluate` trait allows). Key the start's goal fields by the
   root (one per decision), the end's by `(goal tiles, movement type)`,
   and the threat areas by `(enemy, every unit's position)`. Bound the
   caches (clear per decision) so memory stays flat over a 60-turn try.
   If `Evaluate` can't hold state cleanly, that is engine friction. Run
   the `engine-friction` skill, and keep the game-side cache as a
   marked workaround meanwhile.
5. **Lever 4**: profile `legal_commands` (the patch's two core slots,
   then finer). Cut only work proven redundant, for example a check
   `check_action` repeats per candidate that holds for the whole tile or
   unit. `legal_commands_are_every_accepted_command` and
   `legal_commands_is_deterministic` must still pass. Add a test that the
   new list equals the old one over the bots' recorded states (keep the
   old function as the test's oracle, test-only). Skip this lever if the
   profile shows nothing cheap. Say so in the Completion notes with the
   numbers.
6. **Levers 6 and 7**: in `play_on_threads`, replace the stripes with a
   shared queue (an `AtomicUsize` index over the work list), ordered by
   entrant from the most to the least thinking (Hardcore, Normal, Casual,
   baseline). Results are joined by `(entrant, seed)`, so the report's
   order is unchanged. Measure throughput (tries per minute of
   `ch01 --bot all`, 48 tries) at 6, 8, 12, 16 and 24 threads on an idle
   machine. Make the default the smallest count within 15% of the best
   throughput. Express it as a share of `available_parallelism` (for
   example half, at least 1), not a constant of this machine, and put the
   table in the PR. `--threads` still overrides. Use the same default in
   `bot-wins` only if it doesn't make `--all` slower: it records 24
   lines, one per thread, so fewer threads than lines run in waves.
   Measure `--lines 24` of one battle both ways.
7. **Lever 5**: `--until-sure` checks every 10 tries from 20 on, by seed
   order, per entrant. It stops an entrant when its Wilson interval
   (99% before the last check, 95% at it, the same function 0532 prints
   with) is wholly inside or wholly outside its band. Tries already
   started on other threads finish, and a stopped entrant's later tries
   are dropped, so the stop is the same at any `--threads`. The report
   says, per entrant, `stopped at 40 of 100 (sure: outside)`. A battle
   without a band for an entrant runs it in full. The 20% floor and
   `blocked` are judged as today on the tries played.
8. **Lever 8**: the docs section. The screen is `--bot normal --runs 40
   --until-sure` on one seed range, then the variant kept gets the full
   `--bot all` on both ranges, as today.
9. **After**: repeat step 1's timings, compare every report and recording
   with step 1's (all equal but `--until-sure`'s, which plays a prefix of
   the same tries), and put the before/after table in the PR and the
   Completion notes.

**Expected size:** about 450–700 changed lines of production code and
tests. Lever 1 is about 20 lines, lever 2 about 10, lever 3 about
100–150, lever 4 0–150, levers 5–7 about 150 with their tests. The docs
add about 60 lines, and this file grows to about 350. That is well
under ADR-0101's 2,000. If lever 4 grows past 300 lines, split it into
its own ticket with `write-ticket` before going on.

## Acceptance criteria

- [x] `cargo xtask bot-wins …` and `cargo xtask playtest …` run
      `trpg-tools` optimised (a unit test of `forward_args` for each, and
      the Completion notes show `ch01`'s Hardcore seed-1 try through
      `cargo xtask` within 10% of the direct release run).
- [x] The ch01 line-1 recording of step 1 is byte-identical after the
      change, and recording it takes **≤ 30 s** (from 58 s) on Nick's
      machine.
- [x] `playtest ch01 --bot hardcore --runs 1 --seed 1 --threads 1` takes
      **≤ 7 s** (from 11.2 s) with identical measures.
- [x] `playtest ch01 --bot all` (100 tries, seeds 1–100, default
      threads) gives a report equal to step 1's in every try's measures,
      and takes **≤ 3 minutes** wall on Nick's machine (from about 5),
      with the default threads below every core.
- [x] `cargo xtask bot-wins --all` takes **≤ 15 minutes** on Nick's
      machine with the new default threads, and every file of
      `crates/bots/wins/` is unchanged.
- [x] `--until-sure` on 0528's kind of miss: a test with a staged
      entrant at a share far below its band stops at 20–40 tries with the
      same ✗ a full run gives. A test in the band runs every try. A test
      shows `--threads 1` and `--threads 8` stop at the same try.
- [x] The threads table (6–24) is in the PR, and the default is the one
      it picked.
- [x] `docs/playtesting.md` has *Trying a variant cheaply*, the
      optimised `bot-wins` lines and the new timings.
- [x] All gates in the `run-gates` skill pass (mutation testing in CI).

## Tests required

- Unit: `forward_args` forwards `bot-wins` and `playtest` with
  `--release`, and other commands as today. Each cache: a hit equals a
  fresh computation, and the end's goal cache misses when an enemy falls
  or a house changes. The work queue gives every `(entrant, seed)` once.
  The stopping rule at the edges (an interval touching the band's edge
  doesn't stop).
- Property: with and without the caches, `Scoring::score` is equal over
  the states of ch01's recorded wins and many generated plans. The
  recorder's `try_phase` with the lazy list gives the same commands and
  RNG state as the old one over many seeds. If lever 4 is done, the new
  `legal_commands` equals the old one over those states.
- Integration: a small battle's `--bot all` report is identical at
  `--threads 1` and the default.

## Completion notes

Done on 2026-12-03, every lever but 9, with the same numbers: every
try's measures and every recording byte for byte.

**Baseline (step 1).** Content had moved since the ticket was measured:
0528 (enemies close in) landed first and made Chapter 1's tries longer,
so the "before" here is today's, not the ticket's 11.2 s. The machine
was shared with other sessions' builds the whole time, so single tries
are compared as process CPU seconds, base and new binaries back to back.
The base binary (`main` at `eae95a65`, private content `855de3d4`) was
kept for every comparison.

| Run | Before | After |
| --- | -----: | ----: |
| ch01 Hardcore try, seed 1, one thread (CPU s) | 15.3–17.8 | 4.3–6.2 |
| ch01 Normal try, seed 1 (CPU s) | 6.8–10.2 | 1.6–2.2 |
| ch01 Casual try, seed 1 (CPU s) | 1.3–1.6 | 0.5 |
| `playtest ch01 --bot all`, 100 tries, default threads (wall) | 296 s (24 threads) | 60 s (20 threads) |
| per try in that run: Hardcore / Normal / Casual | 35.6 / 15.1 / 4.7 s | 8.1 / 2.8 / 0.9 s |
| `bot-wins ch01 --lines 1`, ch01 recorded (wall) | 86 s | 12.8 s |
| `bot-wins ch01 --lines 1`, the whole line (6 battles) | 299 s | 40 s |
| `bot-wins --all` (24 lines, every core) | not run (15–30 min documented) | 110 s |

Every `--json` report of the single tries and of the full `--bot all`
run is equal to the baseline's but for the speed lines; the six
recordings of line 1 are byte-identical, and `bot-wins --all` into a
scratch folder gave every file of `crates/bots/wins/` unchanged. The
Hardcore try through `cargo xtask` took 4.15–4.27 s against 4.13–4.17 s
run directly (within 3%).

**What each lever did.**

- Lever 1 (`crates/xtask/src/main.rs`): `OPTIMISED` lists `playtest` and
  `bot-wins`; `forward_args` adds `--release` for them whatever xtask
  was built in, and `forward` says once on stderr when the release
  `trpg-tools` is missing or older than a source (`crates/`, `assets/`,
  `Cargo.lock`, `shuyi-engine.rev`). Chose forwarding in release over
  `opt-level = 2` for the two crates in dev: nothing relied on the debug
  profile, and a dev profile change would slow every other build.
- Lever 2 (`record.rs`): the useful list is built only for rolls 5–8 and
  the AI's command only for rolls 0–7; `rng` is touched exactly as
  before (`a_lazy_try_plays_as_the_eager_one_did` keeps the old one as
  its oracle).
- Lever 3 (`persona/memo.rs`): a memo of flow fields keyed by (movement,
  goals, the map's tiles) and of threat areas keyed by (the map, every
  unit's id, tile, side and stopping stance, the enemy whole), shared by
  `PersonaOrder` and `Scoring` through `PersonaBot`. It drops what it
  keeps at 64 of a kind instead of clearing per decision (a deviation):
  the keys are the whole inputs, so a hit across decisions is still
  exact, and a phase's decisions share goals. `Scoring` and
  `PersonaOrder` are now made by `new` and lost `Copy`. `Evaluate::score`
  takes `&self`, so the memo is a `RefCell` behind an `Rc`: no engine
  friction worth a ticket (interior mutability is the usual way).
- Lever 4 (`core/src/legal.rs`): the profile (the throwaway patch, kept
  outside the repository as before) showed `legal_commands` at about 70%
  of a Hardcore try once lever 3 was in, nearly all of it 31.8 million
  tile casts checked for 34 thousand accepted: every spell at every tile
  of the map from every tile a unit can stop on. A tile cast is now
  listed only where `check` could accept it (a spell with a terrain
  effect or a reacting element, at a tile in its range). The list is
  the same, in the same order: a proptest in core and the Chapter 1–4
  recorded wins in `trpg-bots` compare it with the old list
  (`testing::legal_commands_every_tile`, behind core's `testing`
  feature). About 30 lines, far under the 300 that would have split it.
  This lever alone was the biggest saving, bigger than the ticket
  expected.
- Levers 5–7 (`crates/tools/src/playtest.rs`, `playtest/sure.rs`): one
  shared queue (`work_order`, Hardcore's tries first); `--until-sure`
  (99% Wilson interval every 10 tries from 20 on, a stop that touches no
  band edge, the same at any thread count, `stopped at 20 of 40 (sure:
  outside)` in the report and `Played::stopped` in the JSON, left out of
  a full run's JSON so its reports are unchanged); `--threads` defaults
  to five sixths of the cores. `bot-wins` got a `--threads` option but
  keeps every core by default (below).
- Lever 8: *Trying a variant cheaply* in `docs/playtesting.md`, with the
  optimised `bot-wins` and `playtest` lines and the new timings. A
  40-try Normal screen of Chapter 1 took 6 s.

**Threads table** (`playtest ch01 --bot all --runs 48`, 144 tries, wall
seconds, machine otherwise mostly idle; repeated runs in one cell):

| Threads | 6 | 8 | 12 | 16 | 18 | 20 | 24 |
| ------- | -: | -: | -: | -: | -: | -: | -: |
| Wall (s) | 53, 59 | 55, 56 | 48*, 33, 33 | 34, 25, 28 | 25 | 22 | 20, 21, 23 |

(* a run while another session built.) The best is 19.9 s; the smallest
count within 15% of it is 20, so the default is five sixths of the cores
(20 of 24). The ticket expected each thread to be about 3.8 times slower
at full load; on an idle machine it isn't, and halving the threads costs
about 60%. For `bot-wins`, 24 lines on 20 threads record in waves:
`--lines 24` from ch04 took 71 s on 20 threads and 59 s on 24 (salt_road:
8.8 s and 6.7 s), so it keeps every core.

**`--until-sure`** is opt-in and never used in CI (its reports are
compared and reused by hash, 0173).

Engine-copied code: `persona.rs`'s marked items (engine#2131, #2148) and
`playtest.rs` (engine#2532) changed; dated lines in 1180's and 1207's
Context say what to carry over. No engine ticket was changed (that needs
Nick's OK and belongs to those tickets).

Friction: estimate about 450 production lines (the ticket's lever sizes),
measured 566 added (1.3×): under 2×. PR size 1,940 changed lines (the
ticket planned 450–700 plus docs; the property tests and the stop's edge
tests are most of the rest). `forward` in xtask is `#[mutants::skip]`: it
runs cargo; its logic (`forward_args`, `build_note`) is tested. The
memo's Chapter 1 test takes 16 s in debug and is in nextest's slow list.
`main` was merged once (its 1382 landing moved the private-assets pin,
which failed the local `assets-pin --check`).

Nothing for the playtest: no rule, number or recording changed, only how
fast the bots reach the same numbers.
