use insta::assert_snapshot;

use trpg_content::battle_campaign;
use trpg_core::{GameMode, LeadGender, LeadProfile, SupportPair};

use super::*;
use crate::audio::AudioRequest;
use crate::harness::Harness;
use crate::screen::tests::ctx;
use crate::screens::popped_with;

fn c(id: &str) -> CharacterId {
    CharacterId(id.into())
}

fn pair(a: &str, b: &str) -> SupportPair {
    SupportPair::new(c(a), c(b))
}

/// The Quick Battle's army (the test characters: the lord, the knight,
/// the mage, …), with nothing unlocked or seen.
fn army(ctx: &Ctx) -> Campaign {
    let content = &ctx.game.content;
    let def = &content.battles["quick"];
    let lead = LeadProfile::new("Mara", LeadGender::Female);
    battle_campaign(content, def, GameMode::Classic, lead)
}

/// [`army`], the lord and the knight at their C conversation (unlocked,
/// not viewed), the lord and the mage at C seen and B unlocked.
fn bonded(ctx: &Ctx) -> Campaign {
    let table = &ctx.game.content.supports;
    let mut game = army(ctx);
    game.supports
        .gain(&pair("test_lord", "test_knight"), 20, table);
    let mage = pair("test_lord", "test_mage");
    game.supports.gain(&mage, 20, table);
    game.supports.view(&mage, table).unwrap();
    game.supports.gain(&mage, 80, table);
    game
}

/// One frame with `actions`.
fn update(s: &mut CampScreen, ctx: &mut Ctx, actions: &[Action]) -> Transition {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    s.update(ctx, &input)
}

/// The labels of `menu`'s items, each with its suffix.
fn labels(menu: &crate::widgets::MenuView) -> Vec<String> {
    let label = |i: &crate::widgets::MenuItemView| {
        let text = crate::widgets::menu::text_of(&i.label);
        match &i.suffix {
            Some((suffix, _)) => format!("{text} {suffix}"),
            None => text.to_string(),
        }
    };
    menu.items.iter().map(label).collect()
}

#[test]
fn camp_has_nothing_to_list_until_a_conversation_or_event_is_there() {
    let ctx = ctx();
    assert!(!CampScreen::has_anything(&ctx, &army(&ctx)));
    assert!(CampScreen::has_anything(&ctx, &bonded(&ctx)));
    // The test event waits for the test chapter's battle.
    let mut won = army(&ctx);
    won.battles_won.insert("test".into());
    assert!(CampScreen::has_anything(&ctx, &won));
}

/// The Supports list: the units with a conversation, NEW beside the ones
/// with one unlocked; a unit's list has a row per conversation, its rank
/// and NEW on the unlocked one.
#[test]
fn the_supports_list_shows_ranks_and_what_is_new() {
    let mut ctx = ctx();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    let view = s.view(&ctx);
    assert_eq!(
        labels(&view.sections),
        ["Supports NEW", "Camp events", "Break camp"]
    );
    let list = view.list.unwrap();
    assert_eq!(
        labels(&list),
        ["Test Lord NEW", "Test Knight NEW", "Test Mage NEW"]
    );
    assert!(
        list.items.iter().all(|i| !i.focused),
        "focus in the sections"
    );
    update(&mut s, &mut ctx, &[Action::Confirm, Action::Confirm]);
    let view = s.view(&ctx);
    assert_eq!(view.list_title, "Test Lord's supports");
    assert_eq!(
        labels(&view.list.unwrap()),
        ["C  Test Knight NEW", "C  Test Mage", "B  Test Mage NEW"]
    );
    // Back to the units, on the lord.
    update(&mut s, &mut ctx, &[Action::Cancel]);
    assert_eq!(s.rows()[s.list.focus()], Row::Unit(c("test_lord")));
}

/// Watching a NEW conversation views it (1002's rule: the rank is gained
/// then) and plays its scene; a seen one plays again and changes nothing.
#[test]
fn watching_a_new_conversation_raises_the_rank() {
    let mut ctx = ctx();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    let knight = pair("test_lord", "test_knight");
    let t = update(
        &mut s,
        &mut ctx,
        &[Action::Confirm, Action::Confirm, Action::Confirm],
    );
    assert!(matches!(t, Transition::Push(_)));
    assert_eq!(s.campaign().supports.rank(&knight), Some(SupportRank::C));
    // The seen C of the mage plays again; the rank stays.
    let mage = pair("test_lord", "test_mage");
    let t = update(&mut s, &mut ctx, &[Action::CursorDown, Action::Confirm]);
    assert!(matches!(t, Transition::Push(_)));
    assert_eq!(s.campaign().supports.rank(&mage), Some(SupportRank::C));
    let state = s
        .campaign()
        .supports
        .state(&mage, &ctx.game.content.supports);
    assert_eq!(state.unwrap().unlocked(), Some(SupportRank::B));
}

/// A partner who left the army keeps the conversations seen (they can be
/// watched again), but an unlocked one is gone with them.
#[test]
fn a_departed_partners_seen_conversations_stay() {
    let ctx = ctx();
    let mut game = bonded(&ctx);
    let table = &ctx.game.content.supports;
    game.dies_in_scene(&c("test_mage"), table);
    let s = CampScreen::new(&ctx, game.clone());
    let lord = s.list_rows_of(&ctx, Focus::Talks(c("test_lord")));
    let rows: Vec<(SupportRank, bool)> = lord
        .iter()
        .filter_map(|r| match r {
            Row::Talk(t) if t.partner == c("test_mage") => Some((t.rank, t.new)),
            _ => None,
        })
        .collect();
    assert_eq!(rows, [(SupportRank::C, false)]);
}

/// An unlocked conversation needs both of the pair in the army to be
/// watched: with the partner gone (but the support not ended), it isn't
/// listed.
#[test]
fn an_unlocked_conversation_needs_both_in_the_army() {
    let ctx = ctx();
    let mut game = bonded(&ctx);
    game.roster
        .retain(|u| u.character != Some(c("test_knight")));
    let s = CampScreen::new(&ctx, game);
    let lord = s.list_rows_of(&ctx, Focus::Talks(c("test_lord")));
    let knight = |r: &Row| matches!(r, Row::Talk(t) if t.partner == c("test_knight"));
    assert!(!lord.iter().any(knight), "{lord:?}");
}

/// Camp events: only the available ones, NEW until watched; watching one
/// marks it seen in the campaign.
#[test]
fn camp_events_show_when_available_and_are_remembered() {
    let mut ctx = ctx();
    let mut game = army(&ctx);
    let s = CampScreen::new(&ctx, game.clone());
    assert_eq!(s.list_rows_of(&ctx, Focus::Events), []);
    game.battles_won.insert("test".into());
    let mut s = CampScreen::new(&ctx, game);
    update(&mut s, &mut ctx, &[Action::CursorDown]);
    let view = s.view(&ctx);
    assert_eq!(labels(&view.sections)[1], "Camp events NEW");
    assert_eq!(labels(&view.list.unwrap()), ["Around the campfire NEW"]);
    let t = update(&mut s, &mut ctx, &[Action::Confirm, Action::Confirm]);
    assert!(matches!(t, Transition::Push(_)));
    assert!(s.campaign().camp_seen.contains("test_campfire"));
    s.refresh(&ctx, 0);
    assert_eq!(labels(&s.view(&ctx).list.unwrap()), ["Around the campfire"]);
}

/// Cancel in the sections only moves the focus to Break camp; Confirm
/// there pops with the campaign as camp left it.
#[test]
fn break_camp_pops_with_the_campaign() {
    let mut ctx = ctx();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    assert!(matches!(
        update(&mut s, &mut ctx, &[Action::Cancel]),
        Transition::None
    ));
    assert_eq!(s.section(), Section::Leave);
    assert_eq!(s.view(&ctx).empty, ctx.text("camp.leave_line"));
    let left = popped_with::<Campaign>(update(&mut s, &mut ctx, &[Action::Confirm]));
    assert_eq!(left, Some(bonded(&ctx)));
}

/// Camp plays its bed (1332), and fades it out as it closes.
#[test]
fn camp_plays_its_bed_until_it_closes() {
    let mut ctx = ctx();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    update(&mut s, &mut ctx, &[]);
    assert_eq!(
        ctx.game.ambience.cue(),
        None,
        "the test files' camp has none"
    );
    ctx.game.content.ambience.camp = Some("meadow".into());
    update(&mut s, &mut ctx, &[Action::Cancel]);
    assert_eq!(ctx.game.ambience.cue(), Some("bed_meadow_river"));
    let left = update(&mut s, &mut ctx, &[Action::Confirm]);
    assert!(popped_with::<Campaign>(left).is_some());
    assert_eq!(ctx.game.ambience.cue(), None);
}

/// An empty list can't be entered.
#[test]
fn an_empty_list_keeps_the_focus_in_the_sections() {
    let mut ctx = ctx();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    update(&mut s, &mut ctx, &[Action::CursorDown, Action::Confirm]);
    let view = s.view(&ctx);
    assert!(view.sections_focused);
    assert!(view.list.is_none());
    assert_eq!(view.empty, ctx.text("camp.empty.events"));
}

/// Back from a conversation that played its own music, camp's track
/// starts again; back from one that left camp's playing, nothing changes.
#[test]
fn camp_takes_its_track_back_after_a_conversations_music() {
    use crate::audio::MusicClock;
    let mut ctx = ctx();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    update(&mut s, &mut ctx, &[]);
    let track = s.music.as_ref().map(|m| m.track().to_owned()).unwrap();
    ctx.audio.take();
    let clock = |cue: &str| MusicClock::new(cue, 60.0).with_position(1.0);
    ctx.music_clock = Some(clock(&track));
    s.uncovered(&mut ctx, None);
    assert_eq!(ctx.audio.take(), []);
    ctx.music_clock = Some(clock("talk_calm"));
    s.uncovered(&mut ctx, None);
    let back = music::Speaker::faded_in(&ctx, &track);
    assert_eq!(ctx.audio.take(), [back]);
    // In the quiet between two tracks, nothing starts early.
    let length = f64::from(ctx.game.content.audio.music[&track].length_ms) / 1000.0;
    ctx.clock_s += length;
    update(&mut s, &mut ctx, &[]);
    let stop = AudioRequest::stop_music_with(music::FADE_OUT_MS);
    assert_eq!(ctx.audio.take(), [stop]);
    ctx.clock_s += 1.0;
    s.uncovered(&mut ctx, None);
    update(&mut s, &mut ctx, &[]);
    assert_eq!(ctx.audio.take(), [], "the quiet goes on");
}

/// What is said instead of an empty list, in the panel under its title.
#[test]
fn an_empty_list_says_so_in_the_panel() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::{Cell, GlyphBuffer};
    let ctx = ctx();
    let s = CampScreen::new(&ctx, army(&ctx));
    let blank = Cell::new(
        ' ',
        ctx.palette.get(crate::color::UiColor::Text),
        ctx.palette.get(crate::color::UiColor::Black),
    );
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    glyph::paint(&ctx, &s.view(&ctx), &mut buf);
    let empty = ctx.text("camp.empty.supports");
    let row = |y: i32| -> String {
        (0..i32::from(buf.width()))
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect()
    };
    let at = (0..i32::from(buf.height())).find(|&y| row(y).contains(empty));
    assert_eq!(at, Some(glyph::PANEL.y + 2));
}

/// Camp plays a track of the `camp` pool as it opens, and the next one
/// after the first ends, fades and a quiet passes.
#[test]
fn camp_plays_the_camp_pool_in_turn() {
    let mut ctx = ctx();
    let pool = ctx.game.content.audio.pools[POOL].clone();
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    update(&mut s, &mut ctx, &[]);
    let asked: Vec<AudioRequest> = ctx.audio.take();
    let first = match asked.as_slice() {
        [AudioRequest::PlayMusic { cue, .. }] => cue.clone(),
        other => panic!("{other:?}"),
    };
    let at = pool.iter().position(|c| *c == first).unwrap();
    // The pick a fresh context makes (the same seed, no picks yet).
    assert_eq!(
        Some(first.clone()),
        crate::screen::tests::ctx().pick_music(POOL)
    );
    let length = f64::from(ctx.game.content.audio.music[&first].length_ms) / 1000.0;
    let fade = f64::from(music::FADE_OUT_MS) / 1000.0;
    ctx.clock_s += length - fade - 1.0;
    update(&mut s, &mut ctx, &[]);
    assert_eq!(ctx.audio.take(), [], "the track still plays");
    ctx.clock_s += 1.0;
    update(&mut s, &mut ctx, &[]);
    let stop = AudioRequest::stop_music_with(music::FADE_OUT_MS);
    assert_eq!(ctx.audio.take(), [stop]);
    // The quiet counts from the fade's end.
    ctx.clock_s += fade + music::QUIET_S - 0.1;
    update(&mut s, &mut ctx, &[]);
    assert_eq!(ctx.audio.take(), []);
    ctx.clock_s += 0.2;
    update(&mut s, &mut ctx, &[]);
    let next = music::Speaker::faded_in(&ctx, &pool[(at + 1) % pool.len()]);
    assert_eq!(ctx.audio.take(), [next]);
}

/// `secs` seconds of camp in frames of 0.1 s, each heard by `speaker`.
fn play(s: &mut CampScreen, ctx: &mut Ctx, speaker: &mut music::Speaker, secs: f64) {
    let mut left = secs;
    while left > 0.05 {
        left -= 0.1;
        ctx.clock_s += 0.1;
        update(s, ctx, &[]);
        speaker.play(ctx, 0.1);
    }
}

fn started(speaker: &music::Speaker, cue: &str) -> bool {
    let start = crate::audio::MusicCommand::start(cue, 0.0);
    speaker.commands().contains(&start)
}

/// The whole cycle by the clock (ticket 1080, `audio.md`, *Starting
/// values*): the first track fades in over 3 s, fades out over the 3 s
/// that end it (not the manifest's 500 ms), camp is silent 5 s, then the next starts at zero gain and reaches full
/// gain over 3 s.
#[test]
fn each_camp_track_fades_in_after_five_seconds_of_quiet() {
    let mut ctx = ctx();
    let pool = ctx.game.content.audio.pools[POOL].clone();
    let mut speaker = music::Speaker::new(&ctx);
    let mut s = CampScreen::new(&ctx, bonded(&ctx));
    update(&mut s, &mut ctx, &[]);
    speaker.play(&mut ctx, 0.0);
    let first = s.music.as_ref().map(|m| m.track().to_owned()).unwrap();
    let at = pool.iter().position(|c| *c == first).unwrap();
    let next = pool[(at + 1) % pool.len()].clone();
    let audio = &ctx.game.content.audio;
    let length = f64::from(audio.music[&first].length_ms) / 1000.0;
    let fade = f64::from(music::FADE_OUT_MS) / 1000.0;
    assert!(started(&speaker, &first), "{:?}", speaker.commands());
    play(&mut s, &mut ctx, &mut speaker, 1.5);
    assert!((speaker.gain(&first) - 0.5).abs() < 0.05);
    play(&mut s, &mut ctx, &mut speaker, 1.6);
    assert!(speaker.gain(&first) > 0.99);
    // Until 3 s before its end, at full gain.
    play(&mut s, &mut ctx, &mut speaker, length - fade - 3.1 - 0.1);
    assert!(speaker.gain(&first) > 0.99);
    // Half way down 1.5 s before its end, silent at its end.
    play(&mut s, &mut ctx, &mut speaker, fade / 2.0 + 0.1);
    assert!(
        (speaker.gain(&first) - 0.5).abs() < 0.05,
        "{}",
        speaker.gain(&first)
    );
    play(&mut s, &mut ctx, &mut speaker, fade / 2.0 + 0.1);
    assert_eq!(speaker.gain(&first), 0.0);
    // Then silent for the quiet.
    play(&mut s, &mut ctx, &mut speaker, music::QUIET_S - 0.3);
    assert!(!started(&speaker, &next), "the quiet is silent");
    // The next track from zero gain, at full gain 3 s later.
    play(&mut s, &mut ctx, &mut speaker, 0.3);
    assert!(started(&speaker, &next), "{:?}", speaker.commands());
    assert!(speaker.gain(&next) < 0.1);
    play(&mut s, &mut ctx, &mut speaker, 3.0);
    assert!(speaker.gain(&next) > 0.99);
}

/// Scripted keys: open Supports, watch the lord's NEW conversation with
/// the knight to its end; back at camp, the pair is at C and nothing of
/// theirs is NEW.
#[test]
fn watching_a_conversation_from_the_keys() {
    let c0 = ctx();
    let mut h = Harness::with_screen(Box::new(CampScreen::new(&c0, bonded(&c0))));
    h.keys("f f f");
    assert_eq!(h.top_screen(), "dialogue");
    for _ in 0..20 {
        if h.top_screen() != "dialogue" {
            break;
        }
        h.keys("f");
    }
    assert_eq!(h.top_screen(), CampScreen::NAME);
    let camp = h.screen::<CampScreen>().unwrap();
    let knight = pair("test_lord", "test_knight");
    assert_eq!(camp.campaign().supports.rank(&knight), Some(SupportRank::C));
    let view = camp.view(h.game().ctx());
    assert_eq!(view.list_title, "Test Lord's supports");
    assert_eq!(
        labels(&view.list.unwrap()),
        ["C  Test Knight", "C  Test Mage", "B  Test Mage NEW"]
    );
}

/// The Supports list, the lord's list, and the Camp events list.
#[test]
fn camp_snapshots() {
    let c0 = ctx();
    let mut game = bonded(&c0);
    game.battles_won.insert("test".into());
    let mut h = Harness::with_screen(Box::new(CampScreen::new(&c0, game)));
    h.frame(&[], crate::harness::FRAME_DT);
    assert_snapshot!("supports", h.snapshot());
    h.keys("f f");
    assert_snapshot!("talks", h.snapshot());
    h.keys("d d Down");
    assert_snapshot!("events", h.snapshot());
}

#[test]
fn camp_declares_its_actions() {
    let screen = CampScreen::new(
        &crate::screen::tests::ctx(),
        army(&crate::screen::tests::ctx()),
    );
    crate::screens::actions::assert_declares(&screen, crate::screens::actions::CAMP);
}

/// Ticket 0257: the help line names its keys, each key in a key span, in the order
/// `key_name` names them.
#[test]
fn the_help_line_holds_its_keys_in_order() {
    use crate::widgets::help::{key_spans, spans_of};
    let ctx = ctx();
    let s = CampScreen::new(&ctx, bonded(&ctx));
    let want = spans_of(ctx.help_keys(), &["Cursor", "Confirm"]);
    assert_eq!(key_spans(&s.view(&ctx).help), want);
}

/// The help line is on the screen's bottom row, whole and centered.
#[test]
fn the_help_line_is_on_the_bottom_row() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::{Cell, GlyphBuffer};
    let ctx = ctx();
    let s = CampScreen::new(&ctx, bonded(&ctx));
    let blank = Cell::new(
        ' ',
        ctx.palette.get(crate::color::UiColor::Text),
        ctx.palette.get(crate::color::UiColor::Black),
    );
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    let view = s.view(&ctx);
    glyph::paint(&ctx, &view, &mut buf);
    let bottom = i32::from(buf.height()) - 1;
    let row: String = (0..i32::from(buf.width()))
        .map(|x| buf.get(x, bottom).map_or(' ', |c| c.glyph))
        .collect();
    let help = view.help.plain();
    assert_ne!(help.trim(), "");
    assert_eq!(row.trim(), help.trim(), "row {bottom}: {row:?}");
}

/// The picture look frames the sections' menu and the list's panel
/// (1381); the list in the panel has no frame of its own there, as it
/// would touch the panel's (1460), but its cursor; the glyph look keeps
/// its box.
#[test]
fn the_picture_look_frames_the_sections_and_the_panel_round_the_list() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::frames::tests::{assert_framed, assert_menu_framed, framed_ctx};
    use crate::glyph_buffer::{Cell, GlyphBuffer, Rect};
    let c = framed_ctx();
    let view = CampScreen::new(&c, bonded(&c)).view(&c);
    let black = c.palette.get(crate::color::UiColor::Black);
    let paint = |c: &crate::screen::Ctx| {
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
        glyph::paint(c, &view, &mut buf);
        buf
    };
    let buf = paint(&c);
    assert_menu_framed(&c, &buf, &view.sections, glyph::SECTIONS);
    assert_framed(&buf, "ui/panel.png", glyph::PANEL);
    crate::frames::guard_tests::assert_apart(&buf, &[]);
    let list = view.list.as_ref().expect("the units");
    let (left, top) = (glyph::PANEL.x + 2, glyph::PANEL.y + 1);
    let (wide, tall) = crate::widgets::menu::glyph::size(&c, list);
    let (cw, ch) = buf.spec().cell_px();
    let own = Rect::new(left * cw - 5, top * ch - 5, wide * cw + 10, tall * ch + 10);
    let inside = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image.path() == "ui/panel.png" && own.intersect(&s.clip) == Some(s.clip));
    assert_eq!(inside.count(), 0, "no frame round the list");
    // Its box's border cells blank, on the panel's fill.
    let corner = buf.get(left, top).unwrap();
    assert_eq!(
        (corner.glyph, corner.bg),
        (' ', crate::frames::bg(&c, crate::frames::PANEL))
    );
    let glyphs = paint(&crate::screen::tests::ctx());
    assert_eq!(glyphs.get(left, top).unwrap().glyph, '┌');
}
