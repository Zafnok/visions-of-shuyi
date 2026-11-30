---
id: "1098"
title: "A broken part falls as terrain and gives its material, and the kill's drops"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1096", "1091", "1099"]
nick_input: answer-first
completed:
---

# 1098 — A broken part falls as terrain and gives its material, and the kill's drops

## Context

Part of the legendary-beasts chain from Nick's storefront-hook search
(2026-11-16; 0085–0088, 0772, 1091–1099, 1275–1281). 1096 lets a beast's
parts break. This ticket is what a broken part **leaves**, and what the
beast gives when it falls. The materials feed forging (1099, 1275) and
the grinder bot's balance check (1276).

**The rules come from 0087's answers** in `docs/design/beasts.md`
(*Breaks: terrain, and the material*, *Drops at the kill*). 0087 decided
(2026-11-30), after an animation of a break freezing a river:

- **A broken part lands as terrain** beside the beast and stays for the
  fight (the ice claw's shards freeze the river into a bridge both sides
  can cross). Nick: lairs must be "very carefully constructed" so a break
  does something meaningful; that is each lair's content (1280).
- **No carving.** Nick: "just make the material be yours at break but
  only at fight win, no carve necessary". The part's material is
  credited at the break and kept only if the battle is won.
- **Every break gives that part's rare material** (each beast is fought
  once, so every break is its first); no stolen move needed.
- **When the beast falls, its body gives common materials, generously**
  ("enough for like half a party to upgrade", with some breaks), and the
  fight gives some of the generic material the trade shop takes (0087's
  starting rule).

Where they differ from the sketch here, the decision wins. What the
materials are called and what they forge into are 1099's and each
beast's.

**What the game does today, and what this builds on:**

- **Terrain changes in battle** (`crates/core/src/battle.rs`, module doc
  *Terrain* ~:70): the battle's own map copy changes only through
  `Event::TerrainChanged { pos, from, to }` (~:953); a tile cast
  (`cast_on_tile` ~:3379) and a raider's burning (`battle/village.rs`)
  make it. Movement and combat read the changed tile at once. Terrains
  and their glyphs are `assets/data/terrain.ron` (public); their pictures
  are the tilesets' (the test tileset made by `cargo xtask
  test-tileset`). Every map skin already paints any terrain, and the
  scene's `TileView::flashes` mark a change.
- **Element states on tiles** (1091, from 0085's answers in
  `docs/design/magic.md`, *Element states on tiles*): a tile holds one
  element state (`StateId`, kept in `BattleState::tile_states` as a
  `TileState`, read with `tile_state(pos)`) and an element meeting it
  reacts through its `ReactionTable` (`Event::TileStateChanged`, then
  `Event::TerrainChanged` if the terrain changes). A falling part's
  effect on the tiles around it (the shards freezing the river) is one of
  those states, set through 1091's code and events, never a second way
  of changing tiles.
- **Loot** (`battle.rs` `gain_loot` ~:3353): a chest's or a house's
  reward goes to the gold, the pack or the stock (`crates/core/src/item.rs`
  `Stock` ~:625); the stock carries into the campaign after the battle.
  **Materials** are 1099's item kind (`ItemDef::Material(MaterialDef
  …)`), counted in the party `Stock`; a reward outside a battle goes
  through 1099's `Campaign::gain_material`.
- The message line after a chest (`screens/battle/loot.rs`, `Got
  Potion.`) and the results screen's rewards after a won battle.
- **Every legal command** (`crates/core/src/legal.rs`): candidates per
  action kind, kept if `BattleState::check` accepts them; the bots and
  random-play tests use it.

## Nick input

**Answer first:** ticket 0087 (decided, above). Nothing else is asked
here. Verified by tests, `cargo shuyi frame-png` pictures in the PR
and the bots; what is left to judge by playing goes in the Completion
notes for the playtest of the first beast fight (1280).

## Scope

**In:**

- **Part data** (1096's beast table): per part, what it falls as (e.g.
  `falls_as: Some((terrain: "ice_shards", state: Some((state: "frozen",
  radius: 1))))`, the state a 1091 `StateId`), what it drops (a material
  id: its rare material); per beast, the body's drops at the kill (common
  materials and counts) and the generic material it gives. Checked at
  load: known terrains, states and materials.
- **Core** (ADR-0004; the new rules in `battle.rs`'s module doc):
  - **Falling as terrain.** Right after `Event::PartBroken` (1096), the
    part's tile becomes its `falls_as` terrain (`Event::TerrainChanged`)
    and its element state is laid around it through 1091's rules
    (`Event::TileStateChanged` and any reaction it sets off). The terrain
    stays for the rest of the battle. 1096 keeps a broken part on its
    tiles, so the remains land on the free tiles beside it that the part
    data names (*the agent's starting rule*), never under a unit.
  - **The material at the break:** `Event::PartDropped { part, material
    }`, kept in the battle's won-only rewards (e.g. `BattleState::spoils`,
    left out of a save when empty, ADR-0039).
  - **The drops at the kill:** when the beast falls (1096),
    `Event::BeastDropped { body, materials }` adds the body's common
    materials and its generic material to the spoils.
  - **On a win** the spoils go into the stock with the battle's other
    rewards (1099's `Campaign::gain_material`); on a loss or a restart
    they are gone.
- **Content:** the remains terrains in `assets/data/terrain.ron` (name,
  glyphs, colours, movement costs and bonuses: *starting rule*, rough
  ground that costs 2 and gives no bonus), their pictures in the test
  tileset; the test beast's parts in the stand-in `assets/data/beasts.ron`
  fall and drop test materials (1099's stand-in).
- **UI:** the message line at a break (`loot.rs`: `Rime Shard: yours if
  you win.`, *the agent's starting words*, in `assets/lang/en/ui.ron`)
  and the materials in the results screen's rewards after a win; 1097's
  part bar gets its "Drops …" line if 1097 is done (else 1097 adds it).
  The map shows the remains as terrain, so every skin paints them with no
  new skin code (ADR-0038); the Playdate's terrain look comes from the
  same tileset.
- **The bots:** nothing to choose (no carving); the grinder bot that
  counts every material is 1276.

**Expected size** (ADR-0092, ADR-0101): about 350 production lines (core
~180: remains, the fall, the spoils, the kill's drops; content ~80; UI
~90) and 400 of tests, about 1,000 changed lines with data and the
ticket. Comparable:
0313 (save the village: an action, a tile's state, a terrain change and
a reward) at about half its size.

**Out (do not do):**
- Forging, prices, the trade shop, where materials can be spent (1099,
  1275).
- Delve loot and keeping it only through a Way Out (1277).
- The grinder bot and its farming (1276).
- The real beasts' parts, terrains, materials and pictures (1280; the
  frost wyrm's in the private repository's content, `content-change`).
- A part's fall pushing or hurting units (none in 0087's sketch; if
  0087 asks for it, it is its own ticket).

## Implementation steps

1. Read `beasts.md`, 1091's element-state code and events, 1096's
   beast table and `PartBroken`, 1099's material kind, `battle.rs`
   (`gain_loot`, `cast_on_tile`), the results screen and `loot.rs`.
2. Part and beast data and their checks.
3. Core: the fall, the remains, the spoils, the kill's drops, the win;
   module docs.
4. Content (terrains, test tileset, test beast's data).
5. UI: the message line, the results' materials, the part bar's drop.
6. Snapshots, `frame-png` pictures and `cargo xtask playtest
   test_beast`.

## Acceptance criteria

- [ ] In `test_beast`, breaking a part turns its tile into its remains
      terrain beside it and lays its element state, through 1091's
      events (core tests).
- [ ] Every break gives that part's rare material into the spoils, and
      the beast's fall adds its body's commons and generic material
      (tests).
- [ ] After a won battle the spoils are in the campaign's stock; after a
      lost one they aren't (integration tests through
      `crates/core/src/campaign.rs`).
- [ ] A suspend and resume and a rewind keep the remains and the spoils;
      older saves load unchanged (tests).
- [ ] `cargo shuyi frame-png` pictures of remains on the map (glyph,
      picture and Playdate looks), the message line and the results'
      materials.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: part and beast data checks, the fall, remains, the spoils, the
  kill's drops.
- Property: over random `test_beast` play, the spoils hold exactly one
  rare material per broken part, and the stock gains them only on a win.
- Snapshot / integration: the message line, the results' materials, the
  remains in three skins, the save round trip.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
