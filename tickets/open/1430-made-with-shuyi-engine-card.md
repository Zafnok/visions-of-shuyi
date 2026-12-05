---
id: "1430"
title: "The game shows the engine's \"Made with Shuyi Engine\" card, the story preview doesn't, and the credits name the engine"
type: feature
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["engine#3279"]
nick_input: none
completed:
---

# 1430 — The game shows the engine's "Made with Shuyi Engine" card, the story preview doesn't, and the credits name the engine

## Context

Nick asked for an opt-out "Made with Shuyi Engine" card at the start of
every game made with the engine, and for Visions of Shuyi to show it
(the engine's `docs/decisions.md`, *2026-11-28: games show a "Made with
Shuyi Engine" card unless they turn it off*).

- engine#2874 draws the engine's logo and the card's pictures.
- engine#3279 shows the card before a game's first screen, for 2 seconds
  or until a press, on the window and the Playdate. It never shows
  headless, when a session record plays, or under `cargo shuyi run
  --watch`. A game turns it off with `Start::no_intro()`.

The card is on by default, so the game shows it as soon as its pin
passes engine#3279, with no code of its own. This ticket checks that it
sits well in the game's start, turns it off where it doesn't belong, and
credits the engine.

The game's start is `trpg_ui::start::start` (`crates/ui/src/start.rs`):
`Card::text(title)` while the files arrive, then the title screen, which
shows the crash notice after a crash (1245). The story preview
(`crates/story-preview`, `trpg_ui::story_preview::start`) is a writer's
tool built on the same `when_files_arrived`.

## Nick input

None. The question is answered (the engine's decision of 2026-11-28).
What is left to judge by playing goes on the Act 1 playtest's checklist
(1064): whether 2 seconds of the card before the title feel right.

## Scope

**In:**
- **The pin.** The first step moves the pin past engine#3279
  (`engine-change` §7), or waits for the open `engine-pin` PR that does.
  The pin review reads engine#3279's `Behaviour:` line.
- **The game's start keeps the card:** `trpg_ui::start::start` doesn't
  call `no_intro`. The order is the engine's card, then the game's
  loading card (`Card::text(title)`) if the files are still arriving,
  then the title, with the crash notice as before.
- **The story preview turns it off:** `trpg_ui::story_preview::start`
  calls `.no_intro()` on its `Start`. A writer opening a scene shouldn't
  wait 2 seconds each time.
- **The credits name the engine:** an entry in `assets/data/credits.ron`,
  group `Software`, not hidden: title "Shuyi Engine", its source
  `https://github.com/ibasho-corp/shuyi-engine`, license `MIT OR Apache-2.0`,
  and the author as the engine's root `README.md` names its authors.
  Check the test that matches `THIRD_PARTY_ASSETS.md`'s rows against the
  credits (`trpg_content::credits`): if it wants a row for every entry
  too, add the engine's row there.
- **The game's docs** say the start's order: the comment at the top of
  `crates/ui/src/start.rs`, and the design doc of the title and the
  boot, if one describes the start (`docs/design/README.md` finds it).

**Out (do not do):**
- The engine's card itself, its time, its pictures, where it shows
  (engine#3279, engine#2874).
- A studio or publisher card of the game's own.
- Changing the loading card, the title screen or the crash notice.
- Turning the card off in any other build of the game (the web, the
  Playdate, a demo): every build the player gets shows it.

## Implementation steps

1. Move the pin past engine#3279, or rebase on the `engine-pin` PR that
   does.
2. `crates/ui/src/story_preview.rs`: `.no_intro()` on the `Start` it
   builds.
3. `assets/data/credits.ron`: the engine's entry (Scope), and its
   `THIRD_PARTY_ASSETS.md` row if the test asks for one.
4. The comment in `crates/ui/src/start.rs` and the design doc (Scope).
5. Play a kept session record (`cargo shuyi run --session`) and run the
   tests that play the kept records: they pass unchanged, since the card
   never shows on playback.
6. Add the checklist line to the completion notes under `### For the Act
   1 playtest (1064)`.
7. Run the `run-gates` skill.

## Acceptance criteria

- [ ] The pin is at or past the engine commit that closed engine#3279.
- [ ] `trpg_ui::story_preview::start`'s `Start` has `intro` off (a unit
      test reads it); `trpg_ui::start::start`'s has it on.
- [ ] The credits screen lists Shuyi Engine under Software (its snapshot
      test updated to show it).
- [ ] The tests that play kept session records pass with no record
      re-recorded.
- [ ] The completion notes have the Act 1 playtest checklist line.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two starts' `intro` (on for the game, off for the story
  preview); the credits load with the engine's entry.
- Property: none.
- Snapshot / integration: the credits screen's snapshot; the kept
  session records' playback tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
