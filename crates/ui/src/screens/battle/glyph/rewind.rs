//! The glyph look of the rewind screen: the map as the map skin paints it,
//! a double box over the side panel, the title lit, the charges (in the
//! warning colour when none are left), the entries word-wrapped to the
//! panel (wrapped lines indented), the highlighted one inverted and
//! scrolled into view, and the question at the bottom; the lesson box over
//! the map and the help row, as on the battle screen.

use super::{TEXT_W, TEXT_X, clear, paint_help, paint_lesson};
use crate::color::UiColor;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::layout::{MAP_VIEW, SIDE_PANEL, side_panel, side_panel_down};
use crate::screens::battle::view::{RewindScreenView, RewindView};
use crate::widgets::{ListCursor, wrap_indented};
use shuyi_assets::font::CellWidths;

/// Row of the title.
pub const TITLE_ROW: i32 = SIDE_PANEL.y + 1;

/// Row of the charges line.
pub const CHARGES_ROW: i32 = TITLE_ROW + 1;

/// First row of the list, after a blank row.
pub const LIST_ROW: i32 = TITLE_ROW + 3;

/// Row of the confirm prompt (the list stops above it).
pub const PROMPT_ROW: i32 = SIDE_PANEL.y + SIDE_PANEL.h - 3;

/// Indent of an entry's wrapped lines.
const WRAP_INDENT: &str = "  ";

/// Paints the whole rewind screen `view`: the map, the list, the lesson
/// and the help row.
pub fn paint(ctx: &Ctx, view: &RewindScreenView, buf: &mut GlyphBuffer) {
    clear(ctx, buf);
    let map = view.map.as_ref();
    ctx.game
        .map_skin
        .paint_on(ctx, &view.scene, map, MAP_VIEW, buf);
    paint_list(ctx, &view.list, buf);
    if let Some(lesson) = &view.lesson {
        paint_lesson(ctx, &view.scene, lesson, buf);
    }
    paint_help(ctx, &view.help, view.debug_hint.as_ref(), buf);
}

/// Paints the rewind screen's list `view` over the side panel: title, charges,
/// the list (scrolled to keep the highlighted entry in view) and the
/// prompt.
pub fn paint_list(ctx: &Ctx, view: &RewindView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorder));
    let look = frames::framed(ctx, frames::PANEL, look);
    let bg = look.bg;
    // In the side panel's place in either look (1460), its rows with it.
    let panel = side_panel(ctx);
    let dy = side_panel_down(ctx);
    let prompt_row = panel.y + panel.h - 3;
    buf.panel(panel, &look, None);
    let print = |buf: &mut GlyphBuffer, y, text: &str, fg, bg| {
        buf.print(TEXT_X, y, text, fg, bg);
    };
    print(
        buf,
        TITLE_ROW + dy,
        &view.title,
        c(UiColor::TextHighlight),
        bg,
    );
    let charges = if view.spent {
        c(UiColor::HpLow)
    } else {
        c(UiColor::Text)
    };
    print(buf, CHARGES_ROW + dy, &view.charges, charges, bg);
    if let Some(nothing) = &view.nothing {
        print(buf, LIST_ROW + dy, nothing, c(UiColor::TextDim), bg);
        return;
    }
    let blocks: Vec<Vec<String>> = view.entries.iter().map(|e| wrap(e, buf.widths())).collect();
    let first = first_shown(&blocks, view.focus, prompt_row - 1 - (LIST_ROW + dy));
    let mut y = LIST_ROW + dy;
    for (i, block) in blocks.iter().enumerate().skip(first) {
        let rows = i32::try_from(block.len()).unwrap_or(i32::MAX);
        if y + rows > prompt_row - 1 {
            break;
        }
        let (fg, row_bg) = if i == view.focus {
            (bg, c(UiColor::PanelBorderFocus))
        } else {
            (c(UiColor::Text), bg)
        };
        let top = y;
        for text in block {
            buf.fill_rect(
                Rect::new(TEXT_X - 1, y, SIDE_PANEL.w - 2, 1),
                Cell::new(' ', fg, row_bg),
            );
            print(buf, y, text, fg, row_bg);
            y += 1;
        }
        if i == view.focus {
            let entry = Rect::new(TEXT_X - 1, top, SIDE_PANEL.w - 2, rows);
            frames::cursor::focus_row(ctx, buf, entry, (frames::cursor::TEXT, bg));
        }
    }
    if let Some(ask) = &view.prompt {
        print(buf, prompt_row, ask, c(UiColor::TextHighlight), bg);
    }
}

/// `line` word-wrapped to the panel's text width, wrapped lines indented.
fn wrap(line: &str, widths: &CellWidths) -> Vec<String> {
    wrap_to(line, TEXT_W, widths)
}

/// `line` word-wrapped to `width` cells as `widths` measure them, wrapped
/// lines indented (the Playdate's window too, ticket 1039).
pub fn wrap_to(line: &str, width: usize, widths: &CellWidths) -> Vec<String> {
    wrap_indented(line, width, WRAP_INDENT, widths)
}

/// The first block to show so that blocks `first..=focus` fit in `rows`.
/// (`focus` itself if even it alone doesn't fit).
pub fn first_shown(blocks: &[Vec<String>], focus: usize, rows: i32) -> usize {
    let heights: Vec<usize> = blocks.iter().map(Vec::len).collect();
    let room = usize::try_from(rows).unwrap_or(0);
    let mut cursor = ListCursor::new(blocks.len()).at(focus);
    cursor.window_by_heights(&heights, room).start
}

#[cfg(test)]
mod tests;
