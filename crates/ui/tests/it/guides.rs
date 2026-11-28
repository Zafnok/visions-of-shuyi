//! Scripted test of the Guides list (ticket 0458) through the real game:
//! New Game on the test chapter at `None` (no tips, no lessons), Guides
//! from the battle's map menu, stepping through the topics, and back.

use crate::support::battle;
use trpg_ui::ShuyiCtx;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::screens::battle::guides::GuidesScreen;
use trpg_ui::{Ctx, MemoryStorage, Storage};

/// Acceptance: at `None` the map menu's Guides lists every lesson and
/// tip; moving through it shows each one's text with the keys; Cancel
/// goes back to the map menu.
#[test]
fn guides_opens_from_the_map_menu_at_none_and_steps_through_the_topics() {
    let mut storage: Box<dyn Storage> = Box::new(MemoryStorage::new());
    if let Err(e) = storage.write("layout", RIGHT_HANDED.name()) {
        panic!("saving the layout: {e}");
    }
    let mut ctx = Ctx::embedded()
        .unwrap_or_else(|e| panic!("{e}"))
        .with_storage(storage);
    ctx.game.content.new_game = trpg_content::NewGameDef::test_chapter();
    // The help's keys as their words (ticket 0254).
    ctx.game.key_caps = false;
    let mut h = Harness::from_game(trpg_ui::game::start(ctx));
    h.with_lessons();
    // New Game in Classic, the familiarity answer two rows below "Not
    // familiar" (None), the default lead, the intro scene skipped, the
    // battle notes and turn 1's banner closed.
    h.keys("f f Down Down f Up f");
    // The chapter's title card (0812).
    h.keys("f");
    assert_eq!(h.top_screen(), "dialogue");
    h.keys("d f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // The notes, the objective's banner, turn 1's banner.
    h.keys("f")
        .wait(0.1)
        .keys("f")
        .wait(0.1)
        .keys("f")
        .wait(0.1);
    let level = h
        .flow()
        .and_then(|f| f.campaign_now(h.game().ctx()))
        .map(|c| c.tutorial);
    assert_eq!(level, Some(trpg_core::TutorialLevel::None));
    assert_eq!(battle(&h).shown_lesson(), None);
    // The map menu: Units, Objective, Guides.
    h.keys("d Down Down f");
    assert!(h.screen::<GuidesScreen>().is_some());
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "guides"]);
    let screen = h.snapshot_whole();
    for text in [
        "Guides",
        "Moving the cursor",
        "That's your cursor. It picks tiles and units.",
        "Move it up: ↑",
        "Danger zone",
        "Terrain",
        "arrows choose · d close",
    ] {
        assert!(screen.contains(text), "{text}:\n{screen}");
    }
    h.keys("Down");
    assert!(
        h.snapshot_whole()
            .contains("No mouse here; it's all keys. And every key")
    );
    h.keys("Up Up");
    let screen = h.snapshot_whole();
    assert!(
        screen.contains("A profile can go out to a file"),
        "{screen}"
    );
    h.keys("Up Up");
    let screen = h.snapshot_whole();
    assert!(screen.contains("A spear's might counts double"), "{screen}");
    h.keys("Up");
    let screen = h.snapshot_whole();
    assert!(screen.contains("Foot units can wade a river"), "{screen}");
    h.keys("Up");
    let screen = h.snapshot_whole();
    assert!(screen.contains("Mind the ground."), "{screen}");
    // Back to the map menu, then to the map.
    h.keys("d");
    assert!(h.screen::<GuidesScreen>().is_none());
    assert!(h.snapshot_whole().contains("Restart Battle"));
    h.keys("d");
    assert!(!h.snapshot_whole().contains("Restart Battle"));
}

/// Ticket 0469: every topic's picture plays its whole loop in its staged
/// battle, read from the battle's scene. Each starts on the battle, does
/// something a player would see (the scene changes, or a screen opens
/// over the battle), and starts over on the battle as it began; but a
/// loop that only zooms the map, where the map look has one zoom (the
/// glyphs). The public stand-in has none; the game's own file stages
/// them.
#[test]
fn every_topics_picture_plays_its_loop_in_its_battle() {
    use trpg_content::guide_picture::Step;
    use trpg_ui::input::Action;
    use trpg_ui::screens::battle::BattleScreen;
    use trpg_ui::screens::battle::guides::picture::Picture;

    let ctx = Ctx::embedded().unwrap_or_else(|e| panic!("{e}"));
    let scene = |p: &Picture| {
        let game = p.game()?;
        Some(game.screen::<BattleScreen>()?.scene(game.ctx()))
    };
    for def in ctx.game.content.guide_pictures.iter() {
        let topic = &def.topic;
        let mut p = Picture::new(&ctx, def).unwrap_or_else(|| panic!("{topic:?}: no picture"));
        let game = p
            .game()
            .unwrap_or_else(|| panic!("{topic:?}: its battle didn't start"));
        assert_eq!(game.top_screen(), Some(BattleScreen::NAME), "{topic:?}");
        let start = scene(&p);
        assert!(start.is_some(), "{topic:?}: no map scene");
        let mut changed = false;
        // A frame at a time, to the last wait.
        while !p.at_end() {
            p.tick(1.0 / 60.0);
            let game = p
                .game()
                .unwrap_or_else(|| panic!("{topic:?}: its game stopped"));
            assert!(
                game.screens().contains(&BattleScreen::NAME),
                "{topic:?}: the battle left the stack: {:?}",
                game.screens()
            );
            changed |= game.top_screen() != Some(BattleScreen::NAME) || scene(&p) != start;
        }
        let zooms_only = def
            .steps
            .iter()
            .all(|s| !matches!(s, Step::Act(a) if *a != Action::ZoomMap));
        let can_change = !zooms_only || ctx.game.map_skin.zoom().is_some();
        assert!(
            changed || !can_change,
            "{topic:?}: nothing happened in its loop"
        );
        // The last wait, then the battle afresh.
        while p.at_end() {
            p.tick(1.0 / 60.0);
        }
        assert_eq!(scene(&p), start, "{topic:?}: it didn't start over");
    }
}
