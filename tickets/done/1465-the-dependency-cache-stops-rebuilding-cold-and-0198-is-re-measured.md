---
id: "1465"
title: The dependency cache stops rebuilding cold, and 0198's win-back is re-measured
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 1465 — The dependency cache stops rebuilding cold, and 0198's win-back is re-measured

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
CI-5, bucket *CI cost*; its siblings are 1464, 1466 and the 0177
amendment).

The 11-28 retro priced 0171's cache guard at about 30 job-minutes per
full CI run, and 0198 (#917) was meant to win it back. Its timing box
(`tickets/done/0198`, line 73: Windows and macOS test legs within 1 minute
of 13.8 / 11.6) was never ticked.

Measured on 10 full `main` runs before (11-26 to 11-27) and 10 after
(12-02 to 12-04), all jobs: the mean went from 103.0 to 95.7
job-minutes, but #901 removed coverage (16.9) and added sonar (1.3). Net
of those, a full run went from 86.1 to 94.3, about 8 job-minutes worse.
The test legs did fall (Windows 19.8 → 16.1, macOS 16.6 → 13.8, Ubuntu
13.0 → 12.5). The new deps-cache job added 9.3 on average: it rebuilt cold in 3 of the 10 runs
(47208202063 37.8, 46949586513 31.9, 46968317821 11.6). Other jobs
rebuilt cold at times too (run 47240450954: tickets 10.0, no-std 9.8,
bench 14.8).

## Nick input

None.

## Scope

**In:**
- Find why the deps cache misses. Candidates: the key changes with
  `Cargo.lock` (engine pins move it), or eviction under the repository's
  10 GB cache limit (`gh api repos/ibasho-corp/visions-of-shuyi/actions/cache/usage`,
  and the mutants `--iterate` caches' share).
- Fix the cause found (a stabler key, a restore-keys fallback, or pruning
  the caches that crowd it out), within ADR-0117 §4's rule that a saved
  cache holds no private outputs.
- Re-measure 10 `main` runs against the 10 "before" runs above, all jobs,
  and tick or amend 0198's box in the Completion notes.

**Out (do not do):**
- Reverting 0171's guard.
- Changing the test legs themselves.

## Implementation steps

1. Read the deps-cache job and its key in `ci.yml`, and the rust-cache
   settings in the other jobs.
2. List the repository's caches by size and age; find which key the 3
   cold runs missed.
3. Fix it, extend `workflow_guard.rs` if the key's shape changes, and run
   the gates.
4. After merge, measure 10 full `main` runs and write the table in the
   Completion notes.

## Acceptance criteria

- [x] The Completion notes name the cause of the cold rebuilds, with the
      cache listing behind it.
- [ ] 10 full `main` runs after the fix average under 86 job-minutes net
      of sonar, or the notes say why not and what is left.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflow_guard.rs` if the key changes.

## Completion notes

### The cause: two of them, neither eviction

rust-cache's key is `v0-rust-<shared-key>-<OS>-<arch>-<env hash>-<lock hash>`,
and its restore key is the same without the lock hash. The deps-cache job's
logs (2026-12-04) show why each of the 3 cold runs built from nothing:

| Run | Leg | Key looked up | Lookup said | Why |
| --- | --- | --- | --- | --- |
| 46949586513 | ubuntu test, ubuntu bench | `…-7ec55000-aea11ba1`, `…-eb21f145-aea11ba1` | found `…-9c7f32b2`, full match: false | the lock hash moved |
| 47208202063 | windows test (and the others) | `…-Windows_NT-x64-fb22bb65-e490c18f` | found `…-fb22bb65-aea11ba1`, full match: false | the lock hash moved (0537 added a dependency to `crates/bots`) |
| 46968317821 | windows test | `…-Windows_NT-x64-00c7dc9e-aea11ba1` | No cache found | the env hash moved |

1. **A changed `Cargo.lock` or manifest rebuilt everything.** The job
   looked up its key with `lookup-only: true`. When only the restore key
   matched, rust-cache reported `cache-hit: false` and restored nothing,
   so every dependency was rebuilt (the 37.8 and 31.9 job-minute runs).
2. **The env hash depends on the runner image.** rust-cache hashes the
   version of *every* installed toolchain (`rustup toolchain list`), not
   only the one `rust-toolchain.toml` pins. GitHub rolls a new image out
   over days. Ubuntu's `20261129.15.1` preinstalls `stable` 1.100.1 beside
   the pinned 1.100.0 (env hash `7ec55000`). Its `20261122.9.1` has only
   1.100.0 (`eb21f145`). macOS (`3b7f5d56` / `8770fb79`) and Windows
   (`00c7dc9e` / `fb22bb65`) split the same way. A run on the other image
   had a different restore key, so there was no fallback at all (the
   11.6 job-minute run). It hits the consuming jobs too: a `test` leg on
   the other image misses deps-cache's save, and a `tickets` or `no-std`
   job misses its own registry cache. That is probably run 47240450954's
   cold jobs, though their logs were not read.

**Eviction was not the cause**, though the repository was over the cap:
11.05 GB in 82 caches on 2026-12-04. Every key that missed was new. By
prefix on `main`: `deps` 4,317 MB in 14 entries (half of them twins of
one lock hash, one per image), `export` 2,271 MB, the 12 other
rust-caches 80 to 461 MB each, `arm-none-eabi` 113 MB and the Playdate SDK
30 MB. The `mutants-iterate-pr*` and `playtest-reports-*` caches are under
1 MB each. The twin keys doubled `deps`' share. Once the key is stable,
the 7-day expiry should drop them.

### The fix

- `.github/actions/rust-toolchain` (new): `rustup show`, then it moves
  every toolchain except the active one out of rustup's `toolchains/`, so
  the key hashes the pinned toolchain alone. It moves the folders instead
  of running `rustup toolchain uninstall`. A rename is instant, while
  deleting a toolchain's files takes tens of seconds on Windows. Every job
  with rust-cache uses it in place of `run: rustup show`. That is 25
  steps across `ci.yml`, `mutants.yml`, `playtest.yml`, `long-run.yml`,
  `proptest-explore.yml`, `engine-watch.yml` and `story-kit.yml`.
  story-kit's package job keeps its own `rustup toolchain install` and
  adds the action before its cache.
- `deps-cache`: the lookup step no longer saves. On a miss, a second
  rust-cache step restores the newest cache under the restore key and
  saves under the new key on `main`. A lock change then rebuilds only the
  dependencies that changed. It restores only what this job saved, from a
  checkout without the private files, so ADR-0117 §4 still holds.
- `workflow_guard::cache_without_pinned_toolchain`, and the test
  `every_rust_cache_step_follows_the_pinned_toolchain` over every
  workflow: a rust-cache step with no rust-toolchain step before it in its
  job fails. Unit test: `a_rust_cache_before_the_pinned_toolchain_fails`.
  The key's shape is unchanged.

Expected effect: the 3 cold deps-cache runs cost 81.3 job-minutes over the
10 "after" runs, 8.1 a run on average. That is about the 8 a run by which
the full run got worse, so with them gone the net figure should land near
the 86.1 before #917. The first `main` run after this merge misses once on
every rust-cache, because the env hash changes to the pinned toolchain
alone.

### The re-measurement: not done here

Implementation step 4 and the second acceptance box need 10 full `main`
runs after this merge, so this PR can't hold them. **1473** takes them
over: measure 10 runs against the "before" table above, and tick or amend
0198's box. The second box stays unticked here for that reason.

Engine friction: none, no game code (`xtask` guard only).
