---
id: "1170"
title: "The Playdate front end on the engine's backend with the game's config start and skins"
type: feature
milestone: "Engine: carve"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["engine#2388", "engine#3096", "engine#3097"]
nick_input: setup
completed:
---

# 1170 — The Playdate front end on the engine's backend

## Context

The first friction sweep measured the Playdate front end at 1,735
production lines against 100 (`docs/engine/friction.md`, 1153,
ADR-0070). The 2026-11-01 audit confirmed that the platform loop,
storage, audio, stack and exporter have now shipped in the engine:
3010/3029 are at the game's pin; 3028 (PR #214) and the A/B button names
2410 (#215) shipped after it. The pin move of 2026-11-01 reached them; no
new feature implementation is needed for those pieces (but see
*Blocked again* below).

2026-11-17 friction sweep ([report](../../docs/research/friction-2026-11-17.md),
bucket B5 with 1180, 1207, 0173, 0182 and 1294): this is the next
Playdate ticket. Its three engine blockers (2388, 3096, 3097) and the
run report (3090) are done and pinned (`docs/engine/pins.md`, the
moves of 2026-11-05 and 2026-11-10); the ids stay as minimum revisions.
Meanwhile `crates/playdate` is about 5,200 lines (Rust and the shim)
and took 24 commits since 10-19, each one more copy the cutover must
carry. 1182 (frame-png's crank, ready and about 30 lines) folds in here:
see Scope. 2026-11-30: 1182 was done on its own first (its PR deleted
`--then-pad`, `Start::after`, `enum After` and the markers, and rewrote
the test as
`the_crank_step_in_order_with_the_buttons_opens_the_rewind_screen`);
what is left of it here is the check against the new keymap below. Speed tickets 1057, 1068 and 1078 land on code this ticket
disconnects; whether they wait for it is a ranking call (0182).

There is one real remaining engine prerequisite: the opt-in report a
shipped game keeps. Current `shuyi_playdate::Driver` has no replacement
for the game's loading-card/first-frame timestamps, slow bundle reads,
minute frame/stack report and bench-phase observations. Do not delete or
silently disable those to make this port fit. That report sat inside
engine 3011, a device research ticket for After MVP; the game/engine
boundary audit of 2026-11-03 split it into
[engine#3090](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/3090-the-playdate-backends-opt-in-run-report.md),
tested on the fake SDK and clock, so this ticket no longer waits for a
device run. 1175, 1203, engine 3010, 3029, 3028 and 2410 are done and at
the pin. Crash reports (engine 3076) and voice baking (3078) are absent
from the current game and are not prerequisites for preserving behavior
here.

The same audit found two more things this cutover must carry:
- **The system menu.** The game names its three Playdate system-menu
  entries in code (`trpg_ui::game::system_menu::SystemMenuEntry::ALL`,
  read by `crates/playdate/src/menu.rs` and `pd/entry.rs`). The engine's
  backend instead adds one item per `SystemMenu0`–`SystemMenu7` button the
  keymap's `playdate` table binds, titled by the text key
  `system_menu.<Action>`, and turns a choice into a press of that button.
  `assets/data/keymap.ron`'s `playdate` table binds `DangerZone`,
  `DialogueLog` and `Options` to `[]`, so after the cutover the menu
  would be silently empty.
- **Buttons let go in the system menu.** Since engine #260 (pin move
  of 2026-11-04) `Game::set_resumed` lets go of every held button on the
  first frame after a resume. The engine's `App` calls it on the
  system's `Resume`; the game's shim (`crates/playdate/shim/shim.c`)
  handles only `kEventInit`, so today a button held into the system menu
  and let go there stays held. The cutover makes the Playdate's
  `kEventResume` reach the engine's backend.
- **The allocator has drifted.** The game's `pd/allocator.rs` `dealloc`
  lacks the engine's null check, and the engine wraps its `SdkAlloc` in
  `shuyi_alloc_count::CountingAlloc` in debug builds (heap counts); one
  more reason not to keep running the copy.

**Blocked again, 2026-11-07** (found when a session started this
ticket, at pin `e2697683`); all three gaps below are closed and pinned
by the pin move of 2026-11-10 (engine #307 for 2388, #309 for 3096,
#335 for 3097). Two engine gaps, each with an engine ticket:
- **The look: engine#2388.** `shuyi_platform::OneBitLook` gives the
  backend's display a `PatternMap` only (`map: &PatternMap`;
  `shuyi-playdate`'s `display.rs` draws with `render_with` and
  `render_changed_with`). The game draws with inks
  (`onebit::render`, `InkShades`, game ADR-0074), and three of them have
  no pattern yet: `Dots`, `BlackEdged` (glyphs edged in white) and
  `Invert` (the cursor's rectangles). On the engine's backend the
  Playdate would lose them. 2388 adds them and proves a map draws what
  the inks draw, pixel for pixel; this ticket then builds that map over
  the Playdate palette for `OneBitLook` (2388's test spells it). No
  skin in `crates/ui` changes.
- **The export: engine#3096.** `shuyi export playdate` builds the
  `game` part's package, here the tool program `xtask`, with only the
  `playdate` feature, so it can't build `trpg-playdate` or turn on
  `private-assets` (or `bench`). 3096 adds a per-target `package` and
  `features` to `shuyi.ron`'s `export` part, and `--with <feature>`.
  After it this ticket names `trpg-playdate` there, with the features
  its build still needs: `bench` by `--with` for the measuring build,
  and `private-assets` only if the library still embeds art instead of
  reading it from the pack (below).

- **The load: engine#3097** (added by the retro of 2026-11-08, from
  reading the code). The engine's `Load<G>` is one `FnOnce`, and
  `shuyi-playdate`'s driver runs it in one update callback. This game's
  data alone took 15,351 ms on the device (1086), which is why its own
  front end loads in steps (`Boot`, ADR-0111). On the engine's backend
  the 10-second watchdog would end it again. 3097 lets a load run in
  steps over several callbacks; this ticket then gives it `Boot`'s steps.

What else the session checked, so the next one need not:
- **Storage:** `shuyi_playdate::storage::SdkStorage` keeps the game's
  format exactly (`<key>.ron`, `.ron.tmp`, `.ron.bak`, the same
  good-copy rule and the same move fallback), so an old save loads.
  Since engine #768 (3259, the pin move of 2026-12-01) it is
  `shuyi_ui::storage::KeyFiles` over the SDK's files with
  `RenameFallback::RemoveThenRename`: the protocol of
  `crates/playdate/src/storage.rs` (`good_backup`, `sweep`, the write
  order, `list`'s lone good `.bak`) written once in the engine for the
  desktop and Playdate storage, passing `conformance_suite` and
  `power_cut_suite`. The game's copy holds nothing the engine's lacks,
  so step 4 disconnects it whole and 1204 deletes it.
- **The pack:** the exporter always bakes one with the tool program's
  `GameTools::bake(Some("playdate"))` and moves it into the `.pdx` as
  `game.pack`; the game implements no `bake` yet, and its Playdate data
  is embedded by `crates/content/build.rs`. The load must read
  `shuyi_playdate::pack()` (the "pack adapter" of the steps below), with
  the one-bit pictures baked in it (`playdate_images`, or 1221's bake),
  and the bought art from the tool program's bundle.
- **The audio:** the exporter bakes what `GameTools::audio("playdate")`
  answers; the game implements no `audio` yet (1203's handoff: move
  `playdate_audio::jobs`'s selection there). Since engine #351 (3306,
  pinned 2026-11-10) the exporter asks for it through `bake`
  (`BakeInput::audio`), in the same run of the tool program that bakes
  the pack, and its own audio bake is gone; the baked-sound cache is the
  project's `target/shuyi/audio-v1`.
- **What the Playdate leaves out:** engine #350 (3304, pinned
  2026-11-10) lets the bake take an edition's content root, so a
  Playdate edition ships only its own files. If the Playdate's data
  comes from the baked pack after this cutover, leave out what
  `crates/content/playdate-bundle.txt` leaves out by a content root
  rather than a second list, or say in the completion notes why the
  list stays (ADR-0082).
- **The disclosure:** `shuyi.ron`'s `allowed_pack_entries` is empty
  ("no package holds a pack") and `allowed_files` lists no `audio/` or
  `music/` `.pda`: the Playdate's pack entries and baked files need
  their lines. Either order with 0180: if it is done, add them to
  `cargo xtask disclosure`'s sources and run it; if not, write them by
  hand, and 0180 generates them later.

The original ticket also promised deleting 754 lines of audio tooling
and 1,422 lines of exporter tooling, besides all platform modules/tests.
That cannot fit one PR. The concrete split is: 1203 independently adopts
audio baking first; this ticket makes the real backend/export cutover;
1204 removes retired SDK/storage sources, 1205 then removes retired
runtime audio/report helpers and verifies the physical frontend's
under-200-line target, and 1206 removes the retired exporter. They depend
on this cutover and remove only sources already disconnected here.

## Nick input

**Setup, only for the required device measurements:** connect Nick's
existing Playdate by USB, unlock it and leave it on its home screen;
use the installed SDK's console/device tools. If it cannot be connected,
keep the device acceptance pending. Simulator/link success is not a
startup measurement. No purchase, new account or gameplay sign-off.
Tests verify behavior; subjective startup/sound/save/menu feel goes to
1064 if this optional migration lands before that playtest.

## Scope

**In:**
- ~~Move the pin past engine 3090's merge if an open `engine-pin` PR has
  not (`engine-pin`, with its ledger/adoption review)~~ (done by the pin move of 2026-11-05); verify its
  report against the game's. The pin move of 2026-11-01 passed the others.
- `shuyi_platform::Start`/`shuyi_playdate::main!`, the game's existing
  loading card/data setup, one-bit look, saved settings and stack size.
  Use the engine's SDK, allocator, panic path, driver, storage and audio.
- **From engine #501 (3316, the pin move of 2026-11-18):** the load in
  steps goes through the engine's `App::load_steps`, so the game's own
  step loop (`pd/entry.rs`'s `Step::Load` and `Loading`) goes. A step
  that can report its units returns `Progress::Of { done, of }`, which
  draws a bar on the engine's card (the Playdate's display redraws it
  only when its filled part moves). The bar changes the card's look: ask
  Nick (`ask-nick`, the card with and without the bar) before reporting
  `Of`; without his yes, the steps report no count and the card looks as
  today. The loading report's card time (`report.rs`'s `card_shown`)
  stays.
- Wire the game's project/audio/bake adapters and library feature to
  `shuyi export playdate`; preserve selected Playdate music, 4x4 Bayer
  stretch/dither policy, data folder and menu/keymap semantics. A/B moved
  to East/West with 2410 in the pin move of 2026-11-01, with the target
  profile and the keymap's `playdate` table: keep them.
- Replace the public xtask build entry with a thin engine-export call
  where compatibility is needed. Disconnect the old plan/modules from
  compilation and execution here; no dead-code allow, no feature that
  still selects the obsolete runtime, no duplicate allocator/panic path.
- Delete the small obsolete heap/stack/pad/menu/picture/screen/text
  helpers and the old `pd/allocator.rs`, `pd/panic.rs` and
  `pd/game_stack.rs` as part of their cutover. Keep the game's card/start
  only where they still describe its actual loading look/configuration.
- Preserve reports/bench output through engine 3090's `RunReport` (on,
  with the game's `load-report.txt` file; phases on in the bench build)
  and compare real before/after startup and minute reports. The old
  bench's reference-render comparison and every-other-minute music pause
  (1055, 1047, both done) retire: the engine's one-bit speed tests prove
  the renderers equal. Retain Chapter 1 host/one-bit tests.
- The system menu from the keymap: bind `DangerZone`, `DialogueLog` and
  `Options` to `SystemMenu0`, `SystemMenu1` and `SystemMenu2` in
  `assets/data/keymap.ron`'s `playdate` table; rename the text keys
  `system_menu.danger_zone`/`dialogue_log`/`options` to
  `system_menu.DangerZone`/`DialogueLog`/`Options` in
  `assets/lang/en/ui.ron` and `assets-test/lang/test/ui.ron`; delete
  `crates/ui/src/game/system_menu.rs` and `crates/playdate/src/menu.rs`
  (about 75 production lines); make `Harness::system_menu`
  (`crates/ui/src/harness.rs`) press the `SystemMenuN` button, and keep
  the system-menu tests in `crates/ui/tests/it/playdate.rs` on it. Check
  that `cargo shuyi check-keys` accepts the table and that help, tips and
  lessons naming these three actions on the Playdate read as the system
  menu, through the keymap (the `keyboard-input` skill), not a raw
  button name.
- **From 1182 (folded in by the 2026-11-17 sweep):** delete the game's
  `--then-pad` option, `Start::after`, `enum After`, the loop after
  `script.play` and the three `engine-friction: engine#2540` markers in
  `crates/tools/src/game_tools.rs`; rewrite
  `the_crank_and_buttons_after_the_steps_open_the_rewind_screen` in
  `crates/tools/src/game_tools/tests.rs` on the engine's ordered steps
  (`--crank -30 --pad East`); fix any doc that names `--then-pad`.
  1182's steps and acceptance criteria are this ticket's, and this PR
  moves 1182 to `done/` with a line saying where it went. Doing both
  here also settles their either-order check: the crank/pad sequence
  and the help names are checked once, against the new keymap.

**Out (do not do):**
- Bulk deletion of disconnected files: 1204, 1205 and 1206 own the
  bounded cleanup. Record an exact file inventory for each; they must
  not later discover still-running code or remove unsupported behavior.
- Audio converter replacement (1203, done), voice clips (1048),
  sale packaging (1052), AI speed (1051), frame optimization (1057/1059),
  and changing the one-bit skins in `crates/ui`.

**After this ticket:** 1049 (one build per language, the `--lang`
option goes on `shuyi export playdate`, not the old exporter) and 1068
(heap measured through the engine's `SdkAlloc` and loading, not the old
`pd/allocator.rs`) wait on it.

**Either order with 1057 and 1059:** if they land first, verify the engine
keeps their measurements/behavior before disconnecting the old frontend;
otherwise update their ticket paths to the engine-backed frontend here.
The 1056 unwind-section fix is already in engine 3010's exporter.

**Either order with 1060:** if it is done, keep its lesson ticks and
placeholders for Danger Zone, Dialogue log and Options passing with the
new `SystemMenuN` bindings; if not, nothing to do here (1060 then reads
the bindings this ticket made).

**1182** is folded in (Scope). If a session did 1182 on its own first,
keep its ordered engine crank/pad regression and check the script and
help names against the new keymap/profile here.

**Either order with 1221:** if 1221 is done, the one-bit pictures
adapter starts from its `.meta` `convert` data and `ConvertSettings::make`
(engine#2245), or uses the engine's bake directly if it makes the same
files; if not, wire the adapter to `playdate_images` as now, and 1221
moves it.

**Either order with 1227:** if 1227 is done, `crates/playdate/src/start.rs`
already calls `PlatformFacts::builtin("playdate")` (engine#3091): keep
that call, or the engine backend's own facts; if not, keep whatever
`trpg_ui::platform::playdate_facts` call the new start still needs, and
1227 replaces it.

## Implementation steps

1. Capture the current device/Simulator package inventory, old save,
   button/chord/menu behavior, audio cues and startup/minute reports.
   Read 1203's bake adapter and engine 3090's `RunReport`.
2. ~~Move the pin past engine 3090's merge~~ (done by the pin move of 2026-11-05). Wire the engine-backed library/start
   (`shuyi_playdate::main!(start, stack_bytes = …, report = …)`), context
   and one-bit pictures/pack adapter. Keep SDK ownership in the engine.
   Test after each step; never ship a silent temporary audio backend.
3. Switch actual device and Simulator builds to `shuyi export playdate`.
   Preserve private-art feature policy and the current music selection.
   The old xtask module becomes unreferenced for 1206, not a fallback.
4. Disconnect legacy SDK/storage/audio/report modules and obsolete Cargo
   dependencies/features. Route preserved reports through the engine.
   Move the system menu onto the keymap (Scope) and delete its two files.
   Move only still-relevant game-specific host tests to the new path;
   engine-owned storage conformance and power-cut suites remain run at
   the pinned engine revision, retaining 1196's guarantees.
5. Load the saved pre-port file with the same bundle/data id. Measure
   real startup and minute behavior against step 1/ADR-0070. Record
   pending device evidence honestly; build-only evidence cannot check it.
6. Give 1204–1206 exact retired-source inventories and update build docs,
   friction/boundary ownership and downstream ticket paths.

Expected size: about 250–350 added integration lines, about 75 removed
with the system menu's two files, and small wiring removals, planned under 1,900 changed lines including tests/docs and the
ticket move, plus about 30 removed and a small test rewrite from 1182
(under 2,000 in all). Bulk source deletion is explicitly owned by 1204–1206.

## Acceptance criteria

- [ ] Actual device/Simulator packages use the engine backend/exporter;
      old SDK/allocator/panic/driver/audio/storage/report modules and old
      exporter are unreachable from Cargo and the public build command.
- [ ] A save made before the port loads afterward with the same data
      folder and format; engine storage conformance/power-cut tests run
      at the pin, including rename refusal and torn writes from 1196.
- [ ] A/B help, input/chords, crank notch, menu actions, cues/volumes,
      selected music and one-bit image policy agree with the baseline.
- [ ] Required loading/read/minute/stack/bench evidence remains available
      through engine 3090's report. Real device startup to title is no slower than
      baseline; before/after measurements are in the completion notes.
- [ ] The system menu lists Danger Zone, Dialogue Log and Options from
      the keymap's `SystemMenu0`–`2`, and each does what it did;
      `crates/ui/src/game/system_menu.rs` and `crates/playdate/src/menu.rs`
      are gone, and the `crates/ui/tests/it/playdate.rs` menu tests pass.
- [ ] A button held when the system menu opens and let go in it is not
      held after the game resumes (`Game::set_resumed` on
      `kEventResume`, engine #260).
- [ ] 1182's criteria pass: `cargo shuyi frame-png r.png --playdate --pad "DpadDown East" --wait 0.1 --pad "DpadLeft East" --wait 0.1 --pad East --wait 0.1 --pad East --crank -30`
      shows the rewind screen, `--then-pad` is rejected, and no
      `engine-friction: engine#2540`, `--then-pad`, `Start::after` or
      `enum After` remains in `crates/` or current docs.
- [ ] The exact retired-source lists are assigned to 1204–1206; the final
      physical under-200-production-line frontend criterion is in 1205.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Host: existing applicable Chapter 1/start/skin tests, old-save load,
  input/help/menu mappings (system menu through `SystemMenuN` presses)
  and audio schedule comparisons.
- Integration: real device/Simulator export and runtime report, plus
  authoritative engine storage conformance/power-cut suite at the pin.

## Completion notes

*(Filled in by the session that completes the ticket: pin, baseline and
runtime evidence, retired-file inventories, deviations and follow-ups.)*
