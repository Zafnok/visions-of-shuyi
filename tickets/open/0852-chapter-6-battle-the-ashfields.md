---
id: "0852"
title: "Chapter 6 battle: The Ashfields, map, units, places and balance"
type: content
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0748", "0509", "0013", "0070", "0071", "1007", "1008", "0319", "0324", "1070", "0323", "0608", "0516", "0517", "0520", "0523"]
blocks: ["1064"]
nick_input: none
completed:
---

# 0852 — Chapter 6 battle: The Ashfields

## Context

**Element states** (2026-12-01, 0085, `docs/design/magic.md`, *Element
states on tiles*): from Chapter 5 on, a battle may use every element
decided so far, with starting tile states and elemental enemies. Either
order works: built after 1444, this battle takes them itself (1442's
table says which, and 1091, 1439 and 1441 must be done); built before,
1444 adds them.

Act 1, Chapter 6, from `docs/story/outline.md`:

- **Story battle:** "The Ashfields": crossing a burnt plain between two armies, with echoes (fire elementals) and battle notes ("Echoes of Vael: weak to frost, drink fire").
- **Objective:** get everyone to the Brennish lines, one by one, by 0319's escape objective, its exit named on the objective line (0324, `exit_name`); no turn limit, the pressure comes from reinforcement waves (0069, `turn-structure.md`, *Escape*).
- **Recruits:** Oriel Mast (`battlemage`, Sorcerer, tier 2), who deserts to the party.
- **New in this chapter:** elemental enemies (echoes) and battle notes (`magic.md`).

0803 built Chapter 1 the same way (map, units, triggers, a winning
replay, a difficulty run); this ticket does it for Chapter 6, from its
beat sheet and script (0748). The balance comes from the bots: 0509's
`cargo shuyi autobalance` tunes the enemies until the persona bots land
in their bands (`docs/design/playtest-bots.md`), and 0013 has settled
the number scale first. It is the first escape map the personas play, so
it waits for 0516, which makes their scoring prefer leaving by the exit
to standing on it, and for 0517, which keeps Casual from wandering once
the enemies are gone. As a world-map chapter it needs the world map (1007) and its skirmishes (1008), the new battle rules (0319), and the Act 1 world map's data (1070), whose story-battle node it fills in.

The new faces and combat pictures are 0070's picks; the scene and battle
music is 0071's.
0070 picked **Oriel**: a generator face with greying hair and stubble, and Shironejiya's court mage `m_s_mage_middle_m01` at 1.25× with his hair recoloured grey. Generator faces are built by Nick in the Character Generator from a parts list this ticket gives him (Nick, 0070: the agent's pasted generator mockups aren't reliable); Shironejiya pictures come from <http://hi79.web.fc2.com/material/monster_s/> and carry that site's credit text (`look-and-feel.md`, *Fighters with no Tiny Tales art*).

**From 1071 (2026-11-09):** a guarding fixed skirmish on the way to a
story battle is fought by every player, so the chapter tests and the
bots' arrival army fight it first (`crates/bots/src/arrival.rs`, 1071's
Completion notes). If 1090 has built *The Burnt Mill* by then, Chapter 6's
recorded playthrough is made with the army that won it; if not, 1090 does
that part.

**Since 0160** the game's battles, maps, chapters, scripts and data are
in the private repository's `content/` (`assets-private/content/`,
ADR-0117): this ticket's changes to them go through the
`content-change` skill, a pull request there first, then this
ticket's, which moves `assets-private.rev`.

## Nick input

None. No check after merge (Nick, 2026-10-21: he checks only design and
the full Act 1 playtest, 1064). Verification is by tests, `cargo shuyi
frame-png` pictures of the map in the PR and the bots' reports. Levels,
enemy counts, map size and turn counts are *the agent's starting values*
("for the chapter tickets", the outline), tuned by the bots; list them
in the Completion notes for 1064's checklist. A design question the
docs don't answer (a rule, not a number) goes to Nick with `ask-nick`
before building.

## Scope

**In:**
- **The map** `assets/maps/ch06.map` with the bought tilesets
  (ADR-0052 auto-tiling) and its glyph look; the tiles the battle needs.
- **The battle** `assets/battles/ch06.ron`: player slots
  (Preparations from Chapter 2 on), enemies from templates and named
  units, the objective, reinforcements and triggers the beat sheet
  calls for (talk, map areas, turn starts, boss and fall lines),
  `music: Cue(..)` from 0071, a seed.
- **The chapter** `assets/chapters/ch06.ron`: its scenes in order,
  `next: Some("ch07")` in `assets/chapters/ch06.ron`, and Chapter 5's `next` pointing here.
- **The world-map chapter** (1007's format): the chapter file says which
  nodes open and that this story battle ends it; the story-battle node
  1070 placed for Chapter 6 points at this battle (replacing 1070's
  stand-in). Nodes, towns and skirmishes themselves are 1070's, 1071's and 1090's.
- **New units** in `characters.ron` (class, level, stats, loadout) for
  the recruits and named enemies; their faces, busts and combat pictures
  imported from the private repository with `cargo xtask
  portrait-import` / `battler-import` / `map-sprite-import`, as 0070
  recorded (push the private repository, `cargo shuyi private-assets
  --pin`, credits' `private` lists: CLAUDE.md, *Bought art*).
- **Conversation places**: the place maps the beat sheet names
  (`assets/maps/<place>.map`, as 0733 did for the yard and the study),
  the `place` directives and the `@music` lines in
  `assets/dialogue/ch06.dlg`.
- **Battle notes** for the battle, where the design calls for them
  (`magic.md`).
- **Balance:** `cargo shuyi autobalance --stage ch06 --apply`, then
  `cargo xtask playtest ch06 --bot all`; the report in the PR.
- A winning-replay test and the content checks, as 0803 had.

**Out (do not do):**
- The script's words (0748); fixed skirmishes and towns (1090, 1070);
  side quests (1072, 1083, 1084); supports and camp events (1073).
- New rules in `core` (file a ticket; 0319 has the Act 1 ones).
- Changing earlier chapters' balance.

## Implementation steps

1. Read the beat sheet and script (0748), 0803 and its files, the
   design docs the extras touch, 0070's and 0071's answers.
2. Map first (`ascii-art` skill for the layout), then units and the
   battle file, then the chapter file.
3. Import the new art; wire the places and music into the script.
   When importing `battle_war`, remove it from `RESERVED` in
   `crates/content/src/audio.rs`'s tests (its "drop it from
   RESERVED" assertion fails otherwise; 0252).
4. Autobalance; playtest; fix what the bots show (softlocks, a band
   missed).
5. `cargo shuyi frame-png` pictures of the map and one scene for the PR.

## Acceptance criteria

- [ ] New Game reaches Chapter 6 through the chapters before it
      (harness test), and the battle can be won (winning-replay test).
- [ ] The bots land in their bands (`playtest-bots.md`); the report is
      in the PR.
- [ ] Every scene's place exists and the script passes
      `cargo xtask check-script`.
- [ ] Starting values and anything left to judge by playing are in the
      Completion notes (they go on 1064's checklist).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the winning replay; New Game → Chapter 6 start; the
  scripted join (in a scene) or join-if-defeated of this chapter's recruit, if any (no recruiting by talking, 0069).
- Content checks: the map, battle and chapter files load and validate.

## Amended by the 2026-12-04 retro

From the [retro of PRs #846–#956](../../docs/research/retro-2026-12-04-prs-846-956.md).

Ready since 11-10 and idle for three windows (PRIO-1). Oriel's generator face needs Nick to build it from a parts list, which `nick_input: none` hides. Build the battle with a placeholder face for Oriel; the parts list goes to Nick through 0184's queue, and the face lands in its own small change. Don't skip this ticket for it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
