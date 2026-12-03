//! Tests of delve files and floor battles (ticket 1277), on the test
//! delve (`assets-test/delves/test_delve.ron`).

use super::*;
use crate::chapter::roster_units;
use alloc::collections::{BTreeSet, VecDeque};
use trpg_core::{BattleState, GameMode, LeadGender, LeadProfile, MovementTypeId, Stock};

fn content() -> Content {
    crate::load_embedded().expect("content")
}

fn refs(c: &Content) -> DelveRefs<'_> {
    DelveRefs {
        battles: &c.battles,
        characters: &c.characters,
        items: &c.items,
        audio: &c.audio,
        terrain: &c.terrain.display,
    }
}

/// The problems of delve file `text`.
fn problems(c: &Content, text: &str) -> Vec<String> {
    let raw: RawDelve = parse_ron("test.ron", text).expect("parses");
    let mut found = Vec::new();
    build("test", raw, refs(c), &mut |m| found.push(m));
    found
}

/// Whether a unit moving as `mt` can walk from `from` to `to` on `map`.
fn reaches(battle: &BattleDef, c: &Content, mt: MovementTypeId, from: Pos, to: Pos) -> bool {
    let tiles = &battle.map.tiles;
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some(at) = queue.pop_front() {
        if at == to {
            return true;
        }
        for next in tiles.neighbors4(at) {
            let open = tiles
                .get(next)
                .is_some_and(|&t| c.terrain.rules.move_cost(t, mt).is_some());
            if open && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    false
}

/// A campaign in the test delve with the test lord and three others,
/// gone on to floor 1.
fn delving(c: &Content) -> (Campaign, DelveDef) {
    let ids: Vec<CharacterId> = ["lead", "test_knight", "test_archer", "test_mage"]
        .into_iter()
        .map(|id| CharacterId(id.into()))
        .collect();
    let lead = LeadProfile::new("Bot", LeadGender::Male);
    let roster = roster_units(c, &ids);
    let mut game = Campaign::new_game(GameMode::Classic, lead, "", roster, 0, Stock::default());
    let def = c.delve("test_delve").expect("the test delve").clone();
    game.start_delve(&def, "mine", &ids, 1).expect("starts");
    game.go_on().expect("goes on");
    (game, def)
}

#[test]
fn the_test_delve_loads_onto_the_test_world_with_its_level() {
    let c = content();
    let def = c.delve("test_delve").expect("the test delve");
    assert_eq!((def.floors, def.party, def.count), (3, (3, 6), 7));
    assert_eq!(def.music, DEFAULT_MUSIC);
    let map = &c.worldmaps["test_world"].map;
    let node = map.node("mine").expect("the delve's place");
    assert_eq!(node.level, Some(def.level));
    assert!(!node.kind.is_battle());
}

#[test]
fn a_delve_file_is_checked() {
    let c = content();
    let found = problems(
        &c,
        r#"(floors: 4, party: (2, 7), size: (6, 10), level: 1, enemies: 0,
            templates: ["nobody"], chests: 1, loot: [Gold(0), Item(("no_item"))],
            count: 7, rewinds: 3, last: "no_battle", music: "no_cue")"#,
    );
    assert_eq!(
        found,
        [
            "floors: a multiple of way_out_every (the last floor is a Way Out floor)",
            "party: from 3 to 6, smallest first",
            "size: each side from 8 to 64",
            "enemies, count and level: at least 1",
            "templates: no generic template \"nobody\"",
            "loot: Gold(0)",
            "loot: no item \"no_item\"",
            "last: no battle \"no_battle\"",
            "music: no music cue \"no_cue\"",
        ]
    );
}

#[test]
fn a_delve_of_one_party_size_and_no_chests_is_fine_and_a_last_floor_needs_the_slots() {
    let c = content();
    let file = |last: &str| {
        format!(
            r#"(floors: 3, party: (4, 4), size: (14, 10), level: 1, enemies: 1,
                templates: ["test_brigand"], chests: 0, loot: [], count: 7, rewinds: 3{last})"#
        )
    };
    assert_eq!(problems(&c, &file("")), [] as [String; 0]);
    let fits = file(r#", last: "test_escape""#).replace("(4, 4)", "(3, 3)");
    assert_eq!(problems(&c, &fits), [] as [String; 0]);
    let party = "party: from 3 to 6, smallest first";
    for (from, to, wanted) in [
        (
            "floors: 3",
            "floors: 0",
            "floors: a multiple of way_out_every (the last floor is a Way Out floor)",
        ),
        ("(4, 4)", "(3, 7)", party),
        ("(4, 4)", "(5, 4)", party),
        (
            "count: 7",
            "count: 0",
            "enemies, count and level: at least 1",
        ),
        (
            "level: 1",
            "level: 0",
            "enemies, count and level: at least 1",
        ),
        ("chests: 0", "chests: 1", "loot: chests need loot"),
    ] {
        let text = file("").replace(from, to);
        assert_eq!(problems(&c, &text), [wanted], "{to}");
    }

    let slots = c.battles["test"].player_slots.len();
    assert!(slots < 4, "the test battle has {slots} slots");
    assert_eq!(
        problems(&c, &file(r#", last: "test""#)),
        ["last: \"test\" needs a slot for each of the party"]
    );
}

#[test]
fn the_last_floor_may_be_an_authored_battle_the_party_takes_in_order() {
    let mut c = content();
    let delve = c
        .worldmaps
        .get_mut("test_world")
        .and_then(|m| m.delves.get_mut("test_delve"));
    delve.expect("the test delve").last = Some("test_escape".into());
    let (mut game, _) = delving(&c);
    let state = game.delve.as_mut().expect("in a delve");
    state.floor = 3;
    state.pack = vec![trpg_core::ItemId::new("potion")];
    let battle = floor_battle(&c, &game).expect("the lair");
    assert_eq!(battle.id, "test_escape");
    assert!(battle.map.dark, "a delve's last floor is dark too (1278)");
    assert!(!battle.preparations);
    assert_eq!(battle.default_pack, [trpg_core::ItemId::new("potion")]);
    let slots = c.battles["test_escape"].player_slots.len().min(4);
    let who: Vec<&str> = battle
        .player_slots
        .iter()
        .map(|s| s.character.0.as_str())
        .collect();
    let party = ["lead", "test_knight", "test_archer", "test_mage"];
    assert_eq!(who, party[..slots]);
}

#[test]
fn every_generated_floor_is_a_valid_dark_battle_whose_party_can_reach_the_hole() {
    let c = content();
    let (mut game, def) = delving(&c);
    let foot = c
        .terrain
        .rules
        .movement_type("foot")
        .unwrap_or(MovementTypeId(0));
    for seed in 0..64 {
        for floor in 1..=def.floors {
            let delve = game.delve.as_mut().expect("in a delve");
            (delve.seed, delve.floor) = (seed, floor);
            let battle = floor_battle(&c, &game).unwrap_or_else(|e| panic!("{e:?}"));
            assert!(battle.map.dark, "every floor is dark (1278)");
            assert_eq!(battle.enemies.len(), def.enemies as usize);
            assert_eq!(battle.player_slots.len(), 4);
            let Objective::WayDown { area, count } = battle.objective else {
                assert_eq!(floor, def.floors, "only the last floor has no hole");
                continue;
            };
            assert_eq!(count, def.count);
            let hole = Pos::new(area.x, area.y);
            for slot in &battle.player_slots {
                let to_hole = reaches(&battle, &c, foot, slot.pos, hole);
                assert!(
                    to_hole,
                    "seed {seed} floor {floor}: {:?} can't reach it",
                    slot.pos
                );
            }
        }
    }
}

#[test]
fn a_floor_after_a_cave_in_holds_the_units_left_behind_and_the_enemies_that_followed() {
    let c = content();
    let (mut game, def) = delving(&c);
    let first = floor_battle(&c, &game).expect("floor 1");
    let follower = first.enemies[0].clone();
    let delve = game.delve.as_mut().expect("in a delve");
    delve.floor = 2;
    delve.left_behind = vec![(CharacterId("test_mage".into()), 4)];
    delve.followers = vec![(follower.clone(), 6)];
    let battle = floor_battle(&c, &game).expect("floor 2");
    assert_eq!(battle.enemies.len(), def.enemies as usize + 1);
    let last = battle.enemies.last().expect("the follower");
    assert_eq!((last.hp, &last.class), (follower.hp, &follower.class));
    // Numbered after the four slots, the follower last.
    let ids: Vec<u32> = battle.enemies.iter().map(|u| u.id.0).collect();
    let wanted: Vec<u32> = (5..).take(def.enemies as usize + 1).collect();
    assert_eq!(ids, wanted);
    let mage = battle
        .player_slots
        .iter()
        .find(|s| s.character.0 == "test_mage");
    let group = &battle.player_slots[..3];
    let from_group = |pos: Pos| group.iter().map(|s| Pos::manhattan(pos, s.pos)).min();
    assert!(from_group(mage.expect("placed").pos).is_some_and(|d| d.abs_diff(4) <= 1));
    let (state, _) = BattleState::new(game.battle_setup(&battle, &c.tables()));
    assert_eq!(state.rewind_charges(), def.rewinds);
}
