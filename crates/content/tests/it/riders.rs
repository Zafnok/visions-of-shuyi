//! Getting off a horse with the game's own classes and items (ticket
//! 0334; `terrain.md`, *Getting off and back on a horse*): Tamsin (the
//! `sergeant`, a Rider) gets off before a Hound's Iron Spear reaches her,
//! and an Iron Rider on foot keeps `Armored`. The rules themselves are
//! tested in `trpg-core` (`battle::tests::mount`).

use std::sync::OnceLock;

use trpg_content::{Content, bundle, character_unit};
use trpg_core::{
    BattleMap, BattlePack, BattleSetup, BattleState, CharacterId, ClassId, Command, Event, Faction,
    GameMode, Grid, ItemId, LoadoutDef, Objective, Phase, Pos, Stock, SupportBook, Unit,
    UnitAction, UnitId, UnitTag,
};

fn content() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}")))
}

const TAMSIN: UnitId = UnitId(1);
const HOUND: UnitId = UnitId(2);

/// Tamsin at (0,0), a player lord here so the battle goes on; a Hound
/// rider with an Iron Spear at (3,0).
fn battle() -> BattleState {
    let c = content();
    let sergeant = c
        .characters
        .characters
        .get(&CharacterId("sergeant".into()))
        .unwrap_or_else(|| panic!("no sergeant"));
    let tamsin = character_unit(
        sergeant,
        TAMSIN,
        &c.classes,
        &c.items,
        Faction::Player,
        Pos::new(0, 0),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let tamsin = Unit {
        is_lord: true,
        ..tamsin
    };
    let rider = ClassId("rider".into());
    let hound = Unit::generic(HOUND, &rider, &c.classes, 2, Faction::Enemy, Pos::new(3, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    let spear = LoadoutDef {
        weapons: vec![ItemId::new("iron_spear")],
        ..LoadoutDef::default()
    };
    let hound = hound
        .with_loadout(&spear, &c.classes, &c.items)
        .unwrap_or_else(|e| panic!("{e}"));
    let plain = c.terrain.display.id_of("plain");
    let plain = plain.unwrap_or_else(|| panic!("no plain terrain"));
    let tables = c.tables();
    BattleState::new(BattleSetup {
        map: BattleMap::new("Riders", Grid::filled(8, 5, plain)),
        terrain: tables.terrain,
        classes: tables.classes,
        items: tables.items,
        spells: tables.spells,
        skills: tables.skills,
        arts: tables.arts,
        supports: tables.supports,
        bonds: SupportBook::default(),
        pack: BattlePack::default(),
        gold: 0,
        stock: Stock::default(),
        units: vec![tamsin, hound],
        reinforcements: vec![],
        objective: Objective::Rout { turn_limit: None },
        rewind_charges: 0,
        seed: 1,
        triggers: vec![],
        mode: GameMode::Classic,
        battle_notes: vec![],
        village: None,
    })
    .0
}

/// The name of `unit`'s movement type as it stands.
fn moves_as(s: &BattleState, id: UnitId) -> String {
    let unit = s.unit(id).unwrap_or_else(|| panic!("no unit {id:?}"));
    let class = s.classes().get(&unit.class);
    let class = class.unwrap_or_else(|| panic!("no class {:?}", unit.class));
    let index = usize::from(unit.movement_type(class).0);
    s.terrain().movement_types[index].clone()
}

/// The Hound's Iron Spear at Tamsin, from the tile beside her: whether it
/// is effective.
fn spear_is_effective(mut s: BattleState) -> bool {
    s.apply(&Command::EndPhase)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.phase(), Phase::Enemy);
    let attack = UnitAction::Attack {
        target: TAMSIN,
        slot: 0,
        active: None,
        art: None,
    };
    let preview = s
        .preview_attack(HOUND, Pos::new(1, 0), &attack)
        .unwrap_or_else(|e| panic!("{e}"));
    preview.forecast.attacker.effective
}

#[test]
fn tamsin_gets_off_before_the_hounds_spear_reaches_her() {
    if bundle::skip_without_the_game() {
        return;
    }
    let mut s = battle();
    assert_eq!(moves_as(&s, TAMSIN), "mounted");
    assert!(spear_is_effective(s.clone()), "×2 on her horse");
    let tamsin = s.unit(TAMSIN).unwrap().clone();
    let card = s.stat_card(&tamsin).unwrap();
    let (mov, spd) = (card.stats.mov, card.stats.spd);
    let events = s
        .apply(&Command::SetMount {
            unit: TAMSIN,
            on_foot: true,
        })
        .unwrap();
    assert_eq!(
        events,
        [Event::MountChanged {
            unit: TAMSIN,
            on_foot: true
        }]
    );
    assert_eq!(moves_as(&s, TAMSIN), "foot");
    let card = s.stat_card(s.unit(TAMSIN).unwrap()).unwrap();
    // Mov 7 → 5, Spd +2 (her own Spd is the data's, 6 since 0864: 6 → 8).
    assert_eq!((mov, card.stats.mov), (7, 5));
    assert_eq!(card.stats.spd, spd + 2);
    assert!(!spear_is_effective(s), "no ×2 on foot");
}

#[test]
fn every_mounted_class_can_get_off_and_an_iron_rider_keeps_armored() {
    if bundle::skip_without_the_game() {
        return;
    }
    let c = content();
    let names = &c.terrain.rules.movement_types;
    for class in c.classes.classes.values() {
        let mounted = names[usize::from(class.movement_type.0)] == "mounted";
        let on_foot = class.on_foot.map(|t| names[usize::from(t.0)].as_str());
        let want = match (mounted, class.tags.has(UnitTag::Armored)) {
            (false, _) => None,
            (true, false) => Some("foot"),
            (true, true) => Some("armored"),
        };
        assert_eq!(on_foot, want, "{}", class.id.0);
        assert!(!class.tags.has(UnitTag::Flying) || on_foot.is_none());
    }
    let iron = c.classes.get(&ClassId("iron_rider".into())).unwrap();
    assert_eq!(
        iron.on_foot.map(|t| names[usize::from(t.0)].as_str()),
        Some("armored")
    );
}
