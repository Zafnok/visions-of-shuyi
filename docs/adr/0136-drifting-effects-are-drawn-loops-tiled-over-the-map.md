# ADR-0136: Drifting effects are drawn loops tiled over the map

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related tickets:** 1316 (0096 decided the kinds; 1362 and the
  chapter tickets after it pick each map's)

## Context

0096 settled what drifts over the battle map (petals, leaves green and
autumn, snow, ash, fireflies; the battle map only; the Playdate none)
and its art: ByteWright's *Weather Overlays*, bought 2026-11-24. Nick
turned down particles the game drew itself ("the leaves is a good idea
but looks poorly implemented"). Each overlay is one seamless loop: a
sheet of 64 to 96 frames of 256 × 256 pixels (16 × 16 of our tiles),
every frame tiling in every direction, every leaf moving on its own
path drawn by the artist.

1316 was written expecting engine particles (engine 2103: emitters as
data, each particle a function of a seed and the time; 2370 weather
built on them), both parked, and asked whether a tiled animated overlay
is enough instead.

The engine's `MapScene` is the kit's: it has no slot for a look of the
game's own over the whole map. 1356's trees met the same gap for the
whole map's terrain and handed the map skin the terrain beside the
scene (ADR-0134).

## Decision

1. **An effect is a drawn loop, not particles.** The game never places a
   particle: it lays copies of one frame side by side over the map. No
   engine particles are needed for these effects; engine 2103 and 2370
   stay parked (1323's bursts are drawn flipbooks too).
2. **An effect file per kind**, public, in `assets/effects/<id>.ron`
   (`trpg_content::effect`, its format in that folder's `README.md`):
   the sheet's path, a frame's size, frames across, the frame count and
   speed (the pack's `.json`), `glows` for one with a light of its own,
   and its `Motion` (ADR-0131: `Nothing` below `Full`). The sheets are
   bought art in `assets-private/game/effects/`; a build without them
   loads the files and draws nothing. Loading checks the sheet holds
   every frame, and the bought-art test that every effect has its sheet.
3. **A battle file names its effect** (`effect: "leaves_summer"`),
   look data beside `ambience`, never in the `BattleDef`; the loader
   checks the name.
4. **Where the loop stands is a pure function of a seed and the time**
   (`Effect::placed`): the frame at the art's speed from the seed's own
   point of the loop, and the tiling shifted by the seed's own amount,
   so two maps with one effect differ. The seed is the battle id's
   hash. The rules, the bots and play records never see it.
5. **The battle screen's view carries it beside the scene**
   (`BattleView::drift`, a `Drift` of the effect's id and seed), and the
   map skin paints it (`MapSkin::paint_drifting`): the sprite skin in
   its units painter's `paint_over` step, so over the ground and the
   units and under the cursor, the threat and edge arrows and the
   screen's windows. The loop is laid from the map's corner, so it moves
   with the map as the view scrolls; cut at the map's edges; in the
   map's light unless it glows. The glyph looks show none, and a tier
   below `Full` shows none.

## Consequences

- An effect costs a handful of sprite items a frame (a 256-pixel frame
  covers the view in two to six copies) and one texture made the first
  time it is drawn (4096 × 1536, at most the engine's 4096 side).
- Density is the artist's: a chapter that wants fewer or more picks
  another of the pack's loops (`snow_light`, `snow_heavy`) or, when one
  asks for it, a field of the effect's data (an opacity), never a
  particle count.
- Additive light: the pack draws fireflies and embers adding their
  light (`"blend": "add"`); the engine's sprites have no adding blend,
  so they are drawn over what is under them, unshaded. A blend for
  sprites would be an engine ticket.
- When the kit's scene gets a slot for a look over the whole map, the
  `Drift` moves into it and the battle view loses its field (the
  `engine-friction` line in `map_view/sprite/drift.rs`).

## Alternatives considered

- **Engine particles** (2103) **with the overlay's leaves as sprites** —
  the art is already the motion: cutting each leaf out and moving it by
  code redoes what the artist drew, the way Nick turned down.
- **The whole screen, not the map** — the leaves would slide over the
  ground as the view scrolls and cover the windows; laid on the map,
  they belong to the place.
- **The effect in the tileset's look** — a look is per tileset and per
  map; the effect is the battle's (the same map may be fought in spring
  and in autumn), as its light is.
