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
