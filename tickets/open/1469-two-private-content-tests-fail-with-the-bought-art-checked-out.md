---
id: "1469"
title: Two private content tests fail with the bought art checked out
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1469 — Two private content tests fail with the bought art checked out

## Context

From the retro of PRs #846–#956
([`docs/research/retro-2026-12-04-prs-846-956.md`](../../docs/research/retro-2026-12-04-prs-846-956.md),
reader 2's F5, bucket *Code structure and the content pipeline*).

0460's Completion notes (`tickets/done/0460`, lines 207–211) record under
"Seen, not fixed" that with the art checked out,
`private_content::without_the_content_new_game_starts_the_test_chapter`
and `private_content::a_file_in_the_content_replaces_the_assets_file_at_its_path`
fail: `tiny_tales.ron`'s unit `defector` is not a character without the
content. No ticket was filed (AGENTS.md rule 2). Only 0160 and 0460 name
these tests, and `crates/content/tests/it/private_content.rs` hasn't
changed since #676. CI runs with `art: "false"`, so it never sees this.

The same reader saw #898 report that `cargo doc -p trpg-content` fails on
`main` on the `demo_layers` links (`crates/content/src/bundle.rs:40` and
`:152`), also with no ticket.

## Nick input

None.

## Scope

**In:**
- Reproduce both tests with `cargo shuyi private-assets` and the art
  (`--features private-assets`), and fix the cause: the test's layers,
  or the art's `tiny_tales.ron` units part, whichever is wrong.
- Check `cargo doc -p trpg-content --no-deps`; fix the broken links if it
  still fails.

**Out (do not do):**
- Turning on art in CI (0177).

## Implementation steps

1. Check out the private repository with the art; run
   `cargo test -p trpg-content --features private-assets --test it private_content::`.
2. Fix the failing tests' setup or the data; keep both tests' meaning.
3. Run `cargo doc -p trpg-content --no-deps` and fix any broken
   intra-doc link.

## Acceptance criteria

- [ ] Both named tests pass with the art checked out (the command's output
      in the notes).
- [ ] `cargo doc -p trpg-content --no-deps` finishes with no warning on
      `demo_layers`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The two existing tests, run with the art.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
