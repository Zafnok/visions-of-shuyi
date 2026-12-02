---
id: "0780"
title: "Decide: whether scripts set and test story flags"
type: design-decision
milestone: M6 Story & dialogue
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-01
---

# 0780 — Decide: whether scripts set and test story flags

## Context

Found by the engine pin move of 2026-12-01 (`4a7b556f` → `81ff016f`,
issue #928), reading engine PR #763 (engine ticket 2140). The engine now
lets a `.dlg` file declare story variables (`@var $met_hedda false`), set
them (`@set $met_hedda = true`, for example in one reply's reaction) and
test them (`@if $met_hedda`, `@if hollis and not $paid`). They are kept
in the save as `shuyi_core::story::StoryState`.

The game has the other half already, unused:

- `Campaign.flags` (`crates/core/src/campaign.rs`, about line 365, a
  `BTreeMap<String, bool>`, saved).
- Camp events read it: a `CampEvent`'s `flags` must all be set
  (`crates/core/src/camp.rs`, about line 51).
- The world map's places read it: `NodeCondition::Flag(..)`
  (`crates/core/src/worldmap.rs`, about line 320).
- Nothing in the game sets a flag but tests and the debug menu's test
  world map (`test_skirmishes`, `crates/ui/src/flow.rs`, about line 425).

Today every reply of a `.dlg` choice rejoins the scene and sets nothing,
and `@if` takes one character id (who is there, ADR-0055). The writer's
guide and cheat sheet (0765; `assets-private/story/cheat-sheet.md`,
*Conditions: there are no flags or variables*, and `writers-guide.md`,
*A choice sets nothing*) say so, and 0765 left adding them as Nick's
question. Nick's list in 0766 asked the writer's kit to expose "var
names, flags". The pin move keeps the game refusing `@var`, `@set` and
`@if <test>` with an error naming ADR-0055 (`parse_dlg` and
`story_steps` in `crates/content/src/dialogue.rs`), so no script can use
them by accident before this is decided.

This is a design question (does a player's choice in talk, or in battle,
change later scenes?), so it is Nick's. The engine work is done; the
game's side is about 250 lines once he answers.

## Nick input

**Decision**, asked with the `ask-nick` skill: options from real games
plus "describe your own", each worded as a player situation with an
example (Nick follows those better than abstract rules), several rounds
if needed.

1. **Do replies set flags that later scenes read?** The situation: in a
   camp talk the player picks one of two replies to a companion; does a
   later scene, chapters on, remember which? Options to show:
   - No: a reply changes only the next few lines, as in the Fire Emblem
     GBA games, where what later chapters check is who was recruited and
     who survived.
   - Yes, remembered and called back: Fire Emblem: Three Houses (replies
     in talks and at the monastery are remembered), Mass Effect (choices
     called back many hours later).
2. **Do battles set flags too?** The situation: a village on the map is
   saved, or an enemy commander is spared instead of killed; does a later
   scene or a camp event know? (Fire Emblem's villages and side
   objectives; 0069 decided villages appear only as a story race, so ask
   what else a battle might record.)
3. **Do flags show anywhere to the player?** A log or codex (Mass
   Effect's codex, Three Houses' support records), or only in what is
   said later?

## Scope

**In:**
- The `ask-nick` rounds until the three questions are answered.
- The answers recorded in `docs/design/`: the rules where they fit
  (camp events and the world map's places are in `world-structure.md`,
  battle scenes in `battle-scenes-and-recruitment.md`), with a row in
  `docs/design/README.md`; any story part (which scenes may set or read
  which flags) in the private repository's `story/design/`, as 0069
  split its answer (`content-change` skill).
- If the answer is yes to 1 or 2: a build ticket (`write-ticket`), in the
  `07xx` block, `blocked_by` this one, whose steps are, as a start:
  - `Campaign.flags` becomes the engine's `StoryState`; an old save's
    `flags` are read as `$<name>` booleans, with a new `SAVE_VERSION`
    (ADR-0039);
  - `parse_dlg` keeps the declarations `engine::parse_dlg_file` already
    reads, and the pin move's refusal goes (`story_steps` and the
    `refused` errors, about 40 lines removed);
  - scenes play with `DialoguePlayer::with_story` (`crates/ui/src/dialogue.rs`,
    `crates/ui/src/cinematic/talk.rs`), and the scene's
    `story_changes()` are applied to the campaign where its `@dies` are
    (`FlowScreen::play`, `crates/ui/src/flow.rs`);
  - camp events' `flags` and the world map's `Flag` places are checked
    against the declared booleans (an unknown name is a content error);
  - ADR-0055 amended (`@if` takes a test as well as a character id);
  - `assets/dialogue/README.md` and the writer's cheat sheet and guide
    document the three lines (the private files through
    `content-change`);
  - if battles set flags (question 2), how a battle's file names them;
  - its estimate, about 250 lines added.

**Out (do not do):**
- Writing or rewording any line of dialogue, or choosing which scenes
  set flags: dialogue writing is paused until a human writer is hired
  (0766, AGENTS.md rule 3).
- Building anything (the build ticket above).
- Any engine change (the engine's side is done).

## Implementation steps

1. Read `docs/design/world-structure.md` (camp events, the world map),
   `battle-scenes-and-recruitment.md`, ADR-0055, and the engine's
   `shuyi-dialogue` skill (`@var`, `@set`, `@if <test>`).
2. Prepare the three questions as player situations with the real-game
   options above, each with a "describe your own".
3. Ask Nick (`ask-nick`), round by round, until each is answered.
4. Record the answers and his words in `docs/design/` (and the private
   `story/design/` for any story part), with the README row.
5. If yes to 1 or 2, file the build ticket (`write-ticket`); check the
   chain both ways (`grep -rn "flags\|story variable" tickets/open`),
   naming it in 0773 (the writer tooling lane) if the writer's kit must
   show the flags.
6. `cargo xtask ticket-lint`.

## Acceptance criteria

- [x] The three questions answered by Nick, his words quoted in
      `docs/design/`, with a row in `docs/design/README.md`.
- [x] If yes to 1 or 2, a build ticket filed and `blocked_by` this one.
- [x] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Completion notes

Asked Nick with an options page (an example camp reply and a later
scene that changes with the option picked) and the question pop-up, one
round:

1. Replies: "we can keep it rather open ended while the writer is still
   being worked out. So right now im of the opinion yes, it should
   remember, but the impact might be small like just a conditional, or
   huge like whole quests decided by things". Recorded as: remembered,
   with an impact from a line to a whole side quest, left to the writer;
   not branching routes (still deferred).
2. Battles: "I think C could be cool but for now we can do B since it's a
   small lift to track this". Recorded as: a won battle remembers houses
   standing, optional enemies beaten, bosses who got away; choices in the
   middle of a battle are an open sub-question.
3. Shown to the player: A, only in what is said later.

Recorded in `docs/design/battle-scenes-and-recruitment.md` (*What the
story remembers*), with pointers in `supports.md` (a support's reply may
be remembered, still never changes the rank) and `world-structure.md`
(side quests may open or close on it), and a row in
`docs/design/README.md`. No story part: which scenes remember what is
the writer's, so nothing went to the private `story/design/`.

Follow-up: **0781** (build), `blocked_by` this one; a dated line in
**0773** (the writer's preview switches wait for its lane rule).

*The agent's reading* (Nick may veto): a camp event that only appears for
an earlier reply needs no "closes" reminder, since camp events are
extras; a side quest that can close because of one keeps the usual
reminder once discovered.

### For the Act 1 playtest (1064)

Nothing for the playtest: a decision; no scene uses story variables
until the writer writes them.
