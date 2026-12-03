# Window frames

The picture look's window frames (ticket 1380;
`docs/design/look-and-feel.md`, *Windows (the picture look)*): which
picture frames each window, where its corners end, the colour its inside
is filled with, and the plate a title sits on. Read by
`trpg_content::frames`; the skins ask for each frame by name.

| File | What |
| ---- | ---- |
| `frames.ron` | The frames and plates by name, the menus' cursor and the HP gauge. Ours: names and numbers |
| `icons.ron` | The icon before each weapon kind's and kind of item's name (ticket 1382). Ours: names |
| `portrait.png`, `hand.png` | The CC0 pictures (tiopalada's portrait frame, andreyin's hand), written by `cargo xtask ui-import` |

The pictures are **bought art** (ADR-0040), in the private assets'
`game/ui/`, cut from the bought packs by `cargo xtask ui-import` (its list:
`assets-src/ui/pictures.ron`). A build without them has no frames, and every
window keeps its glyph lines whatever the *Window look* option says.

## `frames.ron`

```ron
(
    frames: {
        "panel": (
            picture: "panel.png",                      // in ui/
            borders: (left: 22, top: 33, right: 22, bottom: 32),
            fill: "#3a2c36",                           // the inside
            outset: 5,                                 // console px past the window
            half_step: false,                          // 1.5x (default false)
        ),
    },
    plates: {
        "title": (picture: "plate.png", caps: (left: 16, right: 16), pad: 6, text_top: 8),
    },
    cursor: (
        bar: "focus.png",                              // behind the focused row
        borders: (left: 6, top: 4, right: 6, bottom: 4),
        hand: "hand.png",                              // pointing at it
    ),
    gauge: (
        picture: "gauge.png",
        caps: (left: 35, right: 35),                   // shown once
        slot: (left: 16, top: 11, right: 16, bottom: 11),
        fills: (high: "gauge_green.png", mid: "gauge_gold.png", low: "gauge_red.png"),
    ),
)
```

- A **frame** is its picture cut in nine slices: `borders` are where its
  corners end, in the picture's pixels; the corners show once and the
  edges stretch between them. Only its border is drawn: the window's
  inside is its cells, filled with `fill`. `outset` (default 0) draws the
  frame that many console pixels past the window on each side, so wide
  corners keep off the text. A frame is drawn at one console pixel per
  picture pixel (the font's pixel); with `half_step` its corners and
  edges are 1.5 times that at window scale 2, and the nearest whole
  number of screen pixels a picture pixel at other scales (the engine's
  `half_step_zoom`).
- A **plate** is two end caps (`caps`, in the picture's pixels) and the
  body between them, stretched to the title's width plus `pad` console
  pixels on each side. The title's row is `text_top` picture pixels below
  the plate's top.
- Each name the windows ask for must be there, and no other
  (`FRAME_NAMES`, `PLATE_NAMES`): `panel` (the side panel and the battle's
  boxes), `menu` (the unit menu and its sub-menus), `map_menu`,
  `options`, `dialogue` (the text box), `portrait` (the dialogue
  portraits), and the plate `title`.
- The pictures are bought art in the private assets' `game/ui/`, but for
  `portrait.png` (tiopalada's Dragon Regalia, CC0), here beside this
  file; `cargo xtask ui-import` writes all of them. A picture's borders or caps must leave room between
  them.
- The **cursor** (ticket 1382) is the picture look's focused row in every
  menu and list: `bar` cut in nine slices at `borders` and stretched
  behind the row (its text white), and `hand` drawn whole at half a
  console pixel per picture pixel, pointing at the row from the window's
  left edge and nudging toward it (`trpg_ui::frames::cursor`).
- The **gauge** (ticket 1382) is the HP bars' picture: stretched over the
  cells of the glyph bar between its `caps`, its height centred on the
  row; its slot is `slot` picture pixels in from each side, filled from
  the left to the HP left with `high` above half, `mid` down to a quarter
  and `low` at a quarter or less, each fill picture stretched
  (`trpg_ui::frames::gauge`).
- A build without the cursor's or the gauge's pictures (any of them) has
  no picture cursor or gauge, and keeps the glyph look's bars.

## `icons.ron`

```ron
(
    weapons: { Sword: "icons/sword.png", Spear: "icons/spear.png", Axe: "icons/axe.png",
               Bow: "icons/bow.png", Gauntlet: "icons/gauntlet.png" },
    armor: "icons/armor.png",
    accessory: "icons/accessory.png",
    consumable: "icons/consumable.png",
    seal: "icons/seal.png",
)
```

- One picture in `ui/` per weapon kind (every one of them, or the file
  fails its check) and per kind of item; a 16-pixel icon drawn on the two
  cells before the name in the side panel's weapon line, the Item and
  Equip lists and the shop. Read by `trpg_content::frames::icons`.
- A picture the build lacks means no icon for that kind; the picture look
  without any icon leaves no gap before names.
