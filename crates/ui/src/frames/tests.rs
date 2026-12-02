//! The frame name → look helper (ticket 1380): the picture look, the
//! glyph look, and a build without the picture.

use shuyi_assets::image::{ImageInfo, ImageTable};
use trpg_content::frames::{Borders, NineSlice, UiFrames};

use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::{BoxStyle, Sprite};
use crate::screen::tests::ctx;

/// The bought frames' stand-ins: the embedded `frames.ron` read over
/// images of the bought pictures' sizes, so a test sees what a build with
/// the art sees (never the art itself).
pub(crate) fn bought_frames() -> UiFrames {
    let panel = ImageInfo::new(96, 96);
    let images = ImageTable::new(
        [
            ("ui/panel.png", panel),
            ("ui/menu.png", panel),
            ("ui/map_menu.png", panel),
            ("ui/options.png", panel),
            ("ui/dialogue.png", panel),
            ("ui/portrait.png", ImageInfo::new(144, 144)),
            ("ui/plate.png", ImageInfo::new(33, 32)),
        ]
        .into(),
    );
    trpg_content::frames::load(&images).unwrap()
}

/// [`ctx`] with the bought frames' stand-ins.
pub(crate) fn framed_ctx() -> Ctx {
    let mut c = ctx();
    c.game.content.frames = bought_frames();
    c
}

/// Asserts that the window on the cells `window` wears the frame `image`
/// (its picture's path, `ui/panel.png`): the picture's sprites lie over
/// the window widened by the frame's outset (5 console pixels) and cover
/// all of it, and none lies over its inside cells. Only the sprites shown
/// within that widened window count, so a screen's other windows in the
/// same frame (side by side, or inside this one) are left out.
pub(crate) fn assert_framed(buf: &GlyphBuffer, image: &str, window: Rect) {
    let (cw, ch) = buf.spec().cell_px();
    let outer = Rect::new(
        window.x * cw - 5,
        window.y * ch - 5,
        window.w * cw + 10,
        window.h * ch + 10,
    );
    let inside = Rect::new(
        (window.x + 1) * cw,
        (window.y + 1) * ch,
        (window.w - 2) * cw,
        (window.h - 2) * ch,
    );
    let shown = outer.intersect(&buf.pixel_bounds());
    let within = |s: &Sprite| shown.is_some_and(|o| s.clip.intersect(&o) == Some(s.clip));
    let parts: Vec<_> = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image.path() == image && within(s))
        .collect();
    assert_ne!(parts.len(), 0, "no {image} sprite for {window:?}");
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for s in &parts {
        x0 = x0.min(s.dest.x);
        y0 = y0.min(s.dest.y);
        x1 = x1.max(s.dest.x + s.dest.w);
        y1 = y1.max(s.dest.y + s.dest.h);
        assert_eq!(
            s.clip.intersect(&inside),
            None,
            "{image} over the inside: {s:?}"
        );
    }
    let bounds = buf.pixel_bounds();
    let expected = outer.intersect(&bounds).unwrap();
    let found = Rect::new(x0, y0, x1 - x0, y1 - y0)
        .intersect(&bounds)
        .unwrap();
    assert_eq!(found, expected, "{image} around {window:?}");
}

/// Asserts that a title plate (`ui/plate.png`) lies behind the text on the
/// cells `text` (the plate whose body starts nearest it, when a screen has
/// several titles).
pub(crate) fn assert_plated(buf: &GlyphBuffer, text: Rect) {
    let (cw, ch) = buf.spec().cell_px();
    let behind = Rect::new(text.x * cw, text.y * ch, text.w * cw, ch);
    let plate: Vec<_> = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image.path() == "ui/plate.png")
        .collect();
    let off = |s: &&Sprite| ((s.dest.x - behind.x).abs(), (s.dest.y - behind.y).abs());
    let body = plate.iter().filter(|s| s.src.w == 1).min_by_key(off);
    let body = body.unwrap_or_else(|| panic!("no plate behind {text:?}: {plate:?}"));
    assert_eq!(
        body.dest.y,
        behind.y - 8,
        "the title's row 8 px down the plate"
    );
    assert_eq!(body.dest.x, behind.x - 6, "6 px of body before the title");
    assert_eq!(body.dest.w, behind.w + 12, "and after it");
}

fn plain() -> PanelLook {
    PanelLook::new(BoxStyle::Double, Rgb::new(1, 2, 3), Rgb::new(4, 5, 6))
}

#[test]
fn the_picture_look_frames_a_window_with_its_fill_and_the_plate() {
    let c = framed_ctx();
    let look = framed(&c, PANEL, plain());
    let frame = look.frame.expect("a frame");
    assert_eq!(frame.outset, 5);
    assert_eq!(
        frame.slice.borders,
        Borders {
            left: 22,
            top: 33,
            right: 22,
            bottom: 32
        }
    );
    assert_eq!(look.bg, Rgb::new(0x3a, 0x2c, 0x36));
    assert_eq!(look.text, plain().text);
    let plate = look.plate.expect("a plate");
    assert_eq!((plate.pad, plate.text_top), (6, 8));
    assert_eq!(bg(&c, MAP_MENU), Rgb::new(0x26, 0x38, 0x57));
    assert_eq!(framed(&c, MENU, plain()).bg, Rgb::new(0x38, 0x2b, 0x33));
}

#[test]
fn the_glyph_look_keeps_the_lines() {
    let mut c = framed_ctx();
    c.change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    assert_eq!(framed(&c, PANEL, plain()), plain());
    assert_eq!(bg(&c, PANEL), c.palette.get(UiColor::PanelBg));
}

#[test]
fn without_the_picture_the_lines_stay_whatever_the_look() {
    let c = ctx();
    assert_eq!(c.settings().game.window_look, WindowLook::Pictures);
    assert_eq!(framed(&c, PANEL, plain()), plain());
    // One frame's picture missing: that window keeps its lines.
    let mut c = framed_ctx();
    c.game.content.frames.frames.remove(MENU);
    assert_eq!(framed(&c, MENU, plain()), plain());
    assert!(framed(&c, PANEL, plain()).frame.is_some());
}

#[test]
fn the_playdate_keeps_its_one_bit_windows() {
    let mut c = framed_ctx();
    c.game.skin_set = SkinSet::Playdate;
    assert_eq!(framed(&c, PANEL, plain()), plain());
}

#[test]
fn a_plate_goes_behind_a_skins_own_title() {
    let c = framed_ctx();
    let mut buf = GlyphBuffer::new(
        20,
        4,
        crate::glyph_buffer::Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    plate_behind(&c, &mut buf, Rect::new(5, 0, 8, 1));
    let sprites = buf.sprites();
    assert_eq!(sprites.len(), 3, "{sprites:?}");
    let slice: NineSlice = bought_frames().plate(TITLE).unwrap().slice;
    assert!(sprites.iter().all(|s| s.image == slice.picture.image));
    let mut glyphs = ctx();
    glyphs.game.content.frames = bought_frames();
    glyphs
        .change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    let mut buf = GlyphBuffer::new(
        20,
        4,
        crate::glyph_buffer::Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    plate_behind(&glyphs, &mut buf, Rect::new(5, 0, 8, 1));
    assert_eq!(buf.sprites().len(), 0);
}

/// Asserts that the menu `view` painted at `at` wears the side panel's
/// frame (1381: the menus outside the battle).
pub(crate) fn assert_menu_framed(c: &Ctx, buf: &GlyphBuffer, view: &MenuView, at: (i32, i32)) {
    let (w, h) = menu_glyph::size(c, view);
    assert_framed(buf, "ui/panel.png", Rect::new(at.0, at.1, w, h));
}

#[test]
fn a_fading_menu_fades_its_frame_with_it() {
    let c = framed_ctx();
    let menu: crate::widgets::Menu = crate::widgets::Menu::new(vec![
        crate::widgets::MenuItem::new("Start"),
        crate::widgets::MenuItem::new("Quit"),
    ]);
    let view = menu.view();
    let stale = crate::glyph_buffer::Cell::new('x', Rgb::new(9, 9, 9), Rgb::new(9, 9, 9));
    let at = (4, 4);
    let (w, h) = menu_glyph::size(&c, &view);
    // As the menu painted at once, but for its pictures' brightness.
    let mut whole = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu(&c, &view, &mut whole, at, PANEL);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu_fading(&c, &view, &mut buf, at, PANEL, 0.5);
    assert_menu_framed(&c, &buf, &view, at);
    for y in 0..i32::from(buf.height()) {
        for x in 0..i32::from(buf.width()) {
            assert_eq!(buf.get(x, y), whole.get(x, y), "({x}, {y})");
        }
    }
    assert_eq!(buf.get(at.0 + w, at.1).unwrap().glyph, 'x', "past the box");
    assert_eq!(buf.get(at.0 + w - 1, at.1 + h - 1).unwrap().glyph, ' ');
    assert_eq!(buf.hits(), whole.hits(), "the pointer's areas");
    let dim: Vec<_> = buf.sprites().iter().map(|s| s.brightness).collect();
    assert_eq!(dim, vec![128; whole.sprites().len()]);
    let mut solid = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu_fading(&c, &view, &mut solid, at, PANEL, 1.0);
    assert_eq!(solid.sprites(), whole.sprites());
    // The glyph look: the menu as it always was.
    let mut glyphs = ctx();
    glyphs.game.content.frames = bought_frames();
    glyphs
        .change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    let mut lines = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu_fading(&glyphs, &view, &mut lines, at, PANEL, 0.5);
    let mut plain = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    let base = menu_glyph::look(&glyphs);
    menu_glyph::paint_with(&glyphs, &view, &mut plain, at.0, at.1, &base);
    assert_eq!(lines.get(at.0, at.1), plain.get(at.0, at.1));
    assert_eq!(lines.get(at.0 + w - 1, at.1 + h - 1).unwrap().glyph, '┘');
    assert_eq!(lines.sprites().len(), 0);
}

/// `screen` drawn on the PC's console with `c`.
pub(crate) fn drawn(
    screen: &dyn crate::screen::Screen<crate::screen::Shuyi>,
    c: &Ctx,
) -> GlyphBuffer {
    let dark = Rgb::new(0, 0, 0);
    let empty = crate::glyph_buffer::Cell::new(' ', dark, dark);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, empty);
    screen.draw(c, &mut buf);
    buf
}

/// Asserts that `buf` holds a menu and that every menu in it (each
/// widget's whole box, as it records it for the pointer) wears the side
/// panel's frame (1381).
pub(crate) fn assert_menus_framed(buf: &GlyphBuffer) {
    let (cw, ch) = buf.spec().cell_px();
    let boxes: Vec<_> = buf
        .hits()
        .iter()
        .filter(|h| h.item == shuyi_ui::frame::Hit::AREA)
        .map(|h| Rect::new(h.rect.x / cw, h.rect.y / ch, h.rect.w / cw, h.rect.h / ch))
        .collect();
    assert_ne!(boxes.len(), 0, "no menu");
    for window in boxes {
        assert_framed(buf, "ui/panel.png", window);
    }
}

/// Asserts that `buf` holds a whole frame of the picture `image` (its
/// four corners and four edges at least) and a title plate.
fn assert_wears(buf: &GlyphBuffer, image: &str) {
    let parts = buf
        .sprites()
        .iter()
        .filter(|s| s.image.path() == image)
        .count();
    assert!(parts >= 8, "{parts} {image} sprites");
    let plate = buf
        .sprites()
        .iter()
        .any(|s| s.image.path() == "ui/plate.png");
    assert!(plate, "a title plate");
}

/// The engine's boxes take their frames by kind through the game's hook
/// (1381): Options its slate frame, the text box `Panel_G`, the rest the
/// side panel's; and none while the windows wear lines.
#[test]
fn the_engines_boxes_take_their_frames_by_kind() {
    assert_eq!(engine_frame(PanelKind::Options), OPTIONS);
    assert_eq!(engine_frame(PanelKind::TextBox), DIALOGUE);
    for kind in [
        PanelKind::KeyBindings,
        PanelKind::LayoutPicker,
        PanelKind::Profiles,
        PanelKind::Question,
        PanelKind::NameEntry,
        PanelKind::Menu,
    ] {
        assert_eq!(engine_frame(kind), PANEL, "{kind:?}");
    }
    let mut c = framed_ctx();
    sync(&c);
    let options = c.panel_look(PanelKind::Options, plain());
    assert_eq!(options.bg, Rgb::new(0x31, 0x35, 0x3a), "slate");
    assert!(options.frame.is_some() && options.plate.is_some());
    let text_box = c.panel_look(PanelKind::TextBox, plain());
    assert_eq!(text_box.frame, framed(&c, DIALOGUE, plain()).frame);
    c.change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    sync(&c);
    assert_eq!(c.panel_look(PanelKind::Options, plain()), plain());
    c.change_settings(|s| s.game.window_look = WindowLook::Pictures)
        .unwrap();
    sync(&c);
    c.use_playdate_skins();
    assert_eq!(c.panel_look(PanelKind::Question, plain()), plain());
}

/// Options in its slate frame; key bindings, the layout picker and the
/// profile screen in the side panel's, each title on its plate (1381).
#[test]
fn the_engines_screens_wear_their_frames() {
    let c = framed_ctx();
    assert_wears(
        &drawn(&crate::screens::options::screen(), &c),
        "ui/options.png",
    );
    let keys = crate::screens::key_bindings::screen(&c);
    assert_wears(&drawn(&keys, &c), "ui/panel.png");
    let profile = crate::screens::profile::screen(&c);
    assert_wears(&drawn(&profile, &c), "ui/panel.png");
    let picker = crate::screens::layout_picker::change(&c);
    assert_wears(&drawn(&picker, &c), "ui/panel.png");
    // Told the windows wear lines, the same screens draw none.
    let mut lines = framed_ctx();
    lines
        .change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    let buf = drawn(&crate::screens::options::screen(), &lines);
    assert_eq!(buf.sprites().len(), 0);
}
