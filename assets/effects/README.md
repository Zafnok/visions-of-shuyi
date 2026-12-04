# Effects over the battle map (`.ron`)

What drifts over the battle map (ticket 1316, `docs/design/look-and-feel.md`,
*Moving tiles and effects*): petals, leaves, snow, ash, fireflies. Each is
a **drawn loop**: a sheet of frames an artist drew, every frame a seamless
picture that tiles in every direction, played at the art's own speed and
laid over the whole map. The game draws none of its pixels (ADR-0038).
Loaded and checked by `trpg_content::effect` into `Content::effects`, by
id (the file's name). Look data only: no rule reads it.

A battle file names its effect, written bare: `effect: "leaves_summer"`
(`assets/battles/README.md`). Talk scenes, camp and the world map show
none (0096: the battle map only).

The pictures are bought art (ByteWright's *Weather Overlays*,
`THIRD_PARTY_ASSETS.md`): they are in the private assets,
`assets-private/game/effects/<id>.png` (ADR-0040), while these files are
public. A build without the pictures loads the files and draws nothing.

## Format

`assets/effects/<id>.ron`:

```ron
(
    image: "effects/leaves_summer.png", // the frame sheet, by its path in the bundle
    frame_px: (256, 256),               // one frame, across × down
    columns: 16,                        // frames across the sheet: left to right, then the next row
    frames: 96,                         // frames in the loop
    fps: 12,                            // frames a second: the art's own speed
    glows: false,                       // optional: true for a light of its own (fireflies), never shaded by the map's light
    motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
)
```

- `frame_px`, `columns`, `frames` and `fps` are the pack's own `.json`'s
  (`width`, `height`, `columns`, `frames`, `fps`); the sheet must hold
  every frame. Use the pack's **16 px** files: the map's tiles are 16 px,
  and a frame is 16 × 16 of them.
- `motion` is ADR-0131's: what each graphics tier below the one it moves
  at shows. An effect shows `Nothing` there (the Playdate is `Reduced`);
  a `todo: "..."` marks a lighter version still to make.
- A pack's `"blend": "add"` (fireflies, embers) is drawn like the others,
  over what is under it, with `glows: true`: the engine's sprites have no
  adding blend.

## How it is drawn

On the **picture look** at the `Full` tier only (`ctx.platform.graphics`),
over the terrain and the units and under the cursor, the threat arrows,
the menus and the panels. The loop is laid from the map's top-left
corner, so it moves with the map as the view scrolls. Each battle starts
at its own point of the loop and shifts the tiling by its own amount,
from the battle's `seed` (`Effect::placed`, a pure function of the seed
and the time). With idle motion off it holds its frame at time 0. In the
map's light unless it glows. The glyph look shows none.

## The effects

| Id | What | From the pack |
| -- | ---- | ------------- |
| `petals_spring` | Spring petals | `overlays/seasons/petals_spring_16px` |
| `leaves_summer` | Green summer leaves | `overlays/seasons/leaves_summer_16px` |
| `leaves_autumn` | Autumn leaves | `overlays/seasons/leaves_autumn_16px` |
| `snow_light` | Light snow | `overlays/snow_and_cold/snow_light_16px` |
| `ash` | Falling ash | `overlays/snow_and_cold/ash_16px` |
| `fireflies` | Fireflies (glow) | `overlays/ambient/fireflies_16px` |

Which map gets which, and how dense, is each chapter's (1362 and the
tickets after it). The test effect, `test_drift`, is in
`assets-test/effects/`.

## Bursts

What each strike throws on the combat stage (ticket 1333,
`docs/design/look-and-feel.md`, *Hits in the fight*): sparks, an arrow, a
star, dust, a small explosion, a heal. Each is a **flipbook**, a sheet of
frames an artist drew, played once from the blow's impact; the game draws
none of its pixels. One table, `assets/data/bursts.ron`, loaded by
`trpg_content::effect::bursts` into `Content::effects.bursts`. The sheets
are bought art (ByteWright's *Pixel VFX & SFX Mega Pack*), in
`assets-private/game/effects/bursts/<id>.png`; a build without them shows
the glyph look's marks instead.

```ron
(
    sheets: {
        "spark": (
            // The pack's .json beside the sheet: frame_w × frame_h, ms,
            // anchor, each row's frames, loop (optional: `loops: true`).
            frames: (image: "effects/bursts/spark.png", frame_px: (64, 64), ms: 50,
                     anchor: (32, 32), rows: [12, 12, 12]),
            // The glyph look: the marks it scatters, in turn, and their
            // colour by its palette name.
            glyph: (marks: "*+", color: "text_highlight"),
            motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
        ),
    },
    weapons: {Sword: [(sheet: "spark", at: Edge)]},   // a hit with each weapon kind
    spells: {Fire: [(sheet: "fire", at: Edge)]},      // each element; one not here plays None's
    flights: {Bow: (sheet: "arrow", rows: (0, 4), ms: 200)}, // flies to the target first
    crit: [(sheet: "crit", at: Edge)],                // under the kind's own
    miss: [(sheet: "landdust", at: Feet)],
    absorb: [(sheet: "heal", at: Feet)],              // over the kind's own
)
```

- `at`: `Edge`, the target's near side where the blow lands, or `Feet`.
- A sheet's rows are the artist's takes: the fight's blows take them in
  turn. A flight's `rows` are the one that flies right and the one that
  flies left (the pack's `e` and `w`), and `ms` how long it flies, landing
  as the blow does.
- A new kind of strike is a row; a new sheet, its `frames` from the
  pack's `.json` and its credit in `assets/data/credits.ron`.
- Drawn on the stage at its 2×, the anchor on the point, at the `Full`
  tier only: the Playdate (`Reduced`) shows none. In the glyph look (or
  without the sheet) the marks, snapped to the text grid, spread as the
  sheet plays and darken, like the title's embers.

| Id | From the pack (`effects/`) |
| -- | -------------------------- |
| `spark` | `1_combat/spark/dense/spark_dense_spark_64px` |
| `arrow` | `1_combat/arrow/standard/arrow_standard_stone_32px` |
| `star` | `1_combat/impact/light/impact_light_holy_32px` |
| `crit` | `1_combat/crit/standard/crit_standard_spark_64px` |
| `poof` | `2_explosions_and_fire/poof/standard/poof_standard_dust_48px` |
| `fire`, `ice`, `arcane` | `2_explosions_and_fire/explosion/standard/explosion_standard_<colourway>_48px` |
| `dust` | `4_elements/dust/small/dust_small_dust_32px` |
| `landdust` | `6_status_and_movement/landdust/standard/landdust_standard_dust_48px` |
| `heal` | `5_heals_buffs_and_loot/heal/small/heal_small_heal_48px` |
