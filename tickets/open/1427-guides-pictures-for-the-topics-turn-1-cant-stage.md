---
id: "1427"
title: "Guides' pictures for the topics turn 1 can't stage"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0469"]
nick_input: none
completed:
---

# 1427 — Guides' pictures for the topics turn 1 can't stage

## Context

Ticket 0469 gave Guides a picture for each topic (Nick, 2026-11-28:
acted loops, under the text; `docs/design/tutorial.md`, *A picture of
each topic*; ADR-0136). A picture is a short loop of the real game,
staged in a battle: a battle started from its file and the player's
actions played into it (`data/guide_pictures.ron` in the private
repository's `content/`, `Wait`, `Act` and `Show` steps).

0469 staged 15 topics in Chapter 1's opening (`ch01`). These need what
turn 1 of that battle doesn't have:

- **Rewind** (lesson `rewind`): there is nothing to undo on turn 1, so
  `Rewind` opens nothing.
- **Swapping weapons** (lesson `weapon_swap`): the lead carries two
  swords and the retainer two spears, but neither reaches an enemy on
  turn 1.
- **Spells that change tiles** (lesson `terrain_magic`): the heretic, a
  mage, knows Fire, but a forest in its reach was not checked.
- **Magic** (tip `magic`): Magic is greyed with no one hurt and no
  enemy in a caster's reach (the keeper's Heal, the heretic's Fire).
- **Low HP** (tip `low_hp`), **Level up!** (tip `level_up`): a unit must
  be badly hurt or level up.
- **Weapon kinds** (tip `weapon_kinds`): a spear's forecast on a rider,
  or a bow's on a flier.
- **Exporting a save**, **Exporting a profile** (tips `export_save`,
  `export_profile`): not in a battle at all. A picture today must name a
  battle.

2026-12-03 (1459, done first): a picture's rows name a *region* of the
staged screen (`show: (x: .., y: .., w: .., h: ..)`, and `Show(..)` for
a later one) instead of a centre cell, so both Vix's box and Guides
keep the topic's important part in frame. Write these rows' regions in
that format, each fitting Vix's box (22 × 12 cells) at 1:1, as the
loader's test `every_topics_picture_frames_its_whole_region_in_both_boxes`
checks (1461 lets a bigger one show at half size).

## Nick input

None: what each loop acts out is in `docs/design/tutorial.md`'s table
(*Claude's starting rules*). A change to what a topic's loop shows goes
there.

## Scope

**In:**
- A battle staged for these topics in the private repository's
  `content/battles/` (the `content-change` skill), e.g. `guide_stage`:
  Chapter 1's map with the party and enemies placed so each topic happens
  within 8 seconds. For example, an enemy next to the lead (swapping
  weapons), a hurt unit and a weak enemy (low HP, level up, the keeper's Heal), a forest in
  the heretic's reach (spells), a rider in the retainer's reach (weapon
  kinds). Or steps that play the turns up to it, if they stay under 8
  seconds. The battle must never show in the game's flow: check how
  `battles/` are listed (the debug Quick Battle list, chapters) and keep
  it out.
- Rewind: a loop that ends the turn and then opens Rewind, or a staged
  battle that starts with history, whichever the rewind screen allows.
- The export tips: a picture of a screen other than a battle (the load
  list, the profiles) needs `guide_picture` to start one. Add a
  `screen:` alternative to `battle:` if it stays small. Otherwise leave
  them without a picture and say so in the design doc.
- Their rows in `guide_pictures.ron`; each is played by 0469's test
  (`every_topics_picture_plays_its_loop_in_its_battle`).

**Out (do not do):** new topics; Vix's box (1321).

## Implementation steps

1. Stage the battle; check each loop with `cargo run -p trpg-tools
   --features private-assets -- shuyi frame-png out.png --battle ch01
   --keys "d Down Down f <Down × topic>" --apng --every 0.1 --count 64`
   (Guides on that topic).
2. Add the rows; run the gates.

## Acceptance criteria

- [ ] Every lesson and tip has a picture, or the design doc says why not.
- [ ] The staged battle never shows in play.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: 0469's test plays each new picture; a test that the
  staged battle isn't listed where players pick battles.

## Completion notes

*(Filled in by the session that completes the ticket.)*
