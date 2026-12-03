---
id: "1099"
title: "Materials and forging rules, gated by chapter"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0087", "1091", "1434"]
nick_input: answer-first
completed:
---

# 1099 — Materials and forging rules, gated by chapter

## Context

Nick's storefront-hook search (2026-11-16) ended on legendary beasts
hidden at the bottom of dungeon delves. Their reward is **forging**. Nick
on the balance: "we shouldnt go overboard with [traits] or else we turn
from SRPG to looter", and "we need gated progression gates like you
cannot get tier 3 weps super early … we can prob gate based on
act/chapter like we're doing w steel".

This ticket builds the rules and the data; the screen is 1275, a broken
part's material is 1098, and the grinder bot that keeps crafting
optional is 1276. **The rules are 0087's answers** in
`docs/design/weapons-and-items.md` (*Forging*) and
`docs/design/beasts.md` (*Breaks*, *Drops at the kill*, *The trade
shop*); the trait list is 1434's. Where they differ from the sketch
here, the decision wins. 0087 decided (2026-11-30):

- **Forging is onto a base weapon** the player owns (Iron, Steel…), with
  beast materials and gold, at a town Blacksmith. The result is the same
  weapon, forged: same kind, tier and rank, with **traits** and better
  numbers.
- **Numbers:** at most Mt +2, Hit +10, Crit +10 over the base, and Mt
  never reaching the next tier's weapon of the same kind (at most its
  Mt − 1). Weight, range, durability and repair price stay the base's.
- **Trait slots by the base's tier:** Iron and Steel 1, the next tier 2,
  the top tier 3. A beast's element (0085) comes on top, not a slot.
- **Moving up is disenchanting:** a forged weapon's traits come off onto
  a new base; the old weapon goes back to its plain base (*the agent's
  starting rules*: the boosts aren't moved, it costs gold).
- **Materials:** each part's rare material, the body's commons, and a
  **generic material** (delve floors and beast fights). **No farming:**
  each beast is fought once.
- **The trade shop:** once a beast is slain, it sells that beast's parts
  for the generic material (*tunable*: common 3, rare 15); *the agent's
  starting rule*: a tab of every town Blacksmith.

What it builds on:

- **Items** (`crates/core/src/item.rs`): `ItemDef` (Weapon, Armour,
  Accessory, Consumable, Seal), `ItemTable`, `WeaponDef` (its `special`
  and `WeaponPassive::mods` are the model for a built-in effect),
  `WeaponInstance { def, durability_left }` and the party `Stock`.
  Loaded by `crates/content/src/item.rs` (`RawWeapon`, …) from
  `assets/data/items.ron`, the public stand-in of the private
  `content/data/items.ron` (ADR-0117).
- **The chapter gate** of the basic shop: `shop::Unlock::Chapter(n)` and
  `BasicStock::shop(chapter)` (`crates/core/src/shop.rs`,
  `crates/content/src/basic_shop.rs`), the number from
  `ChapterDef::number` (`crates/ui/src/flow.rs`, `basic_shop`). Iron from
  Chapter 2, Steel from Chapter 5, a third tier at Act 2 a placeholder.
- **Trades between battles**: `Campaign::trade` with `TownTrade`
  (`crates/core/src/worldmap.rs`) and `shop.rs`'s `buy`, `sell`,
  `repair`, `pay`, each checking before it changes anything. Repairs of
  rare weapons with materials were deferred "until materials exist"
  (`weapons-and-items.md`, *Durability*).
- **Combat**: `CombatMods` and `Unit::combat_input`, which already add a
  special weapon's passive to each of its strikes.
- **Element states on tiles** (1091: `BattleState::react`,
  `Event::TileStateChanged`), for a trait that leaves a state (step 6).
- **Delve hauls** (1277, 2026-12-02: `trpg_core::delve::Haul`): a
  delve's finds wait in its haul and come home only through a Way Out
  (`Campaign::leave_delve`, `go_home`). Materials join the haul too, paid
  out through `Campaign::gain_material` on the way home, and delve floors
  drop a little of the **generic material** each (0087, *tunable*): add
  a `materials` field to `Haul` (left out of the save while empty) and a
  per-floor amount to `DelveDef` / `delves/*.ron`.

## Nick input

**Answer first:** ticket 0087. Nothing is asked after merge: it is
verified by tests; the agent's starting rules and anything left to judge
by playing go in the Completion notes for the Act 1 playtest's
checklist (1064) or the next playtest after this chain.

## Scope

**In:**
- A **material** item kind (rare, common, generic), kept in the party
  `Stock` as counted items.
- **Forged weapons**: a base weapon with **traits** (1434's table) and
  number boosts, and the traits' effects in combat.
- **Recipes** (base kind or weapon + materials + gold → the traits and
  boosts it gives), in a new data table; **tiers** with their trait slots
  and chapter unlocks.
- `Campaign::forge` and `Campaign::disenchant`, checked before they
  change anything; `Campaign::gain_material` for every source.
- **The trade shop's rules:** what it stocks (the slain beasts' parts:
  the campaign remembers which beasts were slain) and its prices in the
  generic material; `Campaign::trade_material`.
- Content checks: a forged weapon never passes 0087's caps, never more
  traits than its tier's slots, recipes name real weapons and materials.
- Public stand-in data, test data, and the real data in the private
  repository (`content-change` skill).

**Out (do not do):**
- The forge and trade screens (1275). A broken part's material (1098).
  Beasts and their parts (1095–1097). The grinder bot (1276). Delve loot (1277) and hunts
  (1279): they hand materials over through `Campaign::gain_material`.
- Forging armour or accessories, forging at an on-map Blacksmith or in
  Preparations (0087: town Blacksmiths only, a starting rule).
- Materials as rewards for stars or visions (0048's decision).
- The frost wyrm's own materials and recipes (1280).

## Implementation steps

1. Read *Forging* (`weapons-and-items.md`), `beasts.md`, *The grinder
   bot* (`playtest-bots.md`) and 1434's trait list. Measure the trait
   list: if more than about six traits need new combat code (not
   `CombatMods` fields that exist), or disenchanting and the trade shop
   push the estimate past about 2,000 lines, split it before coding with
   `write-ticket` (this number keeps materials, recipes, tiers and the
   traits that reuse `CombatMods`; the rest is a new ticket blocked by
   it, which 1275, 1276 and 1280 then name too).
   The sketch below models a forged weapon as another `ItemId` (`to`).
   Since disenchanting moves traits between bases, a forged weapon is
   more likely its base plus a forging (e.g. `WeaponInstance { def,
   durability_left, forged: Option<Forging { traits, boosts }> }`):
   this ticket chooses, in an ADR if it is a new pattern.
2. **Materials** (`item.rs`): `ItemDef::Material(MaterialDef { name,
   rarity, beast })` (rare, common or generic; the beast it comes from,
   if any), `ItemTable::material`, and the `name`/`price` arms. In
   `shop.rs`, no gold shop stocks a material; only the trade shop sells
   them (step 7). Every
   other `match` on `ItemDef` in `core`, `content`, `ui` and `bots` gets
   its arm (the Preparations pack takes consumables only; a material is
   never packed).
3. **Traits** (`item.rs`): `TraitId`, `ForgeTrait { name, effect:
   TraitEffect }` in a new `ItemTable::forge_traits` (battle data, so it
   stays in `GameTables::items`), and `WeaponDef::traits: Vec<TraitId>`.
   A weapon with traits is **forged**: `WeaponDef::is_forged`; no shop
   stocks one (`ShopKind::stocks`, as for `is_special`). `TraitEffect`
   has one variant per kind of effect 0087 lists; a trait made of combat
   numbers returns `CombatMods`, added in `Unit::combat_input` next to the
   passive's mods.
4. **Recipes and tiers** (new `crates/core/src/forge.rs`): `Tier { id,
   unlock: Unlock, caps: BTreeMap<WeaponKind, ItemId> }` (the shop weapon
   a forged weapon of that kind and tier may not outdo), `Recipe { id,
   from: ItemId, to: ItemId, tier, materials: Vec<(ItemId, u32)>, gold:
   Gold }`, `ForgeTable { tiers, recipes, trade }`, and
   `ForgeTable::recipes_for(&self, weapon, chapter) -> impl Iterator`.
   Reuse `Unlock` (so a special unlock, 0044, works here too).
5. **Forging** (`forge.rs` and `campaign.rs`): `forge(recipe, copy,
   stock, gold, chapter, items) -> Result<Forged, ForgeError>` checks the
   tier is reached, the copy is the recipe's `from`, the materials and the
   gold are there, then takes them and turns the copy into `to`
   (durability as 0087 says; if silent, full, *the agent's starting
   rule*). `Campaign::forge(&mut self, forge, items, chapter, order:
   &ForgeOrder) -> Result<Forged, ForgeError>` with `ForgeOrder { recipe,
   at: ForgeAt::{Stock(usize), Held { unit, slot }} }`, as `TownTrade`'s
   `RepairStock` and `RepairHeld`. On `Err` nothing changes. The chapter
   number is the caller's, as `BasicStock::shop` takes it. If 0087 makes
   a forged weapon's repair cost materials, `shop::repair` takes them
   too (and the *Durability* rule's deferral ends).
6. **On-hit traits.** A trait that does something on a hit (leaves a
   tile state, 0087's example) emits its event where the strike resolves
   (`crates/core/src/battle.rs` / `combat.rs`), so replays and rewind see
   it. **Either order with 1091** (which leaves forged element traits to
   this ticket): if 1091 is in `done/`, call its `react` (the tile's
   state, `Event::TileStateChanged`) here; if not, the content check
   refuses such a trait with "needs element states (1091)" and 1098,
   which needs both 1091 and this ticket, adds its effect.
7. **Materials in, and the trade shop.** `Campaign::gain_material(&mut
   self, item, count)` for every source (1098's won spoils, delve
   floors). The campaign remembers the slain beasts (e.g.
   `Campaign::slain_beasts`, saved with `#[serde(default,
   skip_serializing_if = …)]` so older saves load, ADR-0039); the trade
   shop stocks exactly their parts, priced in the generic material
   (`ForgeTable::trade` data, *tunable* common 3, rare 15), through
   `Campaign::trade_material(order) -> Result<…>`, checked first like
   `TownTrade`. **Disenchanting:** `Campaign::disenchant(from, onto)`
   moves the traits within the new base's slots, returns the old weapon
   to its plain base and takes the gold; refused over the slots.
8. **Content** (`trpg-content`): `RawMaterial` and `RawTrait` lists and
   `RawWeapon::traits` (serde default) in `item.rs`; a new
   `crates/content/src/forge.rs` modelled on `basic_shop.rs`
   (`FORGE_PATH = "data/forge.ron"`, `TableRon::<ForgeTable>` registered
   in `formats.rs`, `Content::forge`). Every error reported (ADR-0005):
   unknown item, a `from` or `to` that isn't a weapon, a `to` that isn't
   forged or not of `from`'s kind, a material that isn't one, an unknown
   tier or trait, more traits than the tier's slots, and **boosts over
   0087's caps** (Mt +2 and below the next tier's Mt, Hit +10, Crit +10). Add the real table,
   `assets-private/content/data/forge.ron`, to
   `.github/playtest-levers.sh`'s content arm (0172), and the stand-in
   `assets/data/forge.ron` only if the content has no forge table.
9. **Data**: the public stand-in `assets/data/forge.ron` and the
   materials and traits in `assets/data/items.ron` (plain, no story
   names), each format described in the file's comment as `basic_shop.ron`
   does; test materials, a test forged weapon and test recipes (ids
   `test_…`) in the test files' part (`bundle::test_part`, as
   `assets-test/data/characters.ron` is merged; give the item and forge
   loaders a test part if they lack one); the game's real tiers and
   traits, the generic material, and any recipe that isn't a beast's
   (those come with their beast, 1280), in the private `content/data/`
   through the `content-change` skill (a pull request there, the pin
   moved here).
10. Expected size: about 800 production lines (`forge.rs` about 250, like
    `shop.rs`'s 426 for less; the content loader about 200, like
    `basic_shop.rs`'s 199; items, campaign and traits about 350), plus
    tests and data: about 1,900 changed lines in all. Measure with `cargo
    xtask code-lines`; at 3× run `engine-friction` (ADR-0092).

## Acceptance criteria

- [ ] `forge::tests`: a recipe forges in its tier's chapter and is
      refused before it (`ForgeError::TierNotReached`), without the
      materials or the gold, or on another weapon; on every refusal the
      stock, gold and weapon are unchanged.
- [ ] `Campaign::forge` forges a stock copy and a held weapon; the
      forged copy keeps its slot and its equip.
- [ ] Each trait in 1434's list has a test that shows its effect in a
      combat (`combat` or `battle` tests), and a forged weapon's
      forecast matches the strike it forecasts.
- [ ] No gold shop stocks a material or a forged weapon; the trade shop
      stocks only slain beasts' parts, at their generic-material prices
      (`shop::tests`, `campaign` tests).
- [ ] Disenchanting moves the traits onto a later base within its slots,
      returns the old weapon to its plain base, and is refused over the
      slots (tests).
- [ ] The content check reports each bad recipe, trait and tier above
      (one test each), and passes on the real content with
      `cargo shuyi check`.
- [ ] A save made before the slain-beasts field loads (test).
- [ ] The PR's playtest job (`.github/workflows/playtest.yml`) reports
      every Act 1 battle's numbers unchanged from `main`'s (the bots'
      army never forges).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: materials in the stock, recipes per chapter, forging,
  disenchanting and trading and every refusal, each trait's effect, the
  content checks.
- Property: forging, disenchanting and trading never change gold, stock
  or weapon on `Err`; a forged weapon is never over 0087's caps or its
  tier's slots (generated recipes against the checker).
- Snapshot / integration: a battle replay with a forged weapon gives the
  same hash twice (determinism); the bots' Act 1 numbers unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
