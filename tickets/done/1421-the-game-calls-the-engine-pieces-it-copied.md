---
id: "1421"
title: "The game calls the engine pieces it copied: Ask, text_cells, window_by_heights, pcm16_wav, the dice picks, panel and pool"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 1421 — The game calls the engine pieces it copied

## Context

The third engine-friction sweep (1397, 2026-11-27,
`docs/research/2026-11-27-engine-shaped-code-audit.md` §B) found game
code that does what an engine function at the pin (230080d) already
does. These need no engine work. Each item below names the game copy
and the engine function that replaces it. The audit checked the engine
side of every item.

## Nick input

None. Nothing the player sees changes. The HP bar's rounding would
change, so it is under **Out**.

## Scope

**In:**
- **Questions on the engine's `Ask`** (`shuyi_ui::widgets::Ask`:
  `yes_no`, `new`, `handle`, `view_with_keys`; the game already uses it
  in `screens/battle/shop.rs`):
  - the end-turn, restart and suspend prompts (`Mode::EndTurnPrompt`,
    `RestartPrompt`, `SuspendPrompt` in `screens/battle/mode.rs`);
  - the `question` closure and `QuestionView`
    (`screens/battle/mod.rs`, `screens/battle/view.rs:282`) and their
    two skins' painters;
  - the rewind list's `confirming` prompt (`screens/battle/rewind.rs`);
  - the lessons' end question (`end_focus`, `lessons_end_key` in
    `screens/battle/guide.rs`).

  The box still sits over the map where it does today. Leave
  `class_change/view.rs`'s own `QuestionView` alone unless it fits
  the same way.
- **`GlyphBuffer::text_cells`** in place of the private `cells` /
  `text_cells` copies:
  - `screens/battle/glyph/info.rs:44`
  - `screens/battle/glyph/shop.rs:216`
  - `screens/lead_select/glyph.rs:44`
  - `screens/save/glyph.rs:48`
  - `screens/save_import/glyph.rs:46`
  - the `class_change` copy, if it has one

  `screens/playdate.rs:79` takes the widths without a buffer: keep it
  if no buffer is at hand.
- **`ListCursor::window_by_heights`** in place of
  `stock_window_start` (`screens/preparations/glyph.rs:212`), as the
  rewind list does (`battle/glyph/rewind.rs`).
- **`shuyi_assets::audio::pcm16_wav(1, SAMPLE_RATE, s)`** in place of
  `sfx::wav_bytes` (`crates/tools/src/sfx.rs:743`) and its callers in
  `voice/synth.rs` and `voice_test.rs`. `cargo shuyi sfx --check` must
  still pass: the bytes must match the committed WAVs.
- **`RandomSource::index`/`pick`/`weighted_index`**:
  - in place of `roll_below(len) as usize` at
    `crates/core/src/worldmap/skirmish.rs:92,95,100`;
  - in place of the weighted growth pick in `progression.rs` `level_up`.

  These make the same draws (one `roll_below` each, the same
  cumulative rule). The replay and determinism tests are the proof.
- **`GlyphBuffer::panel(rect, &look, Some(title))`** in place of
  `paint_frame_sized`'s fill, box and title (`crates/ui/src/tips/glyph.rs:236`).
- **`shuyi_cli::pool::run`** for `bot_wins`' one thread per line
  (`crates/tools/src/bot_wins.rs:135`), with `pool::cores()` threads.
- **`content::font::text_width`** (`font.rs:76`) as a thin call of
  `shuyi_assets::lang::text_width`, if the widths it needs are at hand.
  Keep its signature, which has 53 callers.
- **`movement::area_tiles`** (`crates/core/src/movement.rs:484`) on
  `shuyi_core::threat::strike_area_from` (the centre removed).
  **Either order with 1180:** if 1180 is done, put it next to that
  ticket's adapters; if not, change only `area_tiles` and leave
  `attack_tiles` to 1180.

**Out (do not do):**
- `units.rs`'s `hp_fill`/`lit_fill` on the engine's `meter_fill`: the
  engine keeps one empty cell until full, so 99/100 HP would look
  different. That is a look change, not a refactor.
- Anything that needs an engine change (the sweep's other tickets,
  1400–1420).

## Implementation steps

1. Estimate first: about 250 production lines removed and 80 added
   (`engine-friction` step 1; the reference is the sweep's line counts).
2. Make each change above in its own commit, running the touched
   crate's tests after each.
3. Measure with `cargo xtask code-lines`.

## Acceptance criteria

- [x] `grep -rn "fn cells(text" crates/ui/src/screens` finds nothing
      except `screens/playdate.rs`, if kept.
- [x] `stock_window_start`, `wav_bytes`, `paint_frame_sized`'s hand
      box, `end_focus` and the battle's `QuestionView` are gone.
- [x] The battle prompts behave as before: the existing battle tests
      and snapshots pass, and changed snapshots are explained in the PR.
- [x] `cargo shuyi sfx --check` passes.
- [x] The replay and determinism tests pass unchanged (skirmish and
      level-up draws).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The existing unit, snapshot and replay tests cover these changes. Add
  a unit test only where a copy had a test of its own that the engine's
  function doesn't keep.

## Completion notes

Done, one commit per piece:

- **`Ask`**: 1185 merged first and put the same prompts on `Ask`
  (end turn, restart, suspend, the rewind's charge question, the
  lessons' end box with Left and Right kept from it). This branch's own
  version of those changes was dropped for 1185's when `main` was merged
  in. What this ticket still adds: the battle's `QuestionView` is gone.
  1185 had kept it and copied the `AskView` into it, so now
  `DialogView::Question` carries the `AskView` itself. Both skins paint
  its text and key line where they painted the old view, so the box
  sits over the map as before. `class_change`'s `QuestionView` stays:
  it wraps an `AskView` and adds the cost line.
- **`GlyphBuffer::text_cells`** in place of the private `cells` /
  `text_cells` copies:
  - `screens/battle/glyph/info.rs:44`
  - `screens/battle/glyph/shop.rs:216`
  - `screens/lead_select/glyph.rs:44`
  - `screens/save/glyph.rs:48`
  - `screens/save_import/glyph.rs:46`
  - the `class_change` copy, if it has one

  `screens/playdate.rs:79` takes the widths without a buffer: keep it
  if no buffer is at hand.
- **`ListCursor::window_by_heights`** in place of
  `stock_window_start` (`screens/preparations/glyph.rs:212`), as the
  rewind list does (`battle/glyph/rewind.rs`).
- **`shuyi_assets::audio::pcm16_wav(1, SAMPLE_RATE, s)`** in place of
  `sfx::wav_bytes` (`crates/tools/src/sfx.rs:743`) and its callers in
  `voice/synth.rs` and `voice_test.rs`. `cargo shuyi sfx --check` must
  still pass: the bytes must match the committed WAVs.
- **`RandomSource::index`/`pick`/`weighted_index`**:
  - in place of `roll_below(len) as usize` at
    `crates/core/src/worldmap/skirmish.rs:92,95,100`;
  - in place of the weighted growth pick in `progression.rs` `level_up`.

  These make the same draws (one `roll_below` each, the same
  cumulative rule). The replay and determinism tests are the proof.
- **`GlyphBuffer::panel(rect, &look, Some(title))`** in place of
  `paint_frame_sized`'s fill, box and title (`crates/ui/src/tips/glyph.rs:236`).
- **`shuyi_cli::pool::run`** for `bot_wins`' one thread per line
  (`crates/tools/src/bot_wins.rs:135`), with `pool::cores()` threads.
- **`content::font::text_width`** (`font.rs:76`) as a thin call of
  `shuyi_assets::lang::text_width`, if the widths it needs are at hand.
  Keep its signature, which has 53 callers.
- **`movement::area_tiles`** (`crates/core/src/movement.rs:484`) on
  `shuyi_core::threat::strike_area_from` (the centre removed).
  **Either order with 1180:** if 1180 is done, put it next to that
  ticket's adapters; if not, change only `area_tiles` and leave
  `attack_tiles` to 1180.

**Out (do not do):**
- `units.rs`'s `hp_fill`/`lit_fill` on the engine's `meter_fill`: the
  engine keeps one empty cell until full, so 99/100 HP would look
  different. That is a look change, not a refactor.
- Anything that needs an engine change (the sweep's other tickets,
  1400–1420).

## Implementation steps

1. Estimate first: about 250 production lines removed and 80 added
   (`engine-friction` step 1; the reference is the sweep's line counts).
2. Make each change above in its own commit, running the touched
   crate's tests after each.
3. Measure with `cargo xtask code-lines`.

## Acceptance criteria

- [x] `grep -rn "fn cells(text" crates/ui/src/screens` finds nothing
      except `screens/playdate.rs`, if kept.
- [x] `stock_window_start`, `wav_bytes`, `paint_frame_sized`'s hand
      box, `end_focus` and the battle's `QuestionView` are gone.
- [x] The battle prompts behave as before: the existing battle tests
      and snapshots pass, and changed snapshots are explained in the PR.
- [x] `cargo shuyi sfx --check` passes.
- [x] The replay and determinism tests pass unchanged (skirmish and
      level-up draws).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The existing unit, snapshot and replay tests cover these changes. Add
  a unit test only where a copy had a test of its own that the engine's
  function doesn't keep.

## Completion notes

Done, one commit per piece:

- **`Ask`**: the end-turn, restart and suspend prompts each get an
  `Ask::yes_no` from `Mode::ask`. `step_prompt` answers them, and
  `EndTurn` again still ends the turn. `DialogView::Question` carries
  the `AskView`, so the battle's `QuestionView` is gone. Both skins
  paint its text and key line where they painted the old view, so the
  box sits over the map as before. `map_menu::end_turn_question` had no
  callers left and is gone; its plural test now reads the text key.
  The rewind list's `confirming` is an `Option<Ask<bool>>`. The lessons'
  end box keeps an `Ask<EndAnswer>` (`EndAnswer::ask`) in place of
  `end_focus`, and `LessonsEndView` reads its answers and focus from
  the `Ask`'s view. Left and Right are kept from it: `Ask` moves on
  them, the old box didn't, and `ch01_lessons` checks that it doesn't.
  `class_change`'s `QuestionView` stays: it already wraps an `AskView`
  and adds the cost line.
- **`GlyphBuffer::text_cells`** replaces the copies in battle info,
  shop, lead select, save, save import and class change (`width`).
  `screens/playdate.rs`'s `cells` stays: most of its callers measure
  with `ctx.widths()` and have no buffer at hand.
- **`window_by_heights`** replaces `stock_window_start`. A fresh cursor
  with `KeepInView` makes the same window: the engine's "no empty room
  at the bottom" step can't move the start, because the copy already
  took the first start that fits. Its unit test went with it; the engine
  tests the rule.
- **`pcm16_wav`** replaces `sfx::wav_bytes`. The ticket's `cargo shuyi
  sfx --check` is the engine's `sfx` now; the game's check is `cargo
  xtask sfx --check`, and it passes: the bytes match the committed WAVs.
- **Dice**: the skirmish's three picks are `index`/`pick`, and
  `level_up`'s safety net is `weighted_index`. These make the same draws:
  `SimRng::roll_below(0)` draws nothing, and `pick` on an empty list
  draws nothing either. An empty pool used to panic; now it ends the
  spawning.
- **`panel`** replaces the tips' fill, box and title. A title too long
  for its box is now cut with `…`.
- **`pool::run`** plays `bot-wins`' lines on `pool::cores()` threads.
  Their order and the first error are as before.
- **`area_tiles`** is `threat::strike_area_from(.., &[(1, radius)])`
  copied without its centre. The engine always adds the stop tile, and
  a `TileSet` has no remove. 1180 is done, but no adapter of its is
  next to this, so only `area_tiles` changed.
- **Not done: `content::font::text_width`.** The widths it needs are not
  at hand. `CellWidths` holds an `Rc`, so it can't be a static in this
  `no_std` crate, and a thin call would copy the wide set on every one
  of its 53 calls. The ticket made this item depend on the widths being
  at hand.

Ticket 1215 has a dated line: `paint_sell`, which engine#3205 copies,
now uses `text_cells`, and the engine ticket still covers it.

No snapshot changed.

Friction: estimate 80 added, measured 74 (0.9×), under 2×. The code
is 166 lines removed, net −92. PR size: estimate about 600, measured
about 415 against `main` after the merge.

### For the Act 1 playtest (1064)

Nothing for the playtest: nothing the player sees or plays changes, and
the tests and snapshots show it.
