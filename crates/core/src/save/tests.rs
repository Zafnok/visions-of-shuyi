use std::collections::BTreeMap;

use proptest::prelude::*;

use super::*;
use crate::battle::tests::{arb_setup, arb_unit, cast, item, setup};
use crate::battle::{BattleState, Command, GameMode};
use crate::campaign::TutorialLevel;
use crate::item::Stock;
use crate::lead::{LeadGender, LeadProfile};
use crate::legal_commands;
use crate::unit::{CharacterId, Unit};

fn campaign() -> Campaign {
    Campaign::new_game(
        GameMode::Casual,
        LeadProfile::new("Mara", LeadGender::Female),
        "ch01",
        cast(),
        100,
        Stock::default(),
    )
}

#[test]
fn a_chapter_save_is_of_this_version_and_holds_no_battle() {
    let save = SaveFile::chapter_cleared(campaign());
    assert_eq!(save.version, SAVE_VERSION);
    assert_eq!(save.campaign, campaign());
    assert_eq!(save.point, SavePoint::ChapterCleared);
}

#[test]
fn a_suspend_save_holds_the_battles_history() {
    let (mut s, _) = BattleState::new(setup(cast()));
    let mut history = BattleHistory::new(s.clone());
    s.apply(&Command::EndPhase).unwrap();
    history.push(Command::EndPhase);
    let save = SaveFile::suspended(campaign(), history.clone());
    assert_eq!(save.version, SAVE_VERSION);
    assert_eq!(save.campaign, campaign());
    assert_eq!(save.point, SavePoint::Battle(Box::new(history)));
}

#[test]
fn a_save_made_in_the_beast_phase_loads_back_into_it() {
    use crate::battle::Phase;
    use crate::battle::tests::{p, unit};
    use crate::unit::Faction;
    let mut units = cast();
    units.push(unit(5, Faction::Beast, p(4, 4)));
    let setup = setup(units);
    let tables = crate::GameTables {
        terrain: setup.terrain.clone(),
        classes: setup.classes.clone(),
        items: setup.items.clone(),
        spells: setup.spells.clone(),
        skills: setup.skills.clone(),
        arts: setup.arts.clone(),
        supports: std::sync::Arc::default(),
    };
    let (mut s, _) = BattleState::new(setup);
    let mut history = BattleHistory::new(s.clone());
    for _ in 0..2 {
        s.apply(&Command::EndPhase).unwrap();
        history.push(Command::EndPhase);
    }
    assert_eq!(s.phase(), Phase::Beast);
    let text = ron::to_string(&SaveFile::suspended(campaign(), history)).unwrap();
    let back: SaveFile = ron::from_str(&text).unwrap();
    let SavePoint::Battle(mut loaded) = back.point else {
        panic!("not a battle save");
    };
    loaded.restore_tables(&tables);
    let resumed = loaded.state_at(loaded.len());
    assert_eq!(resumed.phase(), Phase::Beast);
    assert_eq!(
        resumed.unit(crate::UnitId(5)).map(|u| u.faction),
        Some(Faction::Beast)
    );
    assert_eq!(
        ron::to_string(&resumed).unwrap(),
        ron::to_string(&s).unwrap()
    );
}

#[test]
fn the_header_reads_the_version_of_any_save() {
    let mut save = SaveFile::chapter_cleared(campaign());
    let text = ron::to_string(&save).unwrap();
    let header: SaveHeader = ron::from_str(&text).unwrap();
    assert_eq!(header.version, SAVE_VERSION);
    assert!(header.is_current());
    for version in [SAVE_VERSION - 1, SAVE_VERSION + 1] {
        save.version = version;
        let text = ron::to_string(&save).unwrap();
        let header: SaveHeader = ron::from_str(&text).unwrap();
        assert_eq!(header.version, version);
        assert!(!header.is_current());
    }
    // A save from a build whose other fields have changed shape.
    let other = "SaveFile(version:7,campaign:(era:\"old\"),elsewhere:[1,2])";
    assert_eq!(
        ron::from_str::<SaveHeader>(other).map(|h| (h.version, h.is_current())),
        Ok((7, false))
    );
    assert!(ron::from_str::<SaveFile>(other).is_err());
    assert!(ron::from_str::<SaveHeader>("not a save").is_err());
}

/// Every tutorial level is saved and read back; `Full` is left out of the
/// save, so a save made before the level existed (which has none) loads
/// as `Full` (0835).
#[test]
fn the_tutorial_level_is_saved_and_an_old_save_loads_as_full() {
    for level in [
        TutorialLevel::Full,
        TutorialLevel::Short,
        TutorialLevel::None,
    ] {
        let mut game = campaign();
        game.tutorial = level;
        let text = ron::to_string(&SaveFile::chapter_cleared(game)).unwrap();
        assert_eq!(text.contains("tutorial:"), level != TutorialLevel::Full);
        let back: SaveFile = ron::from_str(&text).unwrap();
        assert_eq!(back.campaign.tutorial, level);
    }
    let old = ron::to_string(&SaveFile::chapter_cleared(campaign())).unwrap();
    assert!(!old.contains("tutorial"));
    let back: SaveFile = ron::from_str(&old).unwrap();
    assert_eq!(back.campaign.tutorial, TutorialLevel::Full);
    assert_eq!(campaign().tutorial, TutorialLevel::Full);
}

/// The lessons done are saved and read back; none are left out of the
/// save, so a save made before lessons existed loads with none (0456).
#[test]
fn the_lessons_done_are_saved_and_an_old_save_has_none() {
    let mut game = campaign();
    assert!(game.lessons_done.is_empty());
    let old = ron::to_string(&SaveFile::chapter_cleared(game.clone())).unwrap();
    assert!(!old.contains("lessons_done"));
    let back: SaveFile = ron::from_str(&old).unwrap();
    assert!(back.campaign.lessons_done.is_empty());
    game.lessons_done = ["cursor".to_owned(), "rewind".to_owned()].into();
    let text = ron::to_string(&SaveFile::chapter_cleared(game.clone())).unwrap();
    assert!(
        text.contains("lessons_done:[\"cursor\",\"rewind\"]"),
        "{text}"
    );
    let back: SaveFile = ron::from_str(&text).unwrap();
    assert_eq!(back.campaign, game);
}

prop_compose! {
    fn arb_campaign()(
        roster in prop::collection::vec(arb_unit(), 0..=6),
        casual in any::<bool>(),
        tutorial in prop::sample::select(vec![
            TutorialLevel::Full,
            TutorialLevel::Short,
            TutorialLevel::None,
        ]),
        female in any::<bool>(),
        name in "[A-Za-z' -]{1,12}",
        chapter in "[a-z0-9_]{0,8}",
        gold in any::<u32>(),
        playtime_s in any::<u64>(),
        flags in prop::collection::btree_map("[a-z_]{1,8}", any::<bool>(), 0..=4),
        lessons_done in prop::collection::btree_set("[a-z_]{1,8}", 0..=3),
        potions in 0u32..=5,
        spare in prop::option::of(arb_unit()),
    ) -> Campaign {
        let roster: Vec<Unit> = roster
            .into_iter()
            .enumerate()
            .map(|(i, u)| Unit { character: Some(CharacterId(format!("c{i}"))), ..u })
            .collect();
        let mut stock = Stock::default();
        if potions > 0 {
            stock.items = BTreeMap::from([(item("potion"), potions)]);
        }
        // A used weapon in the stock keeps its wear.
        stock.weapons = spare
            .iter()
            .flat_map(|u| u.loadout.weapons.iter().flatten().cloned())
            .collect();
        let gender = if female { LeadGender::Female } else { LeadGender::Male };
        let mode = if casual { GameMode::Casual } else { GameMode::Classic };
        let mut campaign =
            Campaign::new_game(mode, LeadProfile::new(name, gender), chapter, roster, gold, stock);
        campaign.tutorial = tutorial;
        campaign.lessons_done = lessons_done;
        campaign.flags = flags;
        campaign.playtime_s = playtime_s;
        campaign
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 256,
        ..ProptestConfig::with_cases(96)
    })]

    #[test]
    fn a_chapter_save_round_trips_through_ron(campaign in arb_campaign()) {
        let save = SaveFile::chapter_cleared(campaign);
        let text = ron::to_string(&save).unwrap();
        let back: SaveFile = ron::from_str(&text).unwrap();
        prop_assert_eq!(&back, &save);
        prop_assert_eq!(ron::to_string(&back).unwrap(), text);
    }

    /// A battle played some way, suspended and read back, is the same
    /// battle to the byte, and goes on the same way.
    #[test]
    fn a_suspend_save_round_trips_through_ron(
        campaign in arb_campaign(),
        setup in arb_setup(),
        choices in prop::collection::vec(any::<u16>(), 0..40),
        more in prop::collection::vec(any::<u16>(), 0..10),
    ) {
        let tables = (
            setup.terrain.clone(),
            setup.classes.clone(),
            setup.items.clone(),
            setup.spells.clone(),
            setup.skills.clone(),
            setup.arts.clone(),
        );
        let (mut s, _) = BattleState::new(setup);
        let mut history = BattleHistory::new(s.clone());
        for choice in choices {
            if s.outcome().is_some() {
                break;
            }
            let legal = legal_commands(&s);
            let cmd = legal[usize::from(choice) % legal.len()].clone();
            prop_assert!(s.apply(&cmd).is_ok());
            history.push(cmd);
        }
        let save = SaveFile::suspended(campaign, history.clone());
        let text = ron::to_string(&save).unwrap();
        let back: SaveFile = ron::from_str(&text).unwrap();
        prop_assert_eq!(ron::to_string(&back).unwrap(), text);
        prop_assert_eq!(&back.campaign, &save.campaign);
        let SavePoint::Battle(mut loaded) = back.point else {
            return Err(TestCaseError::fail("not a battle save"));
        };
        let (terrain, classes, items, spells, skills, arts) = tables;
        loaded.restore_tables(&crate::GameTables {
            terrain,
            classes,
            items,
            spells,
            skills,
            arts,
            supports: std::sync::Arc::default(),
        });
        prop_assert_eq!(loaded.charges_left(), history.charges_left());
        prop_assert_eq!(loaded.commands(), history.commands());
        let mut resumed = loaded.state_at(loaded.len());
        prop_assert_eq!(ron::to_string(&resumed).unwrap(), ron::to_string(&s).unwrap());
        // The same commands after the save do the same things.
        for choice in more {
            if s.outcome().is_some() {
                break;
            }
            let legal = legal_commands(&s);
            let cmd = legal[usize::from(choice) % legal.len()].clone();
            prop_assert_eq!(resumed.apply(&cmd), s.apply(&cmd));
        }
        prop_assert_eq!(ron::to_string(&resumed).unwrap(), ron::to_string(&s).unwrap());
    }
}
