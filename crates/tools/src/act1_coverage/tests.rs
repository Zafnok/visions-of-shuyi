use super::*;

use trpg_core::worldmap::{SideQuest, WorldNode};

/// A chapter with one speaker placed without a portrait beside one with,
/// a lead with a class that has art and a unit whose class has none.
fn chapter() -> Chapter {
    let unit = |character: Option<&str>, class: &str| Placed {
        character: character.map(str::to_owned),
        class: class.to_owned(),
    };
    Chapter {
        number: 2,
        battle: true,
        script: true,
        speakers: ["lead", "stranger"].map(str::to_owned).into(),
        units: vec![
            unit(Some("lead"), "exile"),
            unit(None, "archer"),
            unit(None, "swordsman"),
        ],
        looks: vec![
            ("ch02".to_owned(), DEFAULT_TILES.to_owned()),
            ("cellar".to_owned(), "indoor".to_owned()),
        ],
        music: vec![("ch02".to_owned(), true), ("cellar".to_owned(), false)],
        seals: BTreeSet::new(),
        army: ["lead", "sergeant"].map(str::to_owned).into(),
        ..Chapter::default()
    }
}

/// Art for the lead's portrait, the archer and the exile on the battle
/// screen, and only the archer on the map.
fn art() -> Art {
    let set = |ids: &[&str]| ids.iter().map(|s| (*s).to_owned()).collect();
    Art {
        portraits: set(&["lead_m"]),
        battlers: set(&["exile", "archer"]),
        units: set(&["archer"]),
        backdrops: set(&["mountain"]),
    }
}

fn says(cells: &[Cell]) -> Vec<String> {
    cells.iter().map(Cell::says).collect()
}

#[test]
fn each_column_counts_the_chapter() {
    let voice = BTreeMap::from([(
        2,
        LineCounts {
            voiced: 3,
            stale: 1,
            missing: 1,
        },
    )]);
    let art = art();
    let inputs = Inputs {
        art: Some(&art),
        voice: Some(&voice),
        pairs: &[],
        seals: 3,
    };
    assert_eq!(
        says(&row(&chapter(), &inputs)),
        [
            "ok", "ok", "ok", "1/2", "2/3", "1/3", "3/5", "1/2", "1/2", "missing", "missing"
        ]
    );
}

#[test]
fn a_support_pair_counts_once_both_have_joined() {
    let pairs = [
        ("lead".to_owned(), "sergeant".to_owned()),
        ("lead".to_owned(), "poacher".to_owned()),
    ];
    let inputs = Inputs {
        art: None,
        voice: None,
        pairs: &pairs,
        seals: 0,
    };
    let cells = row(&chapter(), &inputs);
    assert_eq!(cells[10], Cell::Part(1, 2));
}

#[test]
fn without_the_art_or_the_voices_their_columns_are_skipped() {
    let inputs = Inputs {
        art: None,
        voice: None,
        pairs: &[],
        seals: 0,
    };
    let cells = says(&row(&chapter(), &inputs));
    for i in [3, 4, 5, 7] {
        assert_eq!(cells[i], "no art checkout", "column {}", COLUMNS[i]);
    }
    assert_eq!(cells[6], "no voice checkout");
}

#[test]
fn a_chapter_with_nothing_is_missing_everywhere() {
    let art = art();
    let voice = BTreeMap::new();
    let inputs = Inputs {
        art: Some(&art),
        voice: Some(&voice),
        pairs: &[],
        seals: 3,
    };
    let empty = Chapter {
        number: 7,
        ..Chapter::default()
    };
    let cells = says(&row(&empty, &inputs));
    assert!(cells.iter().all(|c| c == "missing"), "{cells:?}");
}

#[test]
fn a_seal_given_counts_of_those_defined() {
    let mut chapter = chapter();
    chapter.seals.insert("master_seal".to_owned());
    let inputs = Inputs {
        art: None,
        voice: None,
        pairs: &[],
        seals: 3,
    };
    assert_eq!(row(&chapter, &inputs)[9], Cell::Part(1, 3));
}

#[test]
fn a_deferral_covers_a_cell_that_is_not_ok() {
    let deferred = deferrals(r#"[(chapters: (2, 8), column: "voice", by: "0766")]"#).unwrap();
    let merged = |cell, n, column| merge(cell, n, column, &deferred);
    assert_eq!(
        merged(Cell::Missing, 2, "voice"),
        Cell::Deferred("0766".into())
    );
    assert_eq!(
        merged(Cell::Part(1, 4), 8, "voice"),
        Cell::Deferred("0766".into())
    );
    assert_eq!(merged(Cell::Missing, 1, "voice"), Cell::Missing);
    assert_eq!(merged(Cell::Missing, 9, "voice"), Cell::Missing);
    assert_eq!(merged(Cell::Missing, 2, "faces"), Cell::Missing);
    assert_eq!(merged(Cell::Ok, 2, "voice"), Cell::Ok);
    let skipped = Cell::Skipped("no voice checkout");
    assert_eq!(merged(skipped.clone(), 2, "voice"), skipped);
    assert_eq!(Cell::Deferred("0766".into()).says(), "deferred (0766)");
}

#[test]
fn the_deferrals_file_names_only_columns_of_the_table() {
    let shipped = deferrals(DEFERRED).unwrap();
    assert_eq!(shipped.len(), 2);
    assert!(deferrals(r#"[(chapters: (1, 1), column: "hats", by: "0001")]"#).is_err());
    assert!(deferrals("not ron").is_err());
}

#[test]
fn the_table_has_a_row_a_chapter_and_the_deferrals_in_it() {
    let deferred = deferrals(r#"[(chapters: (2, 2), column: "seals", by: "0606")]"#).unwrap();
    let inputs = Inputs {
        art: None,
        voice: None,
        pairs: &[],
        seals: 1,
    };
    let chapters: Vec<Chapter> = CHAPTERS
        .map(|number| Chapter {
            number,
            ..Chapter::default()
        })
        .collect();
    let table = table(&chapters, &inputs, &deferred);
    let lines: Vec<&str> = table.lines().collect();
    assert_eq!(lines.len(), 9);
    assert!(lines[0].starts_with("chapter"));
    assert!(lines[0].contains("battle art"));
    assert!(lines[2].starts_with("Ch2 "));
    assert!(lines[2].contains("deferred (0606)"));
    assert!(!lines[3].contains("deferred"));
    assert!(lines[8].starts_with("Ch8 "));
}

#[test]
fn the_list_names_what_each_count_lacks() {
    let art = art();
    let inputs = Inputs {
        art: Some(&art),
        voice: None,
        pairs: &[],
        seals: 0,
    };
    let list = list(&[chapter()], &inputs);
    assert!(list.starts_with("Ch2\n"), "{list}");
    assert!(
        list.contains("speakers without faces: stranger\n"),
        "{list}"
    );
    assert!(
        list.contains("units without battle art: swordsman\n"),
        "{list}"
    );
    assert!(
        list.contains("units without map art: lead (exile), swordsman\n"),
        "{list}"
    );
    assert!(
        list.contains("battles without their own backdrop: cellar\n"),
        "{list}"
    );
    assert!(list.contains("battles without music: cellar"), "{list}");
}

#[test]
fn the_speakers_placed_count_in_choices_and_if_blocks() {
    let source = "@scene a\n@left test_lord neutral\ntest_lord: Hello.\n\
                  @if test_knight\n@right test_knight neutral\ntest_knight: Late.\n\
                  @right clear\n@endif\n\
                  @choice\n* wry: Hello.\n  @right test_archer neutral\n  > Hello.\n  @right clear\n\
                  * blunt: No.\n  > No.\n@endchoice\n@end\n";
    let dialogue =
        trpg_content::dialogue::from_sources(&[("t.dlg", source)], None, None, None, None).unwrap();
    let placed = placed(dialogue.get("a").unwrap());
    assert_eq!(
        placed,
        ["test_archer", "test_knight", "test_lord"]
            .map(str::to_owned)
            .into()
    );
}

#[test]
fn a_place_opens_in_the_chapter_its_conditions_wait_for() {
    let node = |id: &str, kind: NodeKind, opens_when: Vec<NodeCondition>| WorldNode {
        id: id.to_owned(),
        kind,
        level: None,
        opens_when,
        hidden: false,
    };
    let quest = || {
        NodeKind::SideQuest(SideQuest {
            battle: "b".to_owned(),
            ..SideQuest::default()
        })
    };
    let cleared = |id: &str| NodeCondition::Cleared(id.to_owned());
    let map = WorldMap {
        nodes: vec![
            node("start", NodeKind::Empty, vec![]),
            node("hall", NodeKind::StoryBattle("ch04".into()), vec![]),
            node("road", quest(), vec![cleared("start")]),
            node("after", quest(), vec![cleared("hall")]),
            node(
                "later",
                quest(),
                vec![cleared("after"), NodeCondition::NotBuilt],
            ),
            node(
                "ch6",
                quest(),
                vec![NodeCondition::Chapter(vec!["ch07".into(), "ch06".into()])],
            ),
            node("unknown", quest(), vec![cleared("nowhere")]),
        ],
        ..WorldMap::default()
    };
    let number = |c: &str| c.strip_prefix("ch")?.parse().ok();
    let at = node_chapters(&map, &number, 4);
    let want: BTreeMap<String, u32> = [
        ("start", 4),
        ("hall", 4),
        ("road", 4),
        ("after", 5),
        ("later", 5),
        ("ch6", 6),
        ("unknown", 4),
    ]
    .map(|(id, n)| (id.to_owned(), n))
    .into();
    assert_eq!(at, want);
}

/// The command on the game's own content: eight chapter rows, the
/// systems section, and no character's id in the default output.
#[test]
fn the_report_on_the_embedded_content_has_eight_chapters() {
    let content = load().unwrap();
    let nowhere = std::env::temp_dir().join(format!("act1-coverage-{}", std::process::id()));
    let report = report(&nowhere, &content, false).unwrap();
    for n in CHAPTERS {
        assert!(
            report.lines().any(|l| l.starts_with(&format!("Ch{n} "))),
            "{report}"
        );
    }
    assert!(report.contains("Systems with no data:"), "{report}");
    assert!(
        report.contains("skipped: faces, battle art, map art, backdrop"),
        "{report}"
    );
    assert!(
        report.contains("voice (no assets-private/voice/en/)"),
        "{report}"
    );
    let words: BTreeSet<&str> = report
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    let characters = content.characters.characters.keys();
    let named: Vec<_> = characters
        .filter(|c| words.contains(c.0.as_str()))
        .collect();
    assert!(named.is_empty(), "the report names {named:?}:\n{report}");
}

#[test]
fn every_chapter_of_the_content_is_gathered() {
    let content = load().unwrap();
    let chapters = chapters(&content, &|n| n == 1);
    assert_eq!(chapters.len(), 8);
    assert!(chapters[0].script);
    assert!(!chapters[1].script);
    for (chapter, n) in chapters.iter().zip(CHAPTERS) {
        assert_eq!(chapter.number, n);
        let def = content.chapters.values().find(|c| c.number == Some(n));
        assert_eq!(chapter.battle, def.is_some(), "Ch{n}");
        if chapter.battle {
            assert!(!chapter.units.is_empty(), "Ch{n}");
            assert!(chapter.army.contains(LEAD_ID), "Ch{n}");
        }
    }
}

#[test]
fn the_command_takes_only_list() {
    let root = Path::new(".");
    assert_eq!(command(root, &["--bogus".to_owned()]), 2);
    assert_eq!(command(root, &["--help".to_owned()]), 0);
}

// ---- Each piece on its own ----

#[test]
fn a_count_is_ok_when_all_are_there() {
    assert_eq!(Cell::count(2, 2), Cell::Ok);
    assert_eq!(Cell::count(1, 2), Cell::Part(1, 2));
    assert_eq!(Cell::count(0, 2), Cell::Missing);
    assert_eq!(Cell::count(0, 0), Cell::Missing);
}

#[test]
fn the_lead_s_picture_is_either_lead_s() {
    let lead = Placed {
        character: Some(LEAD_ID.to_owned()),
        class: "nobody".to_owned(),
    };
    assert_eq!(
        lead.ids(),
        [PORTRAIT_MALE, PORTRAIT_FEMALE, LEAD_ID, "nobody"]
    );
    let other = Placed {
        character: Some("sergeant".to_owned()),
        class: "lancer".to_owned(),
    };
    assert_eq!(other.ids(), ["sergeant", "lancer"]);
    assert_eq!(other.name(), "sergeant (lancer)");
}

#[test]
fn only_the_empty_tables_are_warned() {
    let none = empty_tables(&[("camp", "data/camp.ron events", 2)]);
    assert_eq!(none, "Systems with no data:\n  (none)\n");
    let some = empty_tables(&[
        ("camp", "data/camp.ron events", 0),
        ("openings", "openings/", 3),
    ]);
    assert_eq!(
        some,
        "Systems with no data:\n  warning: camp: data/camp.ron events is empty\n"
    );
}

#[test]
fn the_list_shows_a_chapter_s_voice_only_when_lines_lack_it() {
    let shown = |voiced, stale, missing| {
        let voice = BTreeMap::from([(
            2,
            LineCounts {
                voiced,
                stale,
                missing,
            },
        )]);
        let inputs = Inputs {
            art: None,
            voice: Some(&voice),
            pairs: &[],
            seals: 0,
        };
        let mut chapter = chapter();
        chapter.music.clear();
        list(&[chapter], &inputs)
    };
    assert_eq!(shown(3, 0, 0), "");
    assert_eq!(
        shown(3, 0, 1),
        "Ch2\n  voice: 3 voiced, 0 stale, 1 missing\n"
    );
    assert_eq!(
        shown(3, 2, 0),
        "Ch2\n  voice: 3 voiced, 2 stale, 0 missing\n"
    );
}

#[test]
fn each_chapter_counts_the_lines_of_its_own_scenes() {
    use voice::LineState::{Missing, Stale, Voiced};
    let mut two = chapter();
    two.scenes = ["a".to_owned()].into();
    let three = Chapter {
        number: 3,
        scenes: ["b".to_owned()].into(),
        ..Chapter::default()
    };
    let states = [
        ("a", Voiced),
        ("a", Voiced),
        ("a", Stale),
        ("a", Missing),
        ("a", Missing),
        ("a", Missing),
        ("b", Stale),
        ("c", Voiced),
    ]
    .map(|(s, state)| (s.to_owned(), state));
    let counts = count_lines(&states, &[two, three]);
    let counts: Vec<_> = counts
        .into_iter()
        .map(|(n, c)| (n, c.voiced, c.stale, c.missing))
        .collect();
    assert_eq!(counts, [(2, 2, 1, 3), (3, 0, 1, 0)]);
}

#[test]
fn a_battle_gives_its_chests_its_map_shops_and_its_rewards() {
    let item = |id: &str| trpg_core::ItemId(id.to_owned());
    let features = [
        TileFeature::Chest(Loot::Item(item("chest"))),
        TileFeature::Chest(Loot::Gold(5)),
        TileFeature::Shop(trpg_core::Shop {
            kind: trpg_core::ShopKind::Armoury,
            stock: vec![item("sword"), item("axe")],
        }),
    ];
    let clear = [item("reward")];
    let given: Vec<&str> = given(features.iter(), &clear)
        .into_iter()
        .map(|i| i.0.as_str())
        .collect();
    assert_eq!(given, ["chest", "sword", "axe", "reward"]);
}

fn chapter_def(id: &str, number: u32, map: Option<&str>) -> ChapterDef {
    let map = map.map_or("None".to_owned(), |m| format!("Some(\"{m}\")"));
    let source = format!(
        "(id: \"{id}\", title: \"\", number: Some({number}), battle: \"b\", world_map: {map})"
    );
    ron::from_str(&source).unwrap()
}

#[test]
fn the_next_chapter_is_the_one_numbered_after() {
    let defs = [
        chapter_def("ch01", 1, None),
        chapter_def("ch02", 2, None),
        chapter_def("ch03", 3, None),
    ];
    let story: Vec<&ChapterDef> = defs.iter().collect();
    assert_eq!(next_chapter(&story, 1).map(|c| c.id.as_str()), Some("ch02"));
    assert_eq!(next_chapter(&story, 2).map(|c| c.id.as_str()), Some("ch03"));
    assert_eq!(next_chapter(&story, 3), None);
}

#[test]
fn a_map_s_first_chapter_is_its_lowest_numbered() {
    let defs = [
        chapter_def("ch01", 1, None),
        chapter_def("ch05", 5, Some("act1")),
        chapter_def("ch04", 4, Some("act1")),
        chapter_def("ch09", 9, Some("act2")),
    ];
    assert_eq!(first_on_map(&defs, "act1"), 4);
    assert_eq!(first_on_map(&defs, "act2"), 9);
    assert_eq!(first_on_map(&defs, "act3"), 1);
}

#[test]
fn a_side_quest_and_a_fixed_skirmish_have_battles_and_a_town_none() {
    let quest = |battle: &str| SideQuest {
        battle: battle.to_owned(),
        ..SideQuest::default()
    };
    let battle = |kind: &NodeKind| node_battle(kind).map(|q| q.battle.clone());
    assert_eq!(
        battle(&NodeKind::SideQuest(quest("side"))),
        Some("side".to_owned())
    );
    let fixed = NodeKind::FixedSkirmish {
        battle: quest("fixed"),
        guards_path: false,
    };
    assert_eq!(battle(&fixed), Some("fixed".to_owned()));
    assert_eq!(battle(&NodeKind::Empty), None);
}

#[test]
fn a_chapter_without_a_file_is_numbered_by_its_id() {
    let content = load().unwrap();
    assert_eq!(number_of(&content, "ch97"), Some(97));
    assert_eq!(number_of(&content, "act1"), None);
    for def in content.chapters.values().filter(|c| c.number.is_some()) {
        assert_eq!(number_of(&content, &def.id), def.number);
    }
}

#[test]
fn only_seals_count_as_seals() {
    let content = load().unwrap();
    let ids: Vec<&trpg_core::ItemId> = content.items.items.keys().collect();
    let seal = ids.iter().find(|i| content.items.seal(i).is_some());
    let other = ids.iter().find(|i| content.items.seal(i).is_none());
    let (seal, other) = (seal.expect("a seal"), other.expect("an item"));
    let found = seals(&content, [*seal, *other]);
    assert_eq!(found, [seal.0.clone()].into());
}

/// A fresh folder under the system's temp folder.
fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("act1-coverage-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_art_s_ids_are_its_ron_files_stems() {
    let dir = temp("stems");
    for file in ["a.ron", "b.png", "c.ron"] {
        fs::write(dir.join(file), "").unwrap();
    }
    assert_eq!(stems(&dir).unwrap(), ["a", "c"].map(str::to_owned).into());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_voice_folder_is_read_when_it_is_there() {
    let root = temp("voice");
    fs::create_dir_all(root.join("assets/dialogue")).unwrap();
    let voice = root.join(VOICE);
    fs::create_dir_all(&voice).unwrap();
    fs::write(voice.join("cast.ron"), "(voices: {})").unwrap();
    let content = load().unwrap();
    let chapters = [chapter()];
    let read = voiced(&root, &content, &chapters).unwrap();
    assert_eq!(read.map(|v| v.len()), Some(1));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_list_flag_prints_the_list() {
    assert_eq!(command(Path::new("."), &["--list".to_owned()]), 0);
}

#[test]
fn a_world_map_place_s_battle_is_in_its_own_chapter_only() {
    let content = load().unwrap();
    let Some(map) = content.worldmaps.get(WORLD_MAP) else {
        return;
    };
    let number = |c: &str| number_of(&content, c);
    let first = first_on_map(content.chapters.values(), WORLD_MAP);
    let at = node_chapters(&map.map, &number, first);
    let chapters = chapters(&content, &|_| true);
    let mut checked = 0;
    for node in &map.map.nodes {
        let Some(quest) = node_battle(&node.kind) else {
            continue;
        };
        if !content.battles.contains_key(&quest.battle) {
            continue;
        }
        for chapter in &chapters {
            let has = chapter.looks.iter().any(|(b, _)| *b == quest.battle);
            assert_eq!(
                has,
                at.get(&node.id) == Some(&chapter.number),
                "{}",
                node.id
            );
        }
        checked += 1;
    }
    assert!(checked > 0, "no world-map battle checked");
}

#[test]
fn the_art_checkout_is_read_from_its_files() {
    let game = temp("art");
    let files = [
        ("portraits/keeper.ron", ""),
        ("battlers/archer.ron", ""),
        (
            "tilesets/tiny_tales.ron",
            "(id: \"t\", units: (characters: {\"lead_m\": ()}, classes: {\"mage\": ()}))",
        ),
        (
            "battlebacks/battlebacks.ron",
            "(default: \"f.png\", terrain: {\"mountain\": \"m.png\"})",
        ),
    ];
    for (path, text) in files {
        let path = game.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let set = |ids: &[&str]| ids.iter().map(|s| (*s).to_owned()).collect();
    let want = Art {
        portraits: set(&["keeper"]),
        battlers: set(&["archer"]),
        units: set(&["lead_m", "mage"]),
        backdrops: set(&["mountain"]),
    };
    assert_eq!(super::art(&game).unwrap(), Some(want));
    assert_eq!(super::art(&game.join("nowhere")).unwrap(), None);
    let _ = fs::remove_dir_all(&game);
}

#[test]
fn with_no_argument_the_report_prints() {
    assert_eq!(command(Path::new("."), &[]), 0);
}
