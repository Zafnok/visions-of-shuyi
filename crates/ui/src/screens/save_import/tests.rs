use super::*;
use crate::screen::tests::ctx;
use crate::screens::actions::assert_declares;
use shuyi_ui::StoragePlace;

/// The screen declares the keys it reads, and opens only where the
/// platform has files a player reaches.
#[test]
fn the_screen_declares_its_keys_and_opens_only_with_files() {
    let mut c = ctx();
    assert!(ImportScreen::open(&mut c, Channel::Profile).is_none());
    c.platform.storage_place = StoragePlace::Folder("C:/saves".to_owned());
    let screen = ImportScreen::open(&mut c, Channel::Profile);
    let screen = screen.unwrap_or_else(|| panic!("no screen"));
    assert_declares(&screen, ACTIONS);
    assert!(screen.is_waiting());
}

/// The help line is on the screen's bottom row, whole and centered.
#[test]
fn the_help_line_is_on_the_bottom_row() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::{Cell, GlyphBuffer};
    let mut c = ctx();
    c.platform.storage_place = StoragePlace::Folder("C:/saves".to_owned());
    let screen = ImportScreen::open(&mut c, Channel::Profile);
    let screen = screen.unwrap_or_else(|| panic!("no screen"));
    let blank = Cell::new(
        ' ',
        c.palette.get(crate::color::UiColor::Text),
        c.palette.get(crate::color::UiColor::Black),
    );
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    let view = screen.view(&c);
    glyph::paint(&c, &view, &mut buf);
    let bottom = i32::from(buf.height()) - 1;
    let row: String = (0..i32::from(buf.width()))
        .map(|x| buf.get(x, bottom).map_or(' ', |cell| cell.glyph))
        .collect();
    let help = view.help.plain();
    assert_ne!(help.trim(), "");
    assert_eq!(row.trim(), help.trim(), "row {bottom}: {row:?}");
}

/// The picture look frames the panel (1381).
#[test]
fn the_picture_look_frames_the_panel() {
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::{Cell, GlyphBuffer};
    let mut c = crate::frames::tests::framed_ctx();
    c.platform.storage_place = StoragePlace::Folder("C:/saves".to_owned());
    let screen = ImportScreen::open(&mut c, Channel::Profile);
    let screen = screen.unwrap_or_else(|| panic!("no screen"));
    let black = c.palette.get(crate::color::UiColor::Black);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    glyph::paint(&c, &screen.view(&c), &mut buf);
    crate::frames::tests::assert_framed(&buf, "ui/panel.png", glyph::PANEL);
    crate::frames::guard_tests::assert_apart(&buf, &[]);
}
