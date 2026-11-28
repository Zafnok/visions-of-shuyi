---
id: "1289"
title: Tests reach a battle through one Harness call and read its text from the view
type: infra
milestone: Later
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["1237"]
nick_input: none
completed: 2026-11-28
---

# 1289 — Tests reach a battle through one Harness call and read its text from the view

## Context

From the [retro of PRs #616-#735](../../docs/research/retro-2026-11-17-prs-616-735.md)
(T19). The UI tests reach the Quick Battle by typing its key script, and
they count the presses. When #726 added one Confirm press at the start
of a battle, it touched 80 files, 62 of them tests. On main (58176da0),
`"Down f Left f"` still appears 36 times in 20 files of `crates/ui`,
and a `fn quick_battle…` is defined in 15 files. Behavior tests also read the
drawn frame through local `shows`/`row` helpers (25 and 23 copies), so a
narrower panel breaks tests that never meant to check the look, against
AGENTS.md rule 8.

`BattleView::shows` (`crates/ui/src/screens/battle/view.rs:377`) already
reads the view. But it is `#[cfg(test)]` (`view.rs:304`), so the
integration tests in `crates/ui/tests/it` can't call it.

Two open tickets cover nearby work. **1237** adds `tests/it/support.rs`
with one `quick_battle()`, still a key literal, and moves the banner and
help asserts in `battle.rs` onto the view. **1214** swaps the cell
helpers for the engine's frame readers (engine#3204). This ticket does
the part neither covers. The press count lives in one Harness method
that reads the battle's state. And text that the battle view carries
gets read from the view.

## Nick input

None. Tests only; nothing a player sees changes.

## Scope

**In:**
- `Harness::to_quick_battle`, `Harness::dismiss_battle_start`,
  `Harness::quick_battle`, `Harness::battle_view` and
  `Harness::battle_shows`, plus `BattleScreen::takes_map_input`.
- `BattleView::texts`/`shows` (and the sub-view `texts`) built under the
  `harness` feature as well as `test`.
- Every `"Down f Left f…"` script in `crates/ui/src` and
  `crates/ui/tests` goes through the new methods.
- In `battle.rs`, `language.rs`, `controller.rs`, `split_keys.rs` and
  `threat.rs` under `tests/it`: asserts on text the battle view carries
  move from the cell `shows` to `h.battle_shows`.
- Expected size: about 70 production lines (Harness about 55, battle
  screen about 10, `cfg` lines). About 400-800 test lines changed,
  mostly removed.

**Out (do not do):**
- Frame text helpers whose asserts stay on cells. 1214 replaces them
  with the engine's readers.
- Look tests and snapshots. They keep reading cells (1290 crops them).
- The pad path (`tests/it/playdate.rs`'s `quick_battle_on_the_playdate`)
  and story battles (`skip_scenes`, the `chNN_*` tests). A
  `new_game_to_first_battle` helper waits until a third copy shows up.
- `crates/tools/src/game_tools/tests.rs` and the `crates/ui/README.md`
  example. They test `frame-png --keys` scripts as text.
- A lint against new local helpers.
- Speeding the tests up (0128).

**Either order with 1214:** if 1214 is done, the cell helpers are
already `h.shows(..)`; move the battle-view asserts from that call. If
not, delete a local `shows` once none of its calls are left. 1214 then
converts what remains.

## Implementation steps

1. **Battle state.** Near `notes_open` (`screens/battle/mod.rs:807`),
   add `pub fn takes_map_input(&self) -> bool`. It is true when
   `self.mode` is `Mode::Idle { .. }`, `self.queue` is empty and no
   tip or lesson box is up. Check `banner()` (`:739`) and
   `notes_open()` for the rules they already use. Either order with
   1291: if it is done, ask its `Guide` for the boxes.
2. **View text outside unit tests.** Change `#[cfg(test)]` to
   `#[cfg(any(test, feature = "harness"))]` on `impl BattleView`
   (`view.rs:304`) and on `note_texts` (`:383`). Do the same for the
   `texts` blocks in `view/{forecast,guides,info,progress,rewind,shop}.rs`
   and for `widgets::menu::english` (`widgets/menu.rs:19`).
3. **Harness** (`crates/ui/src/harness.rs`, after `path()`, `:341`). Add:
   - `to_quick_battle(&mut self) -> &mut Self`: asserts the title is on
     top, presses `Down f` (Quick Battle), asserts
     `["title", "game_flow", "preparations"]`, then presses `Left f`
     (`Fight!`) and asserts `["title", "game_flow", "battle"]`. It uses
     the right-handed keys that every caller has today; say so in its
     doc.
   - `dismiss_battle_start(&mut self) -> &mut Self`: before each press,
     returns if the top screen is `battle` and `takes_map_input()`.
     Otherwise it presses Confirm (`f`). After 8 presses it panics with
     `self.snapshot()`. It never counts panels, so a new start panel
     changes no caller.
   - `quick_battle() -> Self`: `with_layout(RIGHT_HANDED)`, then the
     two calls above.
   - `battle_view(&self) -> Option<BattleView>` (as `tests/it/playdate.rs:471`
     builds it) and `battle_shows(&self, text) -> bool`, which is false
     with no battle (`#[cfg(feature = "harness")]` or `test`).
4. **Callers.** Replace every script from
   `grep -rn "Down f Left f" crates/ui/src crates/ui/tests`. A helper
   that sets something up first keeps its setup and then calls the
   methods: `debug_view.rs`, `map_zoom.rs`'s skin, `split_keys.rs`'s
   rebinding, the setup in `src/map_view/playdate/tests.rs:485`, and
   `battle.rs`'s `quick_battle_objective`, which stops after
   `to_quick_battle`. Delete each `quick_battle` that becomes
   `Harness::quick_battle()`, including 1237's in `support.rs`.
   Harness's own tests (`harness.rs:538-590`) use the methods too.
   `title_cinematic.rs:538` keeps its `z` (skip) and then calls the
   methods. `profiles.rs:447` is a profile menu, not the Quick Battle:
   leave it. `map_skin.rs`'s timed `SCRIPT` (line 36) may keep its keys
   if a timed step table can't call the methods; say why in a comment.
5. **Text from the view.** In the five files in **In**, turn
   `shows(&h, x)` into `h.battle_shows(x)` when the battle view carries
   `x` (banners, objective, tips, lessons, menus, forecast, info,
   message, help). Keep a cell read only when the test checks how the
   text is drawn, and add a comment saying so. Menu lines in `texts()`
   are English: a `language.rs` assert on a translated menu label reads
   `battle_view()`'s menu labels directly.
6. **Measure** with `cargo xtask code-lines` and `cargo xtask pr-size`.

## Acceptance criteria

- [x] `grep -rn "Down f Left f" crates/ui/src crates/ui/tests` finds
      only `to_quick_battle` in `harness.rs`, `profiles.rs`'s profile
      menu, and any timed step table kept with a comment (step 4).
- [x] `grep -rnE "^fn quick_battle\(" crates/ui/tests` finds nothing.
- [x] A Harness unit test shows that `dismiss_battle_start` reaches
      `Mode::Idle` with the cursor on the lord, both from the objective
      page and from the `PLAYER PHASE` banner. Another shows that it
      panics with no battle on the stack.
- [x] `tests/it/battle.rs` and `language.rs` define no local `shows`, or
      every remaining call has a comment saying why it reads cells.
- [x] The same tests pass and none is removed
      (`cargo test --no-fail-fast`).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `dismiss_battle_start` and `takes_map_input` in `harness.rs`'s
  tests.
- Integration: the existing `tests/it` tests, unchanged in what they
  check.

## Completion notes

- `BattleScreen::takes_map_input` (browsing, nothing queued, no
  playback or EXP page, no tip or lesson box) and the Harness's
  `to_quick_battle`, `dismiss_battle_start`, `quick_battle`,
  `battle_view` and `battle_shows`. The battle view's `texts`/`shows`
  (and the sub-views' and `widgets::menu::english`) build under the
  `harness` feature too. Deviation from step 2: the `texts` blocks moved
  into one module, `screens/battle/view/texts.rs`, listed as test
  support in `shuyi.ron`'s `check_text`, because `check-text` skips only
  `#[cfg(test)]` code and read the widened blocks as screens reading
  data names. `BattleView::texts` now also lists a tip's
  instruction lines (`how`), which it had left out.
- Every Quick Battle key script in `crates/ui` goes through the methods;
  1237's `support::quick_battle` and the local copies in `battle.rs`,
  `language.rs`, `threat.rs` and `controller.rs` are gone. Helpers that
  set something up first kept their setup and were renamed so none is
  a `fn quick_battle(` any more (`skinned_battle`, `grid_battle`,
  `quick_battle_with`, `quiet_quick_battle`, `test_language_battle`).
- In `battle.rs`, `language.rs`, `controller.rs` and `split_keys.rs` the
  asserts on battle text read `h.battle_shows`; `split_keys.rs`'s local
  `shows` is deleted. A few asserts read the view's parts directly: the
  menu header (sword and uses), the spell list's `+1 use` suffix and the
  forecast's two names, which the frame drew on one row. `threat.rs` had
  no cell text asserts.

Deviations:

- `battle_shows` panics when another screen (a scene, the rewind list)
  is over the battle, instead of answering from a view that isn't on
  screen; that caught six asserts that would have passed for nothing.
  Those, the title's help in `controller.rs` and the test language's
  short weapon name (the skin picks it for the width it draws) keep
  reading cells, each with a comment.
- `sessions.rs` keeps its keys with a comment: it drives the engine's
  recording Harness (`Core`), which has none of this game's methods.
  `map_skin.rs`'s timed `SCRIPT` keeps its first steps for the same
  reason the ticket allowed. `profiles.rs` is the profile menu, as the
  ticket said.
- The Playdate unit-test helper keeps its 3 s wait after
  `to_quick_battle` (its snapshot is of that moment). The two tip tests
  in `controller.rs` and `battle.rs` that check the start tip waits for
  the start panels still press through them by hand, since
  `dismiss_battle_start` closes a tip too.

Nothing for the playtest: tests only, nothing a player sees changes.
