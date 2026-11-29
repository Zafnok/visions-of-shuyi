---
id: "0264"
title: "The game's storage test doubles on the engine's FaultyStorage"
type: infra
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0264 — The game's storage test doubles on the engine's FaultyStorage

## Context

The pin move of 2026-11-29 (`230080db` → `4a7b556f`, `docs/engine/pins.md`)
passed engine PR #667 (engine ticket 3258): `shuyi_ui::storage::FaultyStorage`,
behind shuyi-ui's `toy` feature. It is a `MemoryStorage` that fails the
operations it is told to (`failing_reads`, `failing_writes`,
`failing_deletes`, `failing_lists`, `failing_all`, one key with
`failing_key`, the writes past a budget, the nth write once with
`failing_write`, or `dropping_writes`), every failure
`StorageError::Backend` with one text (`with_error`, `"down"` at first).
A clone shares the entries (an `Rc`), so a test keeps a handle on what the
screen wrote (`memory()`). It replaced nine such doubles in the engine.

The game's tests keep five of their own, each a hand-written `impl
Storage`:

- `ReadOnly` in `crates/ui/src/screens/options/tests.rs` (around line
  587) and again in `crates/ui/src/screens/save/tests.rs` (around line
  463): reads nothing, refuses writes;
- `Flaky` in `crates/ui/tests/it/save.rs` (around line 557): a
  `MemoryStorage` whose suspend-slot write or whose deletes fail;
- `Refused` in the same file (around line 617): every call answers the
  web build's `localStorage` error text (ticket 1266);
- `FailsOnce` in `crates/ui/tests/it/save_import.rs` (around line 247):
  fails the first write of one key, then works.

`crates/ui/src/save_files/import.rs`'s `OtherProfile` and the Playdate's
`FileStorage` are production storages, not doubles: they stay.

## Nick input

None. Tests only; nothing a player sees changes.

## Scope

**In:**
- `crates/ui/Cargo.toml`: shuyi-ui's `toy` feature for the tests only
  (a `[dev-dependencies]` entry `shuyi-ui = { workspace = true, features =
  ["toy"] }`, which Cargo merges with the normal one). Check it adds no
  crate to `Cargo.lock` that `cargo deny` refuses (it is the engine's
  own feature: no new license).
- Each of the five doubles replaced by a `FaultyStorage` built to fail
  the same way: `ReadOnly` → `FaultyStorage::new().failing_writes()`
  (and `failing_deletes()` if the test deletes);
  `Refused` → `FaultyStorage::new().failing_all().with_error(REFUSED)`;
  `FailsOnce` → `failing_key(key)` with `failing_write(1)`, or the
  closest combination that fails that key's first write only; `Flaky`'s
  two switches → `failing_key(<the suspend slot's key>)` and
  `failing_deletes()`. The doubles and their `impl Storage` blocks go.
- A double whose test needs something `FaultyStorage` can't do (a `Send`
  storage, as the engine's own `crash_hook.rs` kept; a fault that turns
  off mid-test on a handle the screen doesn't own) stays, with a
  one-line comment saying why.

**Out (do not do):**
- Changing what any test asserts: each keeps its expected messages and
  states, except the error text where a test compared its own double's
  text (then it sets that text with `with_error`).
- The production storages (`OtherProfile`, the Playdate's
  `FileStorage`) and the storage conformance suite
  (`storage-conformance`).

## Implementation steps

1. `cargo shuyi docs FaultyStorage` and read its doc comment.
2. Add the dev-dependency feature; `cargo test -p trpg-ui` still passes.
3. Replace the doubles one file at a time, running that file's tests
   after each (`cargo test -p trpg-ui --lib screens::options`,
   `screens::save`, `--test it save`, `--test it save_import`).
4. **Measure** with `cargo xtask code-lines`: about 90 test lines
   removed and 10 added; no production line changes.

## Acceptance criteria

- [ ] `grep -rn "impl Storage for" crates/ui/src crates/ui/tests` finds
      only `OtherProfile` and any double kept with its reason.
- [ ] The tests of `screens::options`, `screens::save`, `it::save` and
      `it::save_import` pass with their assertions unchanged.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit and integration: the existing tests above, on the engine's double.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
