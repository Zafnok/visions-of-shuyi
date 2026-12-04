---
id: "1278"
title: "Dark floors: sight in the dark and hints of unseen enemies"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1277"]
nick_input: answer-first
completed: 2026-12-03
---

# 1278 — Dark floors: sight in the dark and hints of unseen enemies

## Context

Part of the hook chain Nick settled on 2026-11-16 after five research
rounds (legendary beasts at the bottom of dungeon delves; 0085–0088,
0772, 1091–1099, 1275–1281). 1277 builds the delve and its generated
floors in full light. This ticket makes them dark, as 0088 decided
(`docs/design/delves.md`, *The dark* and *Hints of enemies you can't
see*, 2026-11-30):

- Each unit **sees 2 tiles** round it (a circle of radius 2 on the grid).
  The floor's layout shows dimly; **units in the dark are hidden**.
  **Enemies see by the same rule.**
- Unseen enemies are **hinted, never shown**: no tile and no exact count.
  **Eyes in the dark** (the default): pairs of eyes blink roughly where
  unseen enemies are, never on their real tiles, with a pair that comes
  and goes so they can't be counted. **A red glow**: the edge of the
  party's light glows red on the side the danger is on, stronger with
  more or closer enemies. An Options row, `Unseen enemies: Eyes / Red
  glow` (`options.md`, *Unseen enemies*), picks one; never both.
  *Starting values (tunable):* enemies within 10 tiles of a player unit,
  grouped by direction from the party.

**Not here: light and the elements.** The first sketch had "light as an
element" (fire lights tiles, water puts light out) and "lingering wakes
something". Nick dropped both on 2026-11-30: the elements and light are
0085's question 7 ("forget elemental interactions, and note that 0085
should handle them"), and the floor's only timer is 1277's 7-turn
cave-in. Light sources that change sight wait for 0085's answer and a
ticket of their own.

What exists to build on:

- **Delve floors** (1277): `plan_floor` in `crates/core/src/delve/floor.rs`
  and `trpg_content::delve`, which build each floor's `BattleDef`; the
  delve's data, `DelveDef`.
- **Lights today are a look only**: `crates/content/src/lighting.rs`
  (ADR-0058, ticket 0438): noon, dusk, night, each a recipe for shading
  the ground's pictures; "the rules never see it". A dark floor is a
  rule now, so it can't be only a map's `light`. The picture look's
  shading recipes are still how a dark tile looks.
- **The map scene** is the engine kit's `shuyi_ui::grid::MapScene`
  (`crates/ui/src/map_view/scene.rs`, built by `BattleScreen::scene` in
  `crates/ui/src/screens/battle/mod.rs`). Its `TileView` has terrain,
  flashes and `becomes`, no light; its `ranges` are named tile layers
  (`RangeLayer`) the game's skins colour. Darkness is either a range
  layer the game's glyph, sprite and Playdate skins paint
  (`crates/ui/src/map_view/glyph.rs`, `sprite.rs`, `playdate.rs`), or a
  channel added to the kit by the `engine-change` skill; the
  `engine-friction` skill decides (ADR-0092). The hints are scene items
  (eyes) or an edge effect (the glow) the skins paint; animated by the
  skin from the time alone (`shuyi-animate`).
- **What a side knows**: the enemy AI (`crates/core/src/ai.rs`) and the
  bots' list of legal commands (`crates/core/src/legal.rs`, 0504) read
  the whole state. The threat arrows (`ThreatView`, 1251, 1259), the
  Danger Zone (`Action::DangerZone`), `NextUnit`/`PrevUnit`, the info
  panel and the forecast all show every unit. None of them know about
  hidden units.
- **Options**: the Options screen and the profile's settings
  (`options.md`); `Range look` is the nearest row to copy.

## Nick input

**Answered by 0088** (`delves.md`): how far units see, what the
player sees of unseen enemies, the Options row. Whether some classes
see farther was asked and not answered: everyone sees 2 tiles. Nothing
else is asked here. Verified by tests, `cargo shuyi frame-png` pictures
and the bots; what is left to judge by playing goes in the Completion
notes for a later playtest.

## Scope

**In:**
- Seeing: which tiles and units each side sees (2 tiles round each of
  its units), as one function in `core`. A side can't target what it
  can't see; the enemy AI and the bots follow the same rule.
- Everything that shows units hides the ones the player can't see: the
  map scene, the threat arrows, the Danger Zone, unit cycling, the info
  panel and the forecast.
- The dark tiles' look in every map skin (glyph, sprite, Playdate
  one-bit).
- The hints: eyes and the red glow, from the unseen enemies within 10
  tiles grouped by direction, placed so they never give a real tile
  (deterministic from the battle's state and turn, so a test and a
  replay see the same), in every skin; the Options row.

**Out (do not do):**
- Light sources and the elements' effect on light (0085's question 7,
  decided 2026-12-01; built by 1445).
- Darkness outside delves (story battles at night stay a look:
  `lighting.rs`).
- Fog of war on the world map.
- The cave-in count and its corner line (1277, 1281).

## Implementation steps

**Size (ADR-0092, ADR-0101):** about 600 production lines (comparable:
one filter at each of the five places that show units, plus two
animated overlays the size of the threat arrows' skin, 1251); about
1,400–1,700 changed lines with tests and pictures.

1. Read `docs/design/delves.md` (0088), `options.md` (*Unseen
   enemies*), 1277's generator, ADR-0038 and ADR-0058.
2. **Seeing**: `BattleState::visible_to(faction) -> TileSet` (or the
   shape the rule needs), pure and cheap enough to call per frame (keep
   it per state change if not; 1259 shows how the threat arrows cache),
   on only when the battle is a dark floor (a flag `plan_floor` sets).
   `BattleState::check` refuses an attack, cast or talk at a unit the
   acting side can't see (a new `CommandError`), so `legal_commands`, the
   AI and the bots follow without their own copy of the rule. In
   `crates/core/src/ai.rs`, the enemy's flow field and targets use only
   what it sees. Keep `core` deterministic (ADR-0004).
3. **The player's view**: `BattleScreen::scene` leaves out units the
   player can't see and adds a darkness layer (the choice in Context);
   the threat arrows, Danger Zone, unit cycling, info panel and forecast
   use `visible_to(Faction::Player)`. Tests read the scene (ADR-0038).
4. **The hints**: a view of the unseen enemies within 10 tiles by
   direction from the party (no tiles in it), and in each skin the eyes
   (positions jittered round the direction from a hash of the turn, an
   extra pair that comes and goes) or the red glow on the light's edge.
   The Options row and its saved setting (default Eyes).
5. **The look** in every skin: the glyph skin dims a dark tile's colours;
   the sprite skin shades it with `lighting.rs`'s night recipe (or a
   `dark` recipe); the Playdate skin uses a dither from its pattern map
   (1253). 0088's pictures (local, the bought art) are the reference:
   a dark navy wash with soft edges round each unit's light.
6. **Test data**: the test delve's floors (`assets-test/delves/`) become
   dark.

## Acceptance criteria

- [x] A unit on a tile the player can't see is not in the map scene, the
      threat arrows or unit cycling, and can't be attacked
      (`CommandError`), in tests that read the scene and the state.
- [x] The enemy AI and the bots never target a unit their side can't see
      (property test over random play with `legal_commands`).
- [x] The hints' view holds directions and a fuzzy count, never a tile;
      the eyes never sit on an enemy's tile (unit tests); the Options row
      switches Eyes and Red glow and is saved.
- [x] frame-png pictures of a dark floor with each hint in the glyph,
      picture and Playdate looks in the PR (cropped to the panel: no
      bought art in the repository); a look test reads a dark tile's
      colours.
- [x] The test delve is still won by the `BaselineBot` headless.
- [x] What is left to judge by playing is in the Completion notes.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `visible_to`; refused commands at hidden units; the hints' view
  and the eyes' placement.
- Property: over random seeds and play, no side acts on a unit it can't
  see; generated dark floors stay valid.
- Snapshot / integration: the scene of a dark floor with each hint; a
  whole test delve played headless; save and load on a dark floor.

## Completion notes

**Done.** Delve floors are dark, as 0088 decided:

- **Sight** (`crates/core/src/battle/sight.rs`): a map is dark when its
  `BattleMap::dark` is set: every delve floor, generated or the
  authored last one (`trpg_content::delve::floor_battle`), or a battle
  file with `dark: true` (`assets/battles/README.md`). It is saved with
  the battle and left out of a lit one's save.
  `BattleState::visible_to(_with)`, `sees`, `seen_units` and `hints` are
  the one rule; `check` refuses an attack or attack spell at a unit the
  acting side wouldn't see from the tile it attacks from
  (`CommandError::Unseen`), so `legal_commands`, the AI and the bots
  follow it.
- **The AI** (`ai.rs`) targets, walks towards and fears only the units
  its side sees. An enemy that sees nobody waits where it is (the rule
  it already had for "no target it can walk to"). The player's side,
  which the AI plays only for the bots, walks towards its strongest
  hint, so the `BaselineBot` still wins the test delve in the dark.
- **The screen** leaves out the units the player doesn't see: the
  scene, the cursor (hover, info, Confirm on its tile), the threat
  arrows, the danger zone, the info screen's cycling, and an enemy's
  move made wholly in the dark (no pan, no walk; a fight it starts
  plays as any does). Unit cycling only ever visits the player's ready
  units, so it had nothing to hide. The forecast only opens on targets
  the battle accepts, so it follows `CommandError::Unseen`.
- **The hints** (`screens/battle/dark.rs`): the scene's `dark` layers,
  the unlit tiles and either the eyes or the red glow, as the new
  Options row `Unseen enemies: Eyes / Red glow` (default Eyes, saved,
  left out of a save at the default) says.
- **The look** (`map_view/darkness.rs`): an unlit tile is shaded by the
  new `dark` light of `data/lighting.ron` (`dark_edge` on the light's
  edge, for a soft edge): the glyph look shades its cells' colours, the
  picture look draws its ground again in it, and the Playdate fills it
  with a 25% dither under its black glyphs (`map_unlit` in its palette).
  Eyes are `••` in the palette's gold (`text_highlight`; the picture
  look: `images/dark_eyes.png`, our own 9×3 picture); the glow washes the
  light's edge towards the enemy's red (the Playdate: horizontal lines).
  The PC palettes got no colours of their own: the palette sampler's
  layout has room for no more (`debug.rs`, `PALETTE_HEADROOM`).

**Deviations.** Darkness is a set of scene layers the game's own skins
paint (`scene::dark`), not ranges the kit paints. The kit would draw
them as ranges, and it has no light per tile, so the picture look draws
the ground a second time. Both are marked `engine-friction: engine#3286`. The
test delve needed no data change: `floor_battle` makes every floor
dark.

**Follow-ups.** 1457 (Nick's decision: moving into, or peeking at, an
enemy you can't see); 1458 (the workarounds go once the pin has engine#3286, the tactics
kit's per-tile light, which Nick said yes to on 2026-12-03).

### For the Act 1 playtest (1064)

*Claude's starting rules* (the design says only "2 tiles", "enemies see
by the same rule" and the two hints):

- **Sight's shape:** a unit sees the 5 × 5 square round it without its
  four corners (21 tiles). Walls don't block it.
- **Shared sight:** the player's units and the green allies see
  together; enemies see together. A unit's own side always sees it.
- **Ranged attacks in the dark:** a unit may shoot a target 3 or more
  tiles away only if some unit of its side sees the target.
- **Enemies that see nobody wait** where they are, even a woken guard.
  On a floor with few enemies, the party has to go looking.
- **A move through a hidden enemy** is planned as on a lit map: the
  enemy's tile is a hole in the move range, which hints at where it
  stands. **Peeking:** while a moved unit's action menu is open, it
  sees from the end of its path, and Cancel takes the move back.
  Both wait for Nick's answer in 1457.
- **An enemy acting wholly in the dark** isn't shown (no pan, no walk).
  If it attacks one of your units from the dark, the fight plays as
  usual and names it, and the map still hides its tile.
- **Area effects** (a Push, a heal round a unit) reach only units next
  to or near the user, so they're always seen. A spell cast on a tile
  that holds a hidden unit is refused as an occupied tile, a small
  hint.
- **Eyes:** two pairs for one enemy, three for two or three, four for
  four or more; each blinks on its own beat and is away a third of a
  longer one. They sit 3–4 tiles from your nearest unit when the enemies
  are close, 5–6 when near and 7–10 when far, in their direction from
  the party's centre (eight directions). They never sit on a unit, never
  side by side, and move only when the turn or your light changes.
- **Red glow:** the lit tiles at the light's edge on the enemies' side,
  in three strengths: faint for one far enemy, strong for many or close
  ones. It pulses slowly.
- **The look's numbers** (all tunable): the `dark` and `dark_edge`
  lights (`data/lighting.ron`), for both looks; glow strengths 32%, 48%
  and 64%. On the Playdate the glow is one pattern for all three
  strengths. On the picture look the eyes are small (9 × 3 pixels of
  art), and the glow over grass reads tan more than red.
