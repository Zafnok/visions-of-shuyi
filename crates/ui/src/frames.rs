//! The picture look's window frames (ticket 1380, `docs/design/look-and-feel.md`,
//! *Windows (the picture look)*): a window's skin builds its
//! [`PanelLook`] as before and passes it through [`framed`] with the
//! frame's name. With the *Window look* option on pictures and the
//! frame's picture in this build, the look gets the picture frame, the
//! frame's fill as its background and the title plate; otherwise it comes
//! back as it went in, so the glyph look draws exactly as before.
//!
//! The frames themselves are data (`assets/ui/frames.ron`,
//! [`trpg_content::frames`]); the engine draws them
//! (`shuyi_ui::frame::draw::PanelFrame`, engine#3249).

use crate::prelude::*;

use shuyi_ui::frame::draw::{PanelFrame, TitlePlate};
use trpg_content::frames::{Frame, Plate};

use crate::color::{Rgb, UiColor};
use crate::glyph_buffer::{Cell, GlyphBuffer, PanelLook, Rect};
use crate::screen::{Ctx, Shuyi, SkinSet};
use crate::settings::WindowLook;
use crate::widgets::menu::{MenuView, glyph as menu_glyph};
use shuyi_ui::frame::draw::PanelKind;

/// The side panel's and the battle's boxes' frame.
pub const PANEL: &str = "panel";
/// The unit menu's and its sub-menus' frame.
pub const MENU: &str = "menu";
/// The map menu's frame.
pub const MAP_MENU: &str = "map_menu";
/// Options' frame (its fill slate grey-blue).
pub const OPTIONS: &str = "options";
/// The dialogue text box's frame.
pub const DIALOGUE: &str = "dialogue";
/// The dialogue portraits' frame, at 1.5x.
pub const PORTRAIT: &str = "portrait";
/// The plate a window's title sits on.
pub const TITLE: &str = "title";

/// Whether the windows wear pictures: the PC's skins, with *Window look*
/// on pictures, in a build with the bought frames (the side panel's). A
/// build without them draws lines everywhere, though it has the public
/// portraits' frame (CC0, `assets/ui/portrait.png`): one look, not a mix.
pub fn pictures(ctx: &Ctx) -> bool {
    ctx.game.skin_set == SkinSet::Glyph
        && ctx.settings().game.window_look == WindowLook::Pictures
        && ctx.game.content.frames.frame(PANEL).is_some()
}

/// The frame called `name`, when the windows wear pictures and this
/// build has its picture.
pub fn frame(ctx: &Ctx, name: &str) -> Option<Frame> {
    pictures(ctx)
        .then(|| ctx.game.content.frames.frame(name))
        .flatten()
}

/// The title plate, when the windows wear pictures and this build has its
/// picture.
pub fn plate(ctx: &Ctx) -> Option<Plate> {
    pictures(ctx)
        .then(|| ctx.game.content.frames.plate(TITLE))
        .flatten()
}

/// The frame the engine's box of `kind` wears: Options its own, the
/// dialogue text box its own, every other box the side panel's.
pub fn engine_frame(kind: PanelKind) -> &'static str {
    match kind {
        PanelKind::Options => OPTIONS,
        PanelKind::TextBox => DIALOGUE,
        _ => PANEL,
    }
}

/// The look of the engine's box of `kind` ([`GameData::panel_look`]):
/// `look` in its frame ([`engine_frame`]) with the title plate, while the
/// windows wear pictures ([`Shuyi::windows_framed`]); else `look`.
///
/// [`GameData::panel_look`]: shuyi_ui::GameData::panel_look
pub fn engine_look(game: &Shuyi, kind: PanelKind, look: PanelLook) -> PanelLook {
    if !game.windows_framed.get() {
        return look;
    }
    let frames = &game.content.frames;
    framed_with(look, frames.frame(engine_frame(kind)), frames.plate(TITLE))
}

// engine-friction: engine#3283, moves (game 1450 deletes it)
/// Tells the engine's boxes whether the windows wear pictures now
/// ([`pictures`]): the game's skins call it before they draw an engine
/// screen or widget, since [`GameData::panel_look`] sees no settings.
///
/// [`GameData::panel_look`]: shuyi_ui::GameData::panel_look
pub fn sync(ctx: &Ctx) {
    ctx.game.windows_framed.set(pictures(ctx));
}

/// `look` in the frame called `name` ([`framed_with`]).
pub fn framed(ctx: &Ctx, name: &str, look: PanelLook) -> PanelLook {
    framed_with(look, frame(ctx, name), plate(ctx))
}

/// `look` with `frame`'s picture in place of its lines, `frame`'s fill as
/// its background and `plate` behind its title; `look` itself without a
/// frame.
pub fn framed_with(look: PanelLook, frame: Option<Frame>, plate: Option<Plate>) -> PanelLook {
    let Some(f) = frame else {
        return look;
    };
    let panel = PanelFrame::new(f.slice).with_outset(f.outset);
    let plate = plate.map(|p| {
        TitlePlate::new(p.slice)
            .with_pad(p.pad)
            .with_text_top(p.text_top)
    });
    let mut look = look.with_frame(Some(panel)).with_plate(plate);
    let [r, g, b] = f.fill;
    look.bg = Rgb::new(r, g, b);
    look
}

/// Paints the menu `view` with its top-left corner at `(x, y)`, its box
/// in the frame called `name` (the menu widget's own look otherwise).
/// Returns the look it drew with, for a skin's prints in its border.
pub fn paint_menu(
    ctx: &Ctx,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    name: &str,
) -> PanelLook {
    let look = framed(ctx, name, menu_glyph::look(ctx));
    menu_glyph::paint_with(ctx, view, buf, x, y, &look);
    look
}

/// [`paint_menu`] for a menu that fades in, `solid` of the way: its
/// frame's pictures drawn that solid too ([`paint_fading`]).
pub fn paint_menu_fading(
    ctx: &Ctx,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    name: &str,
    solid: f32,
) -> PanelLook {
    let look = framed(ctx, name, menu_glyph::look(ctx));
    let (w, h) = menu_glyph::size(ctx, view);
    paint_fading(buf, Rect::new(x, y, w, h), solid, |b| {
        menu_glyph::paint_with(ctx, view, b, x, y, &look);
    });
    look
}

// engine-friction: no engine ticket (accepted): `GlyphBuffer::dim` leaves
// sprites, and a buffer's items can't be changed once added.
/// Runs `paint`, which paints a window on the cells `rect`, with the
/// window's pictures (its frame, its plate) `solid` of the way bright:
/// for a window that fades in, whose cells the skin dims by `solid` after
/// (`GlyphBuffer::dim` fades cells, never sprites). `paint` paints into a
/// buffer of its own; its cells in `rect`, its hit areas and its sprites,
/// faded, come over to `buf`.
pub fn paint_fading(
    buf: &mut GlyphBuffer,
    rect: Rect,
    solid: f32,
    paint: impl FnOnce(&mut GlyphBuffer),
) {
    let empty = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let mut window = GlyphBuffer::with_spec(buf.spec(), empty).with_widths(buf.widths().clone());
    paint(&mut window);
    // As the window's own fill would, this cuts what lay under it.
    buf.fill_rect(rect, empty);
    for cy in rect.y..rect.y + rect.h {
        for cx in rect.x..rect.x + rect.w {
            if let Some(cell) = window.get(cx, cy) {
                buf.set(cx, cy, *cell);
            }
        }
    }
    for hit in window.hits() {
        buf.hit(hit.rect, hit.widget, hit.item);
    }
    window.fade(solid);
    for sprite in window.sprites() {
        buf.add_sprite(sprite);
    }
}

/// The background of a window framed as `name`: its frame's fill, or the
/// panels' colour in the glyph look. For a skin's prints inside the
/// window.
pub fn bg(ctx: &Ctx, name: &str) -> Rgb {
    frame(ctx, name).map_or_else(
        || ctx.palette.get(UiColor::PanelBg),
        |f| {
            let [r, g, b] = f.fill;
            Rgb::new(r, g, b)
        },
    )
}

/// Puts the title plate behind the text on the cells `text` when the
/// windows wear pictures, for a title a skin prints itself (centred, say)
/// rather than through the panel.
pub fn plate_behind(ctx: &Ctx, buf: &mut GlyphBuffer, text: Rect) {
    if let Some(p) = plate(ctx) {
        let plate = TitlePlate::new(p.slice)
            .with_pad(p.pad)
            .with_text_top(p.text_top);
        buf.title_plate(&plate, text);
    }
}

/// Prints `title` with a space each side, centred on the row `row`, in
/// `fg` (the cells keep their background), with the title plate behind
/// it in the picture look: a title a skin sets into a window's top
/// border itself.
pub fn centred_title(ctx: &Ctx, buf: &mut GlyphBuffer, row: Rect, title: &str, fg: Rgb) {
    let shown = format!(" {title} ");
    let cells = buf.text_cells(&shown).min(row.w);
    buf.print_centered(row, &shown, fg);
    let x = row.x + (row.w - cells) / 2;
    plate_behind(ctx, buf, Rect::new(x + 1, row.y, cells - 2, 1));
}

/// Prints `title` with a space each side from `at` in `colors` (its
/// text and background), with the title plate behind it in the picture
/// look. Returns how many cells it took.
pub fn title_at(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    title: &str,
    (fg, bg): (Rgb, Rgb),
) -> i32 {
    let n = i32::from(buf.print(x, y, &format!(" {title} "), fg, bg));
    plate_behind(ctx, buf, Rect::new(x + 1, y, n - 2, 1));
    n
}

#[cfg(test)]
pub(crate) mod tests;
