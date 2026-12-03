---
id: "1095"
title: A beast army with its own Beast Phase
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["0087"]
nick_input: answer-first
completed: 2026-12-02
---

# 1095 — A beast army with its own Beast Phase

## Context

Nick's storefront-hook search (2026-11-16, five research rounds) ended on
legendary beasts hidden at the bottom of dungeon delves and fought as a
raid. The chain is 0085–0088, 0772, 1091–1099 and 1275–1281. This ticket
is the first brick of the beast fights: **a beast is a third army,
hostile to everyone, with its own Beast Phase**. Several tiles and
breakable parts come next (1096), then aiming at a part (1097) and what a
broken part leaves (1098). The first real beast is 1280's.

**The rules come from 0087's answers** in `docs/design/beasts.md`
(*The beast in battle*) and `turn-structure.md` (*Sides and phases*).
0087 decided (2026-11-30): **the Beast Phase comes after the Enemy
phase** (`Player → Enemy → Beast → Other`); the beast is hostile to every
other faction and they to it, so in a three-way lair fight the rival
column and the beast fight each other; **no turn limit and no retreat**
(Nick: "we can keep it uncapped"), so the retreat this ticket once
sketched is gone. The story's
framing is decided by 0087 and recorded in the private repository's
`story/design/` (ticket 0772); nothing of it goes in this repository.

**What the game does today:**

- **Factions** (`crates/core/src/unit.rs` ~:25): `Player`, `Enemy`,
  `Ally`, `Neutral`. `Faction::is_hostile_to` (~:39, ticket 0302) makes
  Enemy hostile to Player and Ally; Neutral is hostile to nobody.
  `is_allied_to` (~:49) feeds heal targets.
- **Phases** (`crates/core/src/battle.rs`, module doc ~:12 and `Phase`
  ~:533): `Player → Enemy → Other`, `Phase::ALL`, `Phase::of(faction)`,
  `Phase::next`. `end_phase` (~:3682) ends the turn when the phase *is*
  `Other` (`if self.phase == Phase::Other`); `start_phase` (~:3704)
  readies the phase's units, burns out tiles, expires effects and brings
  reinforcements; a phase with no units is skipped. Design:
  `docs/design/turn-structure.md`, *Sides and phases* and *Exact
  sequence*.
- **Outcome** (`judge` ~:3753): `Rout` is won when no `Enemy` is left;
  `DefeatUnit` when that unit is defeated. `flee` (~:3792) moves every
  `Enemy` left into `fled` with `Event::Fled`. Unit EXP (`award`
  ~:3814) matches on the faction (`Enemy | Neutral` get nothing).
- **The AI** (`crates/core/src/ai.rs`, module doc ~:1–30): `next_command`
  "works in any phase"; its targets are the units `is_hostile_to` the
  actor, so a faction hostile to everyone attacks everyone with no new
  AI code. `may_use_arts` (`crates/core/src/art.rs` ~:434) matches on the
  faction. Movement, the danger zone and threat arrows
  (`crates/core/src/movement.rs`, `danger_zone`, `threats_at`) work from
  `is_hostile_to` too.
- **Content** (`crates/content/src/battle.rs`): `RawEnemy.faction`
  (~:194) is `Enemy` or `Ally`; `BattleLoader::faction` (~:974) refuses
  any other.
- **The screen** (`crates/ui`): `ai_phase()` (`screens/battle/mod.rs`
  ~:1382) plays every phase but the player's with
  `screens/battle/ai_phase.rs`; the banner (`banner.rs` ~:60,
  `battle.banner.*_phase`), the phase colour (`glyph.rs` ~:515), the
  faction's colour (`units.rs` `faction_color` ~:11), its name
  (`panel.rs` `faction_name` ~:15), the sprite outline
  (`map_view/sprite/units.rs` `outline_color` ~:34), the Playdate's
  inks (`map_view/playdate/units.rs` ~:145), the scene's text
  (`map_view/scene.rs` `unit_text` ~:251), the rewind's "phase ended"
  line (`rewind.rs` ~:442) and an effect's "until … phase"
  (`skills.rs` ~:264) all match on `Faction` or `Phase`.
- **The bots** (`crates/bots/src/persona.rs` ~:164, ~:281, ~:434) count
  "enemies" as `u.faction == Faction::Enemy`; `playtest.rs` ~:119 gives
  each AI phase a `BaselineBot`.

## Nick input

**Answer first:** ticket 0087 (decided 2026-11-30, above). Nothing else
is asked here. Verified by tests, `cargo shuyi frame-png` pictures in the
PR and the bots; what is left to judge by playing goes in the Completion
notes for the playtest of the first beast fight (1280).

## Scope

**In:**

- **Core** (ADR-0004: state changes only through a `Command` and its
  `Event`s):
  - `Faction::Beast`, hostile to every other faction and not to itself
    (Neutral too: 0087's starting rule), allied to nobody else.
  - `Phase::Beast`, in `Phase::ALL` after Enemy, before Other (0087). `Phase::of(Faction::Beast)`, `next`,
    and `end_phase` ending the turn after the **last** of `Phase::ALL`
    instead of naming `Other`.
  - Every match on `Faction` or `Phase` handles the new arm: EXP
    (`award`: a beast gets none), `may_use_arts` (0087's starting
    rule: yes, a beast is a boss), `judge` (*starting rule*:
    `Rout` counts only `Enemy`; a beast fight is a `DefeatUnit`), and
    `flee`.
- **Content:** `faction: Beast` on a battle file's unit entry (the
  checks in `BattleLoader::faction`: a beast is never a green unit and
  carries no items). A test battle,
  `assets-test/battles/test_beast.ron` (on `maps/test_small.map`): the
  test army, a few `test_brigand`s and one single-tile beast built from
  an existing generic template (`test_frost_elemental`), so the three
  sides fight. Its row in `assets-test/README.md`.
- **UI:** the Beast Phase is an AI phase (`ai_phase()` already covers
  it): its banner (`battle.banner.beast_phase`), its colour, the beast
  faction's colour (a new `UiColor::Beast`, with its name in
  `assets/data/palette.ron` and every palette in `assets/data/palettes/`),
  its name (`battle.faction.beast`), the sprite outline, the Playdate's
  one-bit look (a look of its own, not the enemy's inverted ink: it must
  read apart from the enemy on one bit), the scene's text (`beast`), the
  rewind and "until" lines. UI text in `assets/lang/en/ui.ron` (and the
  test pack `assets-test/lang/test/`); other languages through
  `cargo shuyi lang-status` as usual.
- **The bots:** "enemies" in `persona.rs` become the units hostile to the
  player (`is_hostile_to`), and the Beast Phase gets a `BaselineBot` in
  `playtest.rs`. If 1180 is done, the same through the engine's playtest
  command's targets instead; if not, 1180 keeps the hostility rule.
- **Docs:** `battle.rs`'s and `ai.rs`'s module docs (`turn-structure.md`
  already has the Beast Phase, from 0087).

**Expected size** (ADR-0092, ADR-0101): about 350 production lines
(core ~150, content ~40, UI and skins ~120, bots ~40) and 500 of tests,
about 1,200 changed lines with docs and the ticket. Comparable: 0513
(green units' own items), a faction-wide rule through the same files.

**Out (do not do):**
- Beasts covering several tiles, parts and breaking them (1096).
- The glowing next part, the part bar, the beast's combat picture (1097).
- What a broken part leaves, materials (1098, 1099).
- Steal the Turn in the Beast Phase: **either order with 1094**. If 1094
  is done, the stolen move works when a beast's blow is parried (a test
  here); if not, 1094 handles `Phase::Beast` (a line in 1094 says so).
- The hunt, the delve and the lair (1277–1281); a beast in a story
  chapter.
- A Beast Phase tip or lesson (guide text waits for the writer, 0766).

## Implementation steps

1. Read 0087's answers in `docs/design/beasts.md`, then the files in
   *Context*. `grep -rn "Faction::\|Phase::" crates --include=*.rs`
   lists every match to extend; the compiler finds the exhaustive ones,
   the grep finds the `==` comparisons (`persona.rs`, `flee`).
2. Core: the faction, its hostility table (extend the 4×4 table test in
   `unit.rs` ~:503 to 5×5), the phase and the turn's end, the arms. Write the starting rules in `battle.rs`'s module doc as
   *Claude's starting rule* with an example.
3. Content: the faction in `RawEnemy`, its checks,
   `test_beast.ron`.
4. UI: the colour, texts, banner, skins; snapshots and pictures.
5. Bots: hostility, the Beast Phase's player; run `cargo xtask playtest
   test_beast` and the Act 1 bots to check nothing else moved.
6. Docs.

## Acceptance criteria

- [x] In `test_beast`, a turn runs Player → Enemy → Beast → Other: `Event::PhaseStarted { phase: Beast }` comes in its
      place, and a turn with no beast left skips it (core tests).
- [x] The beast attacks a player unit and an enemy; an enemy attacks the
      beast (core tests on `next_command`).
- [x] The danger zone and threat arrows count the beast (tests through
      `danger_zone` and `threats_at`).
- [x] A save made in the Beast Phase loads back into it (a save test).
- [x] Older saves load unchanged (a save fixture test).
- [x] `cargo shuyi frame-png` pictures of the Beast Phase banner and of
      the beast on the map, in the glyph, picture and Playdate looks.
- [x] `cargo xtask playtest test_beast` ends with each bot's result in
      the PR; the Act 1 bots' numbers don't move.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: hostility and alliance for every pair, phase order and skips,
  the turn's end, EXP, `judge`, content checks.
- Property: in random battles with a beast (the random-play tests of
  `legal.rs`), a turn never passes without a phase starting, and no
  command lets a unit attack a unit of its own faction.
- Snapshot / integration: the banner, the scene's text with a beast, the
  three skins; the save round trip; the bots on `test_beast`.

## Completion notes

Done (2026-12-02).

- **Core:** `Faction::Beast`, hostile to every other faction (Neutral
  included) and they to it, allied to nobody else (5×5 truth tables).
  `Phase::Beast` in `Phase::ALL` after Enemy; `Phase::next` walks
  `Phase::ALL`, and `Phase::ends_turn` (the last of it) ends the turn in
  `end_phase`, which no longer names `Other`. EXP (`award`: none),
  `may_use_arts` (yes), `judge` (unchanged: `Rout` counts `Enemy` only)
  and `flee` (a beast never flees) handle it, with the starting rules in
  `battle.rs`'s module doc with a lair example. `ai.rs`'s module doc says
  the beast needs no AI code of its own (its targets are by hostility).
- **Content:** `faction: Beast` on a battle file's unit entry; a beast falls
  at 0 HP (no `defeat`), carries no items and is no raider; it may be an
  objective's unit to defeat (`DefeatUnit` accepts an enemy or a beast).
  `assets-test/battles/test_beast.ron` (three brigands and a level-5
  `test_frost_elemental` beast against the test army, `Rout`) and its
  README row.
- **UI:** `UiColor::Beast` (`beast` in `palette.ron` and every palette:
  violet on PC themes), `battle.faction.beast`, `battle.banner.beast_phase`,
  `battle.until.beast`, `battle.rewind.phase_ended.beast` (English and the
  test pack), the phase banner's colour, the sprite outline, the scene's
  `beast`, and the Playdate's own look: white-edged letters on a dark
  grey (75 %) tile, `map_beast_tile`/`map_beast_letters`, listed in the
  one-bit map's `distinct` tiles.
- **Bots:** `persona.rs`'s fallen foes, `record.rs`'s "move toward the
  fight" and `measures.rs`'s damage dealt and kills count every unit
  hostile to the player; the Beast phase gets a `BaselineBot` in
  `playtest.rs` (and in `tests/baseline.rs`'s recorder). 1180 is not done:
  its Context already keeps the hostility rule.
- **Tests:** core (`battle/tests/beast.rs`: turn order, skips, arrival,
  whose phase, who fights whom, EXP, arts, rout, defeat-the-beast, flight,
  and a property test over random battles, now with a beast in about half,
  that ending a phase always starts one and nobody fights its own or a
  non-hostile unit), AI (`next_command`: the enemy attacks the beast, the
  beast attacks the enemy and a player unit, a neutral unit attacks the
  beast), danger zone and threats, a save made in the Beast phase, content
  checks, the scene's text, the Playdate look and HP line, the bots on
  `test_beast` (finish, replay identically, the beast fights a brigand,
  the phase comes after Enemy).

**Deviations.**

- `TimedEffect::debuff_until` takes whether the battle has a beast. A
  debuff on an enemy ends at the start of the slot after the Enemy phase;
  with the new slot that read "until Beast phase" in every battle, beast or
  not. With no beast on the map or to come, the Beast slot is always
  skipped, so the debuff ends at the start of the Other slot: the same
  moment, and the same text as before.
- `persona.rs`'s rout goals and rout progress (~:281, ~:431) stay
  `Faction::Enemy`: they track what wins a rout, and a rout counts enemies
  only (the starting rule). Everything about danger, kills and approach
  counts hostility.
- Steal the Turn (1094) isn't done: its own line already says it handles
  `Phase::Beast`.
- The debug glyph sampler's palette page (`crates/ui/src/debug.rs`)
  fits 65 colours, 13 rows of swatches. With `beast` the palette has 61,
  so the test's "a spare row" check became "room for four more colours"
  (`PALETTE_HEADROOM` 65, the real limit, still guards the clipping).
- The Playdate's beast letters reuse the enemy's ink (`map_enemy_letters`,
  white-edged black): only the tile, `map_beast_tile` (75 % dark), is new.

**Checks.** `cargo xtask playtest test_beast --bot all --runs 10`: casual,
normal and hardcore win 10/10 (median 2 turns; the beast mostly kills the
brigands for them: a test battle, not a tuned one), and the baseline
finishes. The Act 1 bots' reports for ch01 to ch05 (all four bots, 20 tries
each) are identical to `main`'s but for dates and timings. Pictures:
`docs/screenshots/1095-*.png` (the banner and the beast on the map in the
glyph, picture and Playdate looks).

**Size.** Estimate 150 production lines (the match arms of 0513's
faction-wide change, and the ticket's own 350 as the ceiling); measured 77
added (`cargo xtask code-lines`): under 2×. PR size about 1,000 lines.

**Follow-up.** None filed from this ticket. `main` was red when this
branch was rebased (#962's `NodeKind::Delve` missing from
`crates/tools/src/game_tools/scene.rs`): not this ticket's, proposed as
its own fix.

### For the Act 1 playtest (1064)

Nothing in Act 1 has a beast, so nothing changes there. These starting
rules wait for the first beast fight's playtest (1280):

- **Neutral units and the beast fight each other** (a villager in a lair
  attacks the beast, and it them).
- **A beast gains no EXP and may use Combat Arts and actives**, like an
  enemy boss, without being marked a boss (it isn't worth a boss kill's
  extra EXP unless its battle file says `boss: true`).
- **A rout counts only the enemy army**: with the rival column dead the
  battle is won, the beast still standing. A beast fight is "defeat the
  beast" (`DefeatUnit`; a beast must then be a character to name).
- **A beast never flees**: when a defeat-the-boss fight with fleeing
  leftovers is won, the column's soldiers run and the beast stays.
- **A beast always falls at 0 HP** (a battle file can't make it retreat or
  go down), carries no items and burns no houses.
- **Looks**: violet for the beast's side on the PC themes (Earthy
  `#b07cd8`, Moonlit `#c070ff`, Painterly `#c47ae8`, Parchment `#6a2a90`),
  in its banner, name, outline and HP frame; on the Playdate a dark grey
  tile with white-edged letters, apart from the enemy's lighter grey.
