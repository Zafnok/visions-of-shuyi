---
id: "1469"
title: Two private content tests fail with the bought art checked out
type: bug
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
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

- [x] Both named tests pass with the art checked out (the command's output
      in the notes).
- [x] `cargo doc -p trpg-content --no-deps` finishes with no warning on
      `demo_layers`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The two existing tests, run with the art.

## Completion notes

- **Cause:** the tests, not the art. `tiny_tales.ron`'s units part names
  `defector`, a character of the content's `characters.ron`; the art and
  the content come from the same private checkout, so no build has one
  without the other. Both tests built their bundle from
  `bundle::layers_with`, which with `--features private-assets` lays the
  real art over a content that isn't the game's (none, or a folder with
  one palette), and the art's check then fails.
- **Fix:** `private_content.rs` gets `without_the_checkout(content)`, the
  build's layers with that content but without the checkout's bought art
  (`assets-private/game` and `assets-private/test`), and both tests use it.
  Their meaning is unchanged: a build without the checkout has no art
  either, and the layering test is about the content over `assets/`.
- **Run with the art** (`cargo test -p trpg-content --features
  private-assets --test it private_content::`):

  ```
  test private_content::without_the_content_new_game_starts_the_test_chapter ... ok
  test private_content::a_file_in_the_content_replaces_the_assets_file_at_its_path ... ok
  test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 88 filtered out
  ```

  Without the feature they pass too (2 passed, 72 filtered out).
- **`cargo doc -p trpg-content --no-deps`:** failed with two
  `unresolved link to demo_layers` warnings (`bundle.rs:40` and `:152`):
  `demo_layers` exists only in the demo edition, the `demo-bundle` feature
  and tests. Both are now plain code, as `playdate_layers` beside them is;
  the doc builds with no warning.
- No follow-up tickets.

Nothing for the playtest: tests and doc comments only.
