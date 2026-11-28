use super::*;

use trpg_content::guide_picture::Topic;

use crate::Rgb;
use crate::console::ConsoleSpec;
use crate::glyph_buffer::{Cell, GlyphBuffer};
use crate::input::Action;
use crate::screens::battle::BattleScreen;

/// A picture staged in the test battle `quick`: a tenth of a second, the
/// cursor up, a tenth of a second.
fn def() -> GuidePicture {
    GuidePicture {
        topic: Topic::Lesson("cursor".into()),
        battle: "quick".into(),
        centre: (20, 14),
        steps: vec![
            Step::Wait(100),
            Step::Act(Action::CursorUp),
            Step::Wait(100),
        ],
    }
}

/// The tile under the staged battle's cursor, read from its map scene.
fn cursor(p: &Picture) -> Option<trpg_core::Pos> {
    let game = p.game()?;
    game.screen::<BattleScreen>()?
        .scene(game.ctx())
        .cursor_tile()
}

#[test]
fn a_picture_plays_its_steps_at_their_times_and_starts_over() {
    let ctx = crate::screen::tests::ctx();
    let mut p = Picture::new(&ctx, &def()).unwrap();
    assert_eq!(
        p.game().and_then(Game::top_screen),
        Some(BattleScreen::NAME)
    );
    let start = cursor(&p).unwrap();
    // Not yet: the first wait hasn't run out.
    p.tick(0.05);
    assert_eq!(cursor(&p), Some(start));
    assert!(!p.at_end());
    // It has: the cursor went up, and the last wait is under way.
    p.tick(0.06);
    assert_eq!(cursor(&p), Some(trpg_core::Pos::new(start.x, start.y - 1)));
    assert!(p.at_end());
    // The loop is over: the battle starts afresh, the cursor where it was.
    p.tick(0.1);
    assert_eq!(cursor(&p), Some(start));
    assert!(!p.at_end());
}

#[test]
fn no_picture_below_the_full_graphics_tier_or_in_the_playdates_skins() {
    let mut ctx = crate::screen::tests::ctx();
    assert!(shown(&ctx));
    ctx.platform = ctx.platform.clone().with_graphics(GraphicsTier::Reduced);
    assert!(!shown(&ctx));
    assert!(Picture::new(&ctx, &def()).is_none());
    let mut ctx = crate::screen::tests::ctx();
    ctx.game.skin_set = SkinSet::Playdate;
    assert!(Picture::new(&ctx, &def()).is_none());
}

/// The 32 × 12 cells of `frame` from `(x, y)`, cut by hand.
fn cut(frame: &GlyphBuffer, x: i32, y: i32) -> GlyphBuffer {
    let spec = ConsoleSpec {
        cols: 32,
        rows: 12,
        ..frame.spec()
    };
    let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let mut out = GlyphBuffer::with_spec(spec, blank).with_widths(frame.widths().clone());
    out.blit(frame, -x, -y);
    out
}

/// Every cell of a 32 × 12 buffer, row by row.
fn cells(b: &GlyphBuffer) -> Vec<Option<Cell>> {
    (0..12)
        .flat_map(|y| (0..32).map(move |x| (x, y)))
        .map(|(x, y)| b.get(x, y).copied())
        .collect()
}

#[test]
fn the_crop_is_its_size_around_the_centre_and_stays_on_the_screen() {
    let ctx = crate::screen::tests::ctx();
    let at = |centre| {
        let p = Picture::new(&ctx, &GuidePicture { centre, ..def() }).unwrap();
        let frame = p.game().unwrap().buffer().clone();
        (p.crop(32, 12).unwrap(), frame)
    };
    let (crop, frame) = at((20, 14));
    assert_eq!((crop.width(), crop.height()), (32, 12));
    // Centred on (20, 14): from (4, 8), and not from elsewhere.
    assert_eq!(cells(&crop), cells(&cut(&frame, 4, 8)));
    assert_ne!(cells(&crop), cells(&cut(&frame, 36, 20)));
    // Centred on a corner, it stays on the 100 × 32 screen: from (0, 0),
    // or from (68, 20) at the other corner.
    let (corner, frame) = at((0, 0));
    assert_eq!(cells(&corner), cells(&cut(&frame, 0, 0)));
    let (corner, frame) = at((99, 31));
    assert_eq!(cells(&corner), cells(&cut(&frame, 68, 20)));
}

#[test]
fn its_debug_names_it_and_its_topic() {
    let ctx = crate::screen::tests::ctx();
    let p = Picture::new(&ctx, &def()).unwrap();
    let shown = format!("{p:?}");
    assert!(shown.starts_with("Picture"), "{shown}");
    assert!(shown.contains("cursor"), "{shown}");
}

/// A battle that doesn't exist (the file is checked, but a picture made
/// by hand isn't) shows nothing, and playing it does nothing.
#[test]
fn a_picture_whose_battle_wont_start_shows_nothing() {
    let ctx = crate::screen::tests::ctx();
    let mut p = Picture::new(
        &ctx,
        &GuidePicture {
            battle: "no_such_battle".into(),
            ..def()
        },
    )
    .unwrap();
    p.tick(1.0);
    assert!(p.game().is_none());
    assert!(p.crop(32, 12).is_none());
}

#[test]
fn show_moves_the_crop_until_the_loop_starts_again() {
    let ctx = crate::screen::tests::ctx();
    let def = GuidePicture {
        steps: vec![Step::Wait(100), Step::Show((80, 6)), Step::Wait(100)],
        ..def()
    };
    let mut p = Picture::new(&ctx, &def).unwrap();
    let at = |p: &Picture, x: i32, y: i32| p.game().unwrap().buffer().get(x, y).copied();
    let crop = |p: &Picture| p.crop(32, 12).unwrap().get(0, 0).copied();
    // Centred on (20, 14), then on (80, 6): kept on the screen, (68, 0).
    assert_eq!(crop(&p), at(&p, 4, 8));
    p.tick(0.11);
    assert_eq!(crop(&p), at(&p, 68, 0));
    p.tick(0.1);
    assert_eq!(crop(&p), at(&p, 4, 8));
}

/// A loop that opens with an action plays it at once, before any time
/// passes, and again at once when it starts over.
#[test]
fn an_action_at_the_start_plays_before_any_time_passes() {
    let ctx = crate::screen::tests::ctx();
    let start = cursor(&Picture::new(&ctx, &def()).unwrap()).unwrap();
    let def = GuidePicture {
        steps: vec![Step::Act(Action::CursorUp), Step::Wait(100)],
        ..def()
    };
    let up = Some(trpg_core::Pos::new(start.x, start.y - 1));
    let mut p = Picture::new(&ctx, &def).unwrap();
    assert_eq!(cursor(&p), up);
    p.tick(0.1);
    assert_eq!(cursor(&p), up);
}
