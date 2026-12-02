---
id: "1448"
title: "The workspace's clippy.toml takes the engine's guards: no system clock in the loop, every pretty RON ends lines with LF"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1448 — The workspace's clippy.toml takes the engine's guards: no system clock in the loop, every pretty RON ends lines with LF

## Context

Found by the engine pin move of 2026-12-01 (`4a7b556f` → `81ff016f`,
issue #928), reading engine PRs #711 (engine ticket 3576) and #713
(3575). The engine's `clippy.toml` now has `disallowed-methods` for:

- `miniquad::date::now` and `macroquad::time::get_time`: the system's
  time can jump; the loop's one clock is the frame clock.
- `ron::ser::PrettyConfig::new`, `ron::ser::to_string_pretty`,
  `ron::ser::to_writer_pretty`, and `ron::options::Options::`
  `to_string_pretty`, `to_writer_pretty` and `to_io_writer_pretty`:
  `ron`'s own configs end lines with the system's line end, CRLF on
  Windows. `PrettyConfig::default` is a trait's method no entry can
  name, so the engine's one writer pins the line end of any config.

The game's root `clippy.toml` has only its two `allow-*-in-tests` lines
(`crates/core/clippy.toml` replaces it for the rules crate, with its own
bans). The game reads neither clock today. Its pretty RON writers:

- `crates/tools/src/lettering.rs` (`ron_text`, about line 156):
  `PrettyConfig::default()` with `.new_line("\n")`;
- `crates/tools/src/voice/files.rs` (`sent_text`, about line 176):
  `PrettyConfig::new()` with `.new_line("\n")`;
- `crates/ui/src/settings.rs` (`ShuyiSettings::to_ron`, about line 620,
  the settings file): `PrettyConfig::new()` with no line end, so on
  Windows the settings file ends lines with CRLF while the engine's
  profiles and key files now end them with LF.

The engine's helper, `shuyi_assets::ron::to_string_pretty`, is
`#[doc(hidden)]`: it names `ron`'s type, so the engine's semver doesn't
cover it (engine ADR-0119). The game keeps its own, about five lines.

## Nick input

None.

## Scope

**In:**
- The eight `disallowed-methods` entries in the root `clippy.toml`, with
  reasons in the game's words (`allow-invalid = true` on an entry only if
  clippy warns for a crate that links neither `macroquad` nor `ron`).
- One helper that writes pretty RON ending lines with `\n` whatever its
  config says, with the one `#[expect(clippy::disallowed_methods, reason
  = ..)]`, in a crate both `trpg-ui` and `trpg-tools` link: `trpg-ui`
  itself (it depends on `ron`, and `trpg-tools` depends on it);
  `trpg-content` has `ron` only as a dev-dependency.
- The three writers above call it.
- A test that `ShuyiSettings::to_ron`'s text has no `\r`.

**Out (do not do):**
- `crates/core/clippy.toml` (unchanged: the rules crate has no RON
  writer and no clock).
- `ron::to_string` and other compact writers (they write no line ends).
- Any engine change.

## Implementation steps

1. Estimate: about 25 lines (eight entries, the helper, three call
   sites) and 10 test lines.
2. Check the writers' paths and lines first: `grep -rn
   "PrettyConfig\|to_string_pretty\|to_writer_pretty" crates`.
3. Add the entries to `clippy.toml`, each with its reason.
4. Write the helper (a `PrettyConfig` in, `.new_line("\n")` applied,
   `ron::ser::to_string_pretty` called once), and its expectation.
5. Point the three writers at it. If ticket 1449 has landed, its
   deletion of `crates/tools/src/lettering.rs` has taken that writer
   away: skip it. Whichever of the two lands second drops its edit
   there.
6. The settings test, in `crates/ui/src/settings.rs`'s tests.
7. Run clippy on the whole workspace (`run-gates`) and fix every finding
   by calling the helper; never `#[allow]` one.

## Acceptance criteria

- [ ] `grep -rn "PrettyConfig::new\|ser::to_string_pretty" crates` finds
      only the helper.
- [ ] The settings test (`to_ron` has no `\r`) passes.
- [ ] Clippy refuses `ron::ser::to_string_pretty` outside the helper (try
      it once, say so in the PR).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the settings file's text has no `\r`; the helper's text with a
  config that asks for `\r\n` has none.
- Property: none.
- Snapshot / integration: none (clippy is the guard).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
