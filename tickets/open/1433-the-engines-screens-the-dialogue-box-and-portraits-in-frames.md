---
id: "1433"
title: "The engine's screens, the dialogue box and the portraits in the UI kit's frames"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1381", "engine#3280"]
nick_input: none
completed:
---

# 1433 — The engine's screens, the dialogue box and the portraits in the UI kit's frames

## Context

Split from 1381 on 2026-11-29. 1381 puts every window the game paints
itself on 1380's frames (`crates/ui/src/frames.rs`). The rest are painted
by the engine's own skins, which build their box's look themselves and
take no frame (checked at engine pin `4a7b556`):

- Options (`shuyi_ui::screens::options::glyph::paint`), key bindings
  (`screens::key_bindings::glyph::paint`), the layout picker and the
  profile screen (`screens::profiles::glyph::paint`): the game's
  `screens/options.rs`, `key_bindings.rs`, `layout_picker.rs` and
  `profile.rs` hand them the view.
- The dialogue text box (`shuyi_ui::dialogue::text_box::glyph::paint`,
  its `paint_frame` calls `draw_box` and prints the speaker on the
  border), from `screens/dialogue/glyph.rs`.
- The question box (`widgets::ask::glyph::paint`), from the save
  screens (`screens/save/glyph.rs`), the files and other questions.

engine#3280 makes each of them ask the game for its look by kind, and
adds a nine-slice drawn at 1.5x, which the portrait frames need (the
engine's zoom is whole numbers only).

**What 1379 picked for these** (`docs/design/look-and-feel.md`,
*Windows (the picture look)*; pictures in the private repository's
`library/`):

| Window | Picture | Slices (l, t, r, b) | Fill |
| ------ | ------- | ------------------- | ---- |
| Key bindings, profile, layout picker, questions | Pixel Quest `F-UI_Panel_H.png` (as the side panel: 1380's `panel`) | 22, 33, 22, 32 | its plum |
| Full-screen Options | Pixel Quest `F-UI_Panel_H.png` | 22, 33, 22, 32 | **slate grey-blue**: the panel's cool pixels recoloured, the gold kept (1379's mock: hue 215 degrees, saturation x0.45) |
| Dialogue box | Pixel Quest `F-UI_Panel_G.png` | 22, 29, 22, 27 | its plum |
| Dialogue portraits | tiopalada's *Dragon Regalia* `library/tiopalada/ui/dragon-regalia/20240707dragon9SlicesA.png` (CC0): its blue fill made the windows' plum, its top-right 72x72 corner mirrored to the other three | 34, 38, 34, 38 | plum |
| Speaker, portrait and title name plates | Post-Baroque `UI_TitleB1.png` (1380's `title` plate): 16-pixel end caps, a plain body as wide as the name | | its dark |

Nick on the portraits: *"dragon regalia 1.5x mirrored as shown but with
the portraits pushed up a bit so they dont overlap the dialogue box. also
ensure the names fit inside the nameplates"*. So: the portrait frames are
drawn at **1.5x the font's pixel** (at window scale 2; the nearest whole
screen pixel at other scales, the font's pixel at scale 1: engine#3280's
zoom); the portrait windows move up (1379's mock: 40 screen pixels at
scale 2) so their frames clear the dialogue box; each name and its plate
sit inside the portrait's frame, the name between the plate's caps.
Fills are solid.

The kits are in the private repository at the pin (1381 checked:
`assets-private.rev` is past `b68863cc`).

## Nick input

None (1379 decided the look). Pictures in the PR from `frame-png` with
`private-assets`, kept local; anything left to judge by playing goes on
the Act 1 playtest's checklist (1064).

## Scope

**In:**
- Move the engine pin past engine#3280 (the `engine-change` skill, step
  7, with the `engine-pin` skill's review).
- The game's `GameData` hook answers each engine kind with
  `frames::framed` and the frame named above.
- **New frames** in `assets-src/ui/pictures.ron` and
  `assets/ui/frames.ron`, cut by `cargo xtask ui-import` into the
  private repository's `game/ui/` (a private PR and this PR's pin file,
  the `content-change` skill): `options` (Panel_H recoloured to slate:
  `ui-import`'s recolour taking the hue and a saturation multiplier
  below 1), `dialogue` (Panel_G), `portrait` (Dragon Regalia: a new
  `ui-import` step that mirrors a corner to the other three and recolours
  the fill to the plum, at 1.5x in `frames.ron`).
- **Dialogue:** the text box on `dialogue`, the speaker's name on the
  title plate; the two portrait windows (`screens/dialogue/glyph.rs`,
  `paint_portrait`'s box) on `portrait`, moved up so their frames clear
  the text box, each portrait's name on a plate inside its frame.
- **Engine screens:** Options on `options`; key bindings, the layout
  picker, the profile screen and every question box on `panel`.
- Credits and `THIRD_PARTY_ASSETS.md` rows for Dragon Regalia (CC0,
  tiopalada: credited all the same) and Panel_G if 1380's Pixel Quest row
  doesn't cover it.

**Out (do not do):**
- The windows the game paints itself (1381).
- The Playdate's skins; the cursor, gauges, icons (1382); the font.
- Any change to a window's contents or size; only the portraits move.

## Implementation steps

1. Estimate the lines (ADR-0092): about 700 (the pin move, `ui-import`'s
   mirror and fill steps, the hook, the portraits' move and plates, about
   10 boxes, plus tests). Measure with `cargo xtask code-lines`.
2. The pin move and the hook.
3. `ui-import`'s steps, the new pictures in the private repository, the
   frames in `frames.ron`.
4. Each box on its frame; the portraits moved up and plated.
5. `frame-png` each screen in both looks and check by eye: text inside
   frames on its cells, nothing cut off, the name plate fits the longest
   name in each language pack (`test` pack included).

## Acceptance criteria

- [ ] Every window in *In* draws its picture frame in the picture look (a
      Harness test per screen reads its sprite items).
- [ ] Glyph-look and no-art snapshots unchanged.
- [ ] The longest speaker name of every language pack fits its plate
      between the caps (a test).
- [ ] The portrait frames clear the dialogue box (a test of their rects).
- [ ] The portrait frame is drawn at 1.5x: its corner is 51 by 57 console
      pixels (a test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: one Harness test per screen for the frame's
  sprite items; existing snapshots unchanged in the glyph look.
- Unit: the name plate's width for the longest name per pack; the
  portraits' rects against the text box's; `ui-import`'s mirror and fill.

## Completion notes

*(Filled in by the session that completes the ticket.)*
