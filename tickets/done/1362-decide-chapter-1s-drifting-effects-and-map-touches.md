---
id: "1362"
title: "Decide: Chapter 1's drifting effects and map touches"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["0096", "1323"]
blocks: ["1064"]
nick_input: decision
completed: 2026-12-02
---

# 1362 — Decide: Chapter 1's drifting effects and map touches

## Context

Nick (2026-11-23) wants the game to have more life, taking from Stardew
Valley's small touches (drifting petals, hit particles, birdsong) without
copying a life sim, "chapter by chapter". His full words are in 1322.

Two palette decisions say *what kinds* of life the battle map has:
**0096** (moving tiles; drifting petals, leaves, ash, snow, fireflies;
battle map only, `look-and-feel.md`) and **1323** (hit particles; dust,
splashes and creatures on the map). This ticket picks, for Chapter 1's
battle maps only, which of them each map gets and how dense, so the
chapters differ from each other and each fits its story.

Split from the chapter's single ambience ticket (2026-11-26) so the
sounds don't wait for the hit particles' decision (1323): 1324 picks
the sound beds, 1362 the drifting effects, moving tiles and map
touches. One round with Nick may still ask both if both are ready.

Chapter 1's maps: the battle (0803; the green before the chapel, 0741). Each map's mood, time of day and
beats are in the chapter's beat sheet and battle files (the private
repository's `story/` and `content/`, ADR-0117; `cargo shuyi
private-assets`).

The 00xx block is full (0099), so this decision takes a 13xx number.
Several chapters may be asked in one round with Nick; each ticket's PR
records only its own chapter.

## Nick input

**Decision** (`ask-nick`; expect two rounds). For each map, show a
moving loop of the real frame (`frame-png` frames in the picture look,
cropped per ADR-0118; the map's bed from 1324 under it if picked)
of two or three options, plus "none". The agent's starting list to show,
**not decided**:

- the battle: petals or leaves drifting (0096's palette), butterflies that scatter (1323's palette)
- a story moment that changes them (the drift stopping at a death, a turn or a trigger), or none

Questions, per map: the drifting effect and its density, moving tiles
(0096's palette), the touches and creatures (1323's), and any story
moment that changes them mid-battle (a turn, a trigger, a death). Plus
"describe your own". Every comparison to another game is checked before
it is shown.

## Scope

**In:** the loops (throwaway, never committed); Nick's picks in the
private repository's `story/design/` (its look part, through the
`content-change` skill), with a public line in `look-and-feel.md` that
names this ticket and says only what isn't story; 1370 adjusted to
the picks.

**Out (do not do):** sound beds (1324); talk scenes and the world
map (no drifting effects there, `look-and-feel.md`); building anything
(1370, and the systems 1315, 1316, 1334); the fight's hit bursts
(1333, the same for every chapter); other chapters; changing the script
(AGENTS.md rule 3).

## Implementation steps

1. Read the palette answers (0096, 1323) and Chapter 1's beat sheet and
   battle files.
2. Pick the palette's effects for each map; build the loops.
3. Ask; record; adjust 1370.

## Acceptance criteria

- [x] Every map listed above has a recorded pick (or "none"), Nick's
      words quoted.
- [x] 1370 lists exactly those picks.
- [x] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Lesser targets

The Playdate shows the map still (1314); this ticket only notes a map
that should differ there.

## Completion notes

Asked 2026-12-02 over two rounds of moving mockups on an artifact page:
the battle's own `frame-png` loops (picture look, 1×, 64 frames at 12
fps, from throwaway `zz_1362_*` battle files that copied `ch01` without
its triggers), with the critters composited from ByteWright's sheets by
a throwaway script, and for round 2 the tileset's trees swapped to
Rogue Adventure's red `_s_03` frames in a throwaway copy of the sheet.
Nothing of it is committed (bought art, ADR-0040). `--map` frames don't
paint the drift (it is the battle view's), so the loops are of the
battle screen, cropped to the map panel.

Recorded in `docs/design/look-and-feel.md`, *Chapter 1's battle: what
drifts and what lives there*, a row in `docs/design/README.md`, and the
story half (why autumn, why no moment) in the private repository's
`story/design/look-and-feel.md` (its pull request, landed by this one's
merge; pin file `assets-private.d/<branch>.rev`).

- **Round 1** (autumn leaves full or fainter, green leaves, light ash,
  none; three creature sets; the moving tiles as built; leaves settling
  at a death or a gust at Harl's fall): Nick picked the autumn leaves at
  full if the story is autumn, but only with autumn trees ("otherwise
  where are these orange leaves coming from"); the rabbits, songbird,
  duck and butterfly; and no mid-battle change in Chapter 1 (a blizzard
  or an eruption is for a later chapter).
- **Round 2** (Rogue Adventure's own red autumn trees with the autumn
  leaves, or today's trees with lighter or yellow-green leaves): "A:
  autumn trees".
- **1370** now lists exactly these: `leaves_autumn`, the red `_s_03`
  trees (only `ch01.map` uses the `rogue_adventure` tileset), the four
  creatures in `forest_autumn` colours, no story moment.
- The Playdate: still, as everywhere; nothing differs.

### For the Act 1 playtest (1064)

- *Claude's starting rule:* about five creatures on the map, two of them
  rabbits; the duck on plain beside the river.
- Whether the autumn leaves at full strength stay out of the way of the
  units and the cursor over a whole battle (Nick judged 5-second loops).

