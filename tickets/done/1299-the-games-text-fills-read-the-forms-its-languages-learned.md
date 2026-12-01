---
id: "1299"
title: "The game's text fills read the forms its languages learned at load, and parse nothing on a frame"
type: infra
milestone: M1 Engine
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["1285"]
nick_input: none
completed: 2026-11-30
---

# 1299 — The game's text fills read the kept forms

## Context

The engine pin move of 2026-11-18 passed engine PRs #499 (engine ticket
2266, the engine's ADR-0131) and #503 (2268, ADR-0132). A `Lang` now
learns each text's form when it loads (plain, a message with its parse
kept, or not a message), `Lang::form_in` and `Lang::data_form_in` hand it
out (`shuyi_assets::message::Form`), and the engine's `Ctx` key fills
(`text_with`, `text_styled`, `label`, …) read it and never parse. A
message's walk now borrows its values, so a select and a `{name}` copy
nothing into a `String`.

The game gets #503 at the pin, but not #499: its own fills take text it
already holds, so each call goes through `Form::of`, which parses a
message (a plural, a select) every time it is filled:

- `crates/ui/src/words.rs`'s `Words::text_with` (`Lang::text_in`, then
  `tips::fill_values`);
- `crates/ui/src/tips.rs`'s `fill_text`, `fill_styled` and
  `fill_values` (`shuyi_ui::text::fill`, `fill_styled_with`,
  `fill_values`);
- `crates/ui/src/profiles.rs`'s numbered name (`fill_values`).

The engine keeps a fill from a `Form` crate-private (`text::fill_form`),
so a game can't fill a form it got from `form_in` without the engine's
`Ctx`.

1285 measures the Playdate bench after engine 3219 (plain text fills
without a parse); this ticket follows it with its numbers.

## Nick input

None.

## Scope

**In:**
- Measure first: parses per frame in the bench scenarios (`cargo shuyi
  bench`; the engine's `parse-count` feature is tests-only, so count in a
  test through the Harness, or read Callgrind's `Message::parse` share on
  the Playdate's `battle-cursor-sweep`).
- Where a `Ctx` is at hand, fill by key through the engine's `Ctx` key
  fills, not `Words::text_with` plus `fill_values`.
- Where it isn't (views built from `Words`), fill from `form_in` /
  `data_form_in`. This needs a public fill from a `Form` in `shuyi-ui`:
  **ask Nick before filing that engine ticket** (`engine-change`, "ticket
  and follow-up"), then block this ticket's rest on it.
- If the measure shows the parses cost under about 1% of a Playdate
  frame, say so with the numbers, and do only the `Ctx` part.

**Out (do not do):**
- Changing any text or what it fills to.
- The game's dialogue scripts (`.dlg`), which aren't screen text.

Estimate: about 60 production lines changed at the call sites, no new
modules.

## Implementation steps

1. Count the parses per frame of the bench scenarios as they are (a
   test through the Harness that counts with the engine's `parse-count`
   feature on, or Callgrind).
2. Move each fill that has a `Ctx` onto its key fills.
3. For the rest, ask Nick about the engine ticket; once it is merged and
   pinned, fill `Words::text_with` and the tips from `form_in`.
4. Measure again; update `docs/targets.md`'s table if the bench moved.

## Acceptance criteria

- [x] Every text fills byte for byte as before (the existing text, tip
      and words tests unchanged).
- [x] The count of parses per frame before and after, in the completion
      notes; zero after the load in the battle scenarios, or the reason
      a fill still parses.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a fill through the kept form equals the fill of the held text.
- Integration: a Harness frame of a battle parses nothing after the load.

## Completion notes

- **Measured first, at the pin (`4a7b556`): no bench frame parses a
  text.** A test plays each `bench/` scenario as `cargo shuyi bench` does,
  on the colour targets and the Playdate, and counts `Message::parse`
  with the engine's `parse-count` feature (turned on for `trpg-tools`'
  tests alone). Parses after the load and the first frame, per scenario:

  | scenario | frames | parses (desktop) | parses (Playdate) |
  | -------- | -----: | ---------------: | ----------------: |
  | battle-idle | 60 | 0 | 0 |
  | battle-attack | 384 | 0 | 0 |
  | battle-enemy-turn | 598 | 0 | 0 |
  | battle-cursor-sweep | 106 | 0 | 0 |
  | options-menu | 110 | 0 | 0 |
  | dialogue-portrait | 304 | 0 | 0 |

  The load parses about 8,000 (7,960 to 8,811): the counter is live, and
  one fill of a plural through `Words::text_with` counts 1. The held-text
  fills (`Words::text_with`, the tips' fills, the numbered profile name)
  only parse a text with a plural or a select in it, and none of those is
  on screen in these scenarios: the strike numbers, the banner, the side
  panel and the menus are plain `{name}` texts, which `Form::of` reads
  without a parse. So the parses cost 0% of a Playdate frame, under the
  ticket's 1%, and only the `Ctx` part was done.
- **The `Ctx` part:** the two fills that held a `Ctx` and filled through
  `Words::text_with` (the fighter's strike numbers on the plate, in
  `screens/battle/stage/glyph.rs` and `screens/battle/playdate/stage.rs`)
  now fill by key (`ctx.text_with`). Every other `Words::text_with` is in
  a view built from `Words`, with no `Ctx`. The numbered profile name
  (`profiles.rs`) has one but must stay English whatever the player's
  language, which `Ctx::text_with` isn't; it runs once when the title
  asks, not each frame, so it is left as it was.
- **No engine ticket:** with no parse on a frame, a public fill from a
  `Form` in `shuyi-ui` isn't worth asking Nick for. If a later screen puts
  a plural or a select on screen each frame, the new test fails and names
  the scenario; that is when to ask.
- 1285 read the options menu's and the dialogue line's numbers as parses
  of messages with values; at this pin they parse nothing, so what is left
  of their rise since #732 is something else (inside the Playdate's
  budget for the options menu; the dialogue line is in *Over budget* with
  1248, the one-bit drawing).
- Tests: `a_fill_by_key_equals_the_fill_of_the_held_text`
  (`crates/ui/src/screen.rs`: every UI key in English and the test
  language, each name given a value, fills the same by key as from the
  held text) and `no_bench_frame_parses_a_text_after_the_load`
  (`crates/tools/src/game_tools/tests.rs`). The bench doesn't move (two
  plain fills), so `docs/targets.md` is unchanged.
- Engine friction: the ticket's estimate of about 60 lines was for the
  whole; once the measure ruled out the `Form` half, 2 lines for the two
  call sites, measured 2.

Nothing for the playtest: no text changes, and no rule was decided.
