//! Scripted tests of the data's text in another language (ticket 0235),
//! through the real game: the test pack (`assets-test/lang/test/`) is English in
//! capitals for a few names, a tip and some lines of the test scene, so
//! what it translates shows in capitals and everything else in English.

use insta::assert_snapshot;
use trpg_content::LangCode;
use trpg_content::lang::TEST;
use trpg_core::{LeadGender, LeadProfile};
use trpg_ui::ShuyiCtx;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::screens::BattleScreen;
use trpg_ui::screens::battle::layout::MAP_VIEW;
use trpg_ui::screens::battle::map_menu::MapEntry;
use trpg_ui::screens::battle::mode::{MenuEntry, Mode, list_entry};

/// At the title in the test language, with the right-handed layout.
fn title() -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    let Some(test) = LangCode::new(TEST) else {
        panic!("the test pack's code isn't a language code");
    };
    h.ctx_mut().lang = test;
    h
}

/// In Quick Battle in the test language, its banner closed.
fn test_language_battle() -> Harness {
    let mut h = title();
    h.to_quick_battle().dismiss_battle_start();
    h
}

/// Whether the screen shows `text`.
fn shows(h: &Harness, text: &str) -> bool {
    h.snapshot().contains(text)
}

/// Plays the test scene (the debug menu's "Play test scene") for `lead`,
/// picking the first reply, and returns everything it showed: the screen
/// after each press.
fn test_scene(lead: LeadProfile) -> String {
    let mut h = title();
    h.ctx_mut().game.lead = lead;
    h.keys("F2 Down Down f");
    assert_eq!(h.screens(), ["title", "debug_menu", "dialogue"]);
    let mut shown = h.snapshot();
    for _ in 0..100 {
        h.keys("f");
        if h.top_screen() != "dialogue" {
            return shown;
        }
        shown.push_str(&h.snapshot());
    }
    panic!("the scene never ended");
}

#[test]
fn the_test_scene_opens_in_the_test_language() {
    let mut h = title();
    h.keys("F2 Down Down f f");
    assert_snapshot!(h.snapshot());
}

#[test]
fn a_scene_shows_the_packs_lines_and_english_for_the_rest() {
    let shown = test_scene(LeadProfile::new("Mara", LeadGender::Female));
    for text in [
        // The caption, narration and speech.
        "VILLAGE OF HETH, DUSK",
        "THE RAIN HAD NOT STOPPED FOR THREE DAYS.",
        "YOU'RE LATE.",
        // The lead's name fills `{lead}` in a translated line.
        "Mara! YOU CAME BACK FOR US.",
        // A reply, and one the pack doesn't have.
        "I SAID I WOULD. I KEEP MY WORD.",
        "Someone has to carry your arrows.",
        // Lines the pack doesn't have, a reaction among them.
        "Better late than... well.",
        "You do. It's why we follow you.",
        "Let's move.",
        // A speaker's name plate: the pack's name, and one it lacks.
        "TEST KNIGHT",
        "Test Lord",
    ] {
        assert!(shown.contains(text), "{text}");
    }
    for text in [
        "Village of Heth",
        "The rain had not",
        "You're late.",
        "Test Knight",
        // An orphaned entry (its line was reworded) shows nowhere.
        "IT IS ALWAYS ABOUT YOU.",
    ] {
        assert!(!shown.contains(text), "{text}");
    }
    assert!(shown.contains("It's always about you."));
}

/// The pack's line names the knight with a token English doesn't have:
/// it is filled with the pack's name for them.
#[test]
fn a_name_token_in_a_translated_line_uses_the_packs_name() {
    let shown = test_scene(LeadProfile::new("Mara", LeadGender::Female));
    assert!(shown.contains("WAS THAT ABOUT ME, TEST KNIGHT?"));
    assert!(!shown.contains("{n:"));
    assert!(!shown.contains("Was that about me?"));
}

#[test]
fn a_gendered_entry_shows_the_text_for_the_lead() {
    let hers = test_scene(LeadProfile::new("Mara", LeadGender::Female));
    assert!(hers.contains("Mara TIGHTENS HER GRIP ON THE SWORD. SHE WON'T LOSE ANYONE"));
    assert!(!hers.contains("HIS GRIP"));
    let his = test_scene(LeadProfile::new("Marek", LeadGender::Male));
    assert!(his.contains("Marek TIGHTENS HIS GRIP ON THE SWORD. HE WON'T LOSE ANYONE"));
    assert!(!his.contains("HER GRIP"));
}

/// Ticket 0237: the test pack's Chinese line (in its wide font, two cells
/// a character) pages in the dialogue box at the same three lines, broken
/// between characters within the box's cells and never before `。` or
/// `、`, though cutting it at 46 characters would start two lines with `。`.
#[test]
fn a_chinese_line_pages_in_the_box_with_no_line_starting_with_a_stop() {
    use trpg_ui::screens::DialogueScreen;
    use trpg_ui::screens::dialogue::{TEXT_LINES, TEXT_W};
    let mut h = title();
    h.keys("F2 Down Down f");
    let mut found = None;
    for _ in 0..100 {
        let Some(screen) = h.screen::<DialogueScreen>() else {
            break;
        };
        let lines = screen.view(h.ctx()).text.lines;
        if lines.iter().any(|line| line.contains('游')) {
            found = Some(lines);
            break;
        }
        h.keys("f");
    }
    let Some(lines) = found else {
        panic!("the scene never showed its Chinese line");
    };
    let widths = h.ctx().widths().clone();
    assert!(widths.is_wide('游') && widths.is_wide('。'));
    let text: Vec<char> = lines.concat().chars().collect();
    assert_eq!(text.len(), 92, "{lines:?}");
    // Cut every 46 characters (92 cells), lines 2 and 3 would start `。`.
    assert_eq!((text[46], text[92 - 1]), ('。', '。'));
    assert_eq!(lines.len(), TEXT_LINES, "{lines:?}");
    for line in &lines {
        let cells = shuyi_assets::lang::text_width(line, &widths);
        assert!(cells <= TEXT_W, "{cells} cells: {line}");
        assert!(!line.starts_with(['。', '、', '，']), "{lines:?}");
    }
    // Typed out in full: the three lines as the box shows them.
    h.wait(10.0);
    assert_eq!(h.top_screen(), "dialogue");
    assert_snapshot!(h.snapshot());
}

/// Ticket 0239: the test pack has Chinese punctuation (`wide_punctuation`),
/// so its Chinese line's `“好”` is six cells in the dialogue box, each
/// quotation mark a wide glyph from the pack's set like `好`, and `——` and
/// `……` four cells each. In English the same marks are one cell.
#[test]
fn a_chinese_line_shows_its_quotation_marks_wide() {
    use trpg_ui::screens::DialogueScreen;
    let mut h = title();
    h.keys("F2 Down Down f");
    let mut found = None;
    for _ in 0..100 {
        let Some(screen) = h.screen::<DialogueScreen>() else {
            break;
        };
        let lines = screen.view(h.ctx()).text.lines;
        if lines.iter().any(|line| line.contains('好')) {
            found = Some(lines);
            break;
        }
        h.keys("f");
    }
    let Some(lines) = found else {
        panic!("the scene never showed its line with 好");
    };
    assert_eq!(lines, ["“好”——已保存报告……"]);
    let widths = h.ctx().widths().clone();
    assert_eq!(widths.wide_font(), Some("zhhans"));
    let cells = |text: &str| shuyi_assets::lang::text_width(text, &widths);
    assert_eq!((cells("“好”"), cells("——"), cells("……")), (6, 4, 4));
    // On screen, typed out: three characters of two cells each.
    h.wait(10.0);
    let buf = h.game().buffer();
    let (w, rows) = (i32::from(buf.width()), i32::from(buf.height()));
    let (x, y) = (0..rows)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .find(|&(x, y)| buf.get(x, y).is_some_and(|c| c.glyph == '“'))
        .expect("the line is on screen");
    let row: Vec<_> = (x..x + 6).map(|x| buf.get(x, y).unwrap()).collect();
    let glyphs: Vec<_> = row.iter().step_by(2).map(|c| c.glyph).collect();
    assert_eq!(glyphs, ['“', '好', '”']);
    for (i, pair) in row.chunks(2).enumerate() {
        assert!(!pair[0].is_continuation(), "cell {i}: a character");
        assert!(pair[1].is_continuation(), "cell {i}: its second half");
    }
    // English keeps them narrow.
    h.ctx_mut().lang = LangCode::default();
    let narrow = h.ctx().widths().clone();
    assert_eq!(narrow.wide_font(), None);
    assert_eq!(shuyi_assets::lang::text_width("“好”", &narrow), 4);
}

/// Without the debug tools the test pack is not a language: English.
#[test]
fn the_test_pack_counts_only_with_the_debug_tools() {
    let mut h = title();
    h.keys("F2 Down Down f f");
    // The frame: a scene, with no battle.
    assert!(shows(&h, "THE RAIN HAD NOT STOPPED"));
    let mut h = title();
    h.keys("F2 Down Down f");
    h.ctx_mut().debug_tools = false;
    h.wait(0.1);
    // The scene was made in the test language; the next one isn't.
    let ctx = h.ctx_mut();
    assert!(ctx.words().is_english());
    let english = trpg_ui::Language::default().with_widths(ctx.widths());
    assert_eq!(ctx.language(), english);
}

#[test]
fn the_info_screen_in_the_test_language() {
    let mut h = test_language_battle();
    // The lord: a class the pack lacks, a sword it has.
    h.keys("e");
    assert_snapshot!(h.snapshot());
    assert!(h.battle_shows("Test Lord"));
    assert!(h.battle_shows("IRON SWORD"));
    assert!(!h.battle_shows("Iron Sword"));
    // The screen's own words are the pack's too (ticket 0243).
    assert!(h.battle_shows("WEAPON RANKS"));
    assert!(!h.battle_shows("Weapon ranks"));
    // A weapon the pack lacks stays English.
    assert!(h.battle_shows("Leather Vest"));
}

#[test]
fn names_on_the_map_panel_are_the_packs() {
    let mut h = test_language_battle();
    let panel = |h: &Harness| h.snapshot();
    // The lord's name isn't in the pack.
    assert!(panel(&h).contains("Test Lord"));
    // Every player unit in turn: the knight is the pack's TEST KNIGHT, a
    // GUARD.
    let mut seen = String::new();
    for _ in 0..8 {
        h.keys("s");
        seen.push_str(&panel(&h));
    }
    for text in ["TEST KNIGHT", "GUARD", "TEST ARCHER", "Test Mage"] {
        assert!(seen.contains(text), "{text}");
    }
    for text in ["Test Knight", "Guard ", "Test Archer"] {
        assert!(!seen.contains(text), "{text}");
    }
}

/// A generic unit is named after its class, and terrain by the pack: a
/// brigand is a BRIGAND of class BRIGAND, with an axe whose entry is
/// stale.
#[test]
fn a_generic_unit_and_terrain_are_named_by_the_pack() {
    let mut h = test_language_battle();
    let battle = h.battle().unwrap();
    let state = battle.state();
    let brigand = state
        .units()
        .iter()
        .find(|u| u.class.0 == "brigand")
        .map(|u| (u.pos, u.name.clone()))
        .unwrap();
    // The battle itself keeps English: only what is shown is translated.
    assert_eq!(brigand.1, "Brigand");
    let forest = state
        .terrain()
        .terrains
        .iter()
        .position(|t| t.name == "Forest");
    let tiles = &state.map().tiles;
    let forest_at = (0..i32::from(tiles.height()))
        .flat_map(|y| (0..i32::from(tiles.width())).map(move |x| trpg_core::Pos::new(x, y)))
        .find(|&p| tiles.get(p).map(|t| usize::from(t.0)) == forest);
    let cursor = h.cursor_tile().unwrap();
    let walk = |h: &mut Harness, from: trpg_core::Pos, to: trpg_core::Pos| {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let step = |h: &mut Harness, n: i32, plus: &str, minus: &str| {
            for _ in 0..n.abs() {
                h.keys(if n > 0 { plus } else { minus });
            }
        };
        step(h, dx, "Right", "Left");
        step(h, dy, "Down", "Up");
    };
    walk(&mut h, cursor, brigand.0);
    assert_eq!(h.cursor_tile(), Some(brigand.0));
    assert!(h.battle_shows("BRIGAND"));
    assert!(!h.battle_shows("Brigand"));
    h.keys("e");
    assert!(h.battle_shows("Iron Axe"));
    assert!(!h.battle_shows("OLD AXE"));
    h.keys("d");
    if let Some(forest_at) = forest_at {
        walk(&mut h, brigand.0, forest_at);
        assert!(h.battle_shows("FOREST"));
        assert!(!h.battle_shows("Forest"));
    }
}

/// Closes the tips on screen but the forecast's.
fn close_tips_but_the_forecast(h: &mut Harness) {
    for _ in 0..8 {
        match h.battle().and_then(BattleScreen::shown_tip) {
            Some(t) if t != trpg_content::TipTrigger::FirstForecast => {
                h.keys("f");
            }
            _ => return,
        }
    }
}

#[test]
fn a_tip_in_the_test_language() {
    let mut h = title();
    // The tip's text alone: its picture is staged on Chapter 1's map.
    h.with_tips()
        .without_guide_pictures()
        .to_quick_battle()
        .dismiss_battle_start();
    // The lord, pointed at the brigand two up and four right of him: the
    // forecast and its tip (the others on the way closed).
    for keys in ["f", "Right Right Right Right Up", "f"] {
        close_tips_but_the_forecast(&mut h);
        h.keys(keys).wait(1.0);
    }
    close_tips_but_the_forecast(&mut h);
    assert_snapshot!(h.snapshot_of(MAP_VIEW));
    assert!(h.battle_shows("ATTACK FORECAST"));
    assert!(h.battle_shows("READ THIS BEFORE YOU SWING"));
    // The tip's instructions too (0475). Key names are still the player's;
    // the word for the arrow keys is the pack's (ticket 0243).
    assert!(h.battle_shows("PICK THE TARGET: ARROWS. ATTACK: f"));
    assert!(!h.battle_shows("Attack forecast"));
}

/// Whether the action menu is open with `Equip` focused.
fn on_equip(h: &Harness) -> bool {
    match h.battle().map(BattleScreen::mode) {
        Some(Mode::ActionMenu { menu, .. }) => menu.value(menu.focus()) == Some(&MenuEntry::Equip),
        _ => false,
    }
}

/// The lord's Equip list: painted in the player's language, while the
/// battle plays the same list as in English.
#[test]
fn a_weapon_list_is_painted_in_the_test_language() {
    let equip_list = |mut h: Harness| {
        // Select the lord, walk to the fort, then go to Equip.
        h.keys("f Right Right f").wait(0.5);
        for _ in 0..5 {
            if !on_equip(&h) {
                h.keys("Down");
            }
        }
        assert!(on_equip(&h));
        h.keys("f");
        h
    };
    let english = equip_list(Harness::quick_battle());
    let test = equip_list(test_language_battle());
    assert!(english.battle_shows("* Iron Sword "));
    assert!(english.battle_shows("Steel Sword"));
    assert!(test.battle_shows("* IRON SWORD "));
    assert!(!test.battle_shows("Iron Sword"));
    // A weapon the pack lacks.
    assert!(test.battle_shows("Steel Sword"));
    // What is played is the same in both: the list's lines, which can be
    // chosen, and its focus.
    let played = |h: &Harness| match h.battle().map(BattleScreen::mode) {
        Some(Mode::List { sel, menu }) => {
            assert_eq!(list_entry(menu), MenuEntry::Equip);
            let lines = menu.items().iter().map(|i| (i.value.clone(), i.enabled));
            (sel.clone(), menu.focus(), lines.collect::<Vec<_>>())
        }
        m => panic!("{m:?}"),
    };
    assert_eq!(played(&test), played(&english));
}

/// A fight: the arts menu, the forecast with its weapons, the combat's
/// fighters and the rewind list all name things in the player's language.
/// The combat is made by a command applied between frames, in the
/// language of the frame before.
#[test]
fn a_fight_names_everything_in_the_test_language() {
    let mut h = test_language_battle();
    // The lord to (6, 4), beside the brigand at (7, 4); Attack.
    h.keys("f Right Right Right Up f").wait(0.5);
    // Arts: the lord's arts, and the sword they are used with.
    h.keys("Down f");
    assert!(h.battle_shows("IRON SWORD"));
    assert!(!h.battle_shows("Iron Sword"));
    assert!(h.battle_shows("GUARD BREAK"));
    assert!(h.battle_shows("Flowing Cut"));
    assert!(!h.battle_shows("Guard Break"));
    // Back, and Attack: the forecast; right swaps to a weapon the pack
    // lacks.
    h.keys("d Up f");
    // The forecast's two sides.
    let forecast = h.battle_view().and_then(|v| v.forecast).map(|f| f.sides);
    let names = forecast.map(|[a, d]| (a.name, d.name));
    assert_eq!(names, Some(("Test Lord".into(), "BRIGAND".into())));
    assert!(h.battle_shows("IRON SWORD"));
    h.keys("Right");
    // Too long for its uses: its short name, in the pack (0498).
    // The frame: the skin picks the short name for the width it draws.
    assert!(shows(&h, "STL SWORD 25"));
    assert!(!shows(&h, "Steel Swo…"));
    h.keys("Left");
    assert!(h.battle_shows("IRON SWORD"));
    assert!(!h.battle_shows("Iron Sword"));
    // The combat.
    h.keys("f");
    assert!(h.battle_shows("BRIGAND"));
    assert!(!h.battle_shows("Brigand"));
    h.keys("d f");
    // The rewind list.
    h.keys("r");
    // The frame: the rewind screen is over the battle, not in its view.
    assert!(shows(&h, "ATTACKED BRIGAND"));
    assert!(!shows(&h, "Brigand"));
}

#[test]
fn the_unit_list_is_painted_in_the_test_language() {
    let mut h = test_language_battle();
    h.keys("d");
    let on_units = |h: &Harness| match h.battle().map(BattleScreen::mode) {
        Some(Mode::MapMenu { menu }) => menu.value(menu.focus()) == Some(&MapEntry::Units),
        _ => false,
    };
    for _ in 0..8 {
        if !on_units(&h) {
            h.keys("Down");
        }
    }
    assert!(on_units(&h));
    h.keys("f");
    assert!(matches!(
        h.battle().map(BattleScreen::mode),
        Some(Mode::UnitList { .. })
    ));
    assert!(h.battle_shows("TEST KNIGHT "));
    assert!(h.battle_shows("TEST ARCHER "));
    assert!(h.battle_shows("Test Lord "));
    assert!(!h.battle_shows("Test Knight"));
}

/// A scene over the battle map (the debug menu's overlay) is in the
/// player's language too.
#[test]
fn a_scene_over_the_map_is_in_the_test_language() {
    let mut h = test_language_battle();
    h.keys("F2 Down Down Down f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "dialogue"]);
    h.keys("f");
    // The frame: the scene over the battle isn't the battle's view.
    assert!(shows(&h, "VILLAGE OF HETH, DUSK"));
    assert!(shows(&h, "THE RAIN HAD NOT STOPPED FOR THREE DAYS."));
}
