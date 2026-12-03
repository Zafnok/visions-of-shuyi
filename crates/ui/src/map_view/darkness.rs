//! How this game's map skins paint a dark floor (ticket 1278,
//! `docs/design/delves.md`, *The dark*): the [`dark`] layers of the scene,
//! taken off it before the kit's skin paints the rest ([`Night::take`]),
//! then painted over the ground by [`InTheDark`], round the skin's own
//! painter of units. Animated from the scene's clock alone.
//!
//! - **The dark:** a tile the player doesn't see is shaded by the `dark`
//!   light of `data/lighting.ron` (a dark navy), or `dark_edge` on the edge
//!   of the light (an unlit tile beside a lit one), so the light has a soft
//!   edge. The glyph look shades its cells' colours by it; the picture look
//!   draws the ground's pictures again over it in it; the Playdate fills
//!   the tile with its palette's `map_unlit` dither
//!   (`playdate@onebit.ron`), its glyphs still black on it.
//! - **Eyes:** a pair of `•` on the tile in the palette's
//!   `text_highlight` gold (the Playdate's own `map_eyes`; the picture look:
//!   `images/dark_eyes.png`), each pair blinking on its own beat and away
//!   for part of a longer one ([`eyes_open`]), so they can't be counted.
//! - **Red glow:** the tile's ground washed towards the enemy's red, faint,
//!   plain or strong ([`GLOW`]), pulsing slowly; on the Playdate, its
//!   palette's `map_glow` lines.
//!
//! The PC's palettes have no colours of their own for it: the palette
//! sampler has room for no more (`debug.rs`, `PALETTE_HEADROOM`).
//!
//! *Claude's starting look* (tunable): 0088's pictures are the reference,
//! "a dark navy wash with soft edges round each unit's light".

use crate::prelude::*;
use alloc::collections::BTreeSet;

use shuyi_ui::grid::glyph::{TILE_W_CELLS, cell_of};
use shuyi_ui::grid::skin::UnitPainter;
use trpg_core::Pos;
use trpg_core::rng::mix_at;

use super::grid::Grid;
use super::scene::{MapScene, UnitView, dark};
use crate::color::{Rgb, UiColor};
use crate::glyph_buffer::{Cell, GlyphBuffer, Item, Paint, Rect, Sprite};
use crate::screen::Ctx;

/// The lights of a deep unlit tile and of one on the light's edge.
pub const UNLIT: (&str, &str) = ("dark", "dark_edge");

/// How strongly the red glow tints a tile: faint, plain, strong.
pub const GLOW: [f32; 3] = [0.32, 0.48, 0.64];

/// The picture of a pair of eyes (the picture look).
pub const EYES_PATH: &str = "images/dark_eyes.png";

/// The glyph of an eye (the glyph looks): one in each cell of its tile.
pub const EYE: char = '•';

/// A dark floor's layers, taken off a scene.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Night {
    /// The tiles the player doesn't see.
    pub unlit: BTreeSet<Pos>,
    /// Where eyes blink.
    pub eyes: Vec<Pos>,
    /// The glowing tiles, faint, plain and strong.
    pub glow: [Vec<Pos>; 3],
}

impl Night {
    /// `scene`'s dark-floor layers, taken off it; `None` if it has none
    /// (a lit map).
    pub fn take(scene: &mut MapScene) -> Option<Night> {
        let layers = dark::take(scene);
        if layers.is_empty() {
            return None;
        }
        let mut night = Night::default();
        for layer in layers {
            let tiles = layer.tiles.into_iter();
            if layer.kind == dark::UNLIT {
                night.unlit.extend(tiles);
            } else if layer.kind == dark::EYES {
                night.eyes.extend(tiles);
            } else if let Some(i) = dark::GLOW.iter().position(|&g| g == layer.kind) {
                night.glow[i].extend(tiles);
            }
        }
        Some(night)
    }

    /// The light of unlit tile `pos` of `scene`: deep, or on the light's
    /// edge (a lit tile of the view beside it, corners too).
    fn depth(&self, scene: &MapScene, pos: Pos) -> &'static str {
        let (xs, ys) = (pos.x - 1..=pos.x + 1, pos.y - 1..=pos.y + 1);
        let lit = ys
            .flat_map(|y| xs.clone().map(move |x| Pos::new(x, y)))
            .any(|n| {
                scene.tile(n).is_some_and(|t| t.terrain.is_some()) && !self.unlit.contains(&n)
            });
        if lit { UNLIT.1 } else { UNLIT.0 }
    }
}

/// Whether the eyes on `pos` are open at `clock_ms`: each pair blinks
/// for a fifth of a second every 1.8 to 3.4 seconds, and is away a third
/// of a 5 to 8 second beat, each pair's beats its own (from its tile).
pub fn eyes_open(pos: Pos, clock_ms: u64) -> bool {
    let h = tile_hash(pos);
    let blink = 1800 + h % 1600;
    let away = 5000 + (h >> 16) % 3000;
    // Where in each beat the pair starts: less than a beat, so the time
    // never runs past `u64` (and each part of the sum shows).
    let (blink_from, away_from) = ((h >> 32) % 1000, (h >> 40) % 2000);
    let shut = (clock_ms + blink_from) % blink < 200;
    let gone = (clock_ms + away_from) % away < away / 3;
    !shut && !gone
}

/// How strongly the glow pulses at `clock_ms`: from 0.8 to 1 and back
/// every 2.4 seconds.
pub fn pulse(clock_ms: u64) -> f32 {
    let ms = clock_ms % 2400;
    // Up from 0 to 1200, then down again: exact in an `f32`.
    let tri = f32::from(u16::try_from(ms.min(2400 - ms)).unwrap_or(0));
    0.8 + 0.2 * tri / 1200.0
}

/// A hash of a tile, for its eyes' beats.
fn tile_hash(pos: Pos) -> u64 {
    let x = u64::from(pos.x.unsigned_abs());
    mix_at(x, u64::from(pos.y.unsigned_abs()))
}

/// Which look paints the night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The glyph look: cells.
    Glyph,
    /// The picture look over its terrain pictures: the ground's items from
    /// this index on.
    Pictures {
        /// The index of the first item the ground painted.
        ground_from: usize,
    },
    /// The Playdate's one bit: cells, filled.
    OneBit,
}

/// A skin's painter of units, `units`, with a dark floor's `night` painted
/// over the ground under them and its eyes over them.
pub struct InTheDark<'a> {
    /// The skin's own painter.
    pub units: &'a dyn UnitPainter<UnitView>,
    /// What to paint.
    pub night: &'a Night,
    /// How.
    pub look: Look,
    /// The frame's context: its palette, its images, its lights.
    pub ctx: &'a Ctx,
}

impl InTheDark<'_> {
    /// The palette's colour `name`, else `fallback`'s.
    fn ink(&self, name: &str, fallback: UiColor) -> Rgb {
        let palette = &self.ctx.palette;
        palette
            .lookup(name)
            .unwrap_or_else(|| palette.get(fallback))
    }

    /// The dark and the glow in cells (the glyph looks).
    fn paint_cells(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer, fill: bool) {
        let unlit = self.ink("map_unlit", UiColor::Black);
        let lights = &self.ctx.game.content.lighting;
        for &pos in &self.night.unlit {
            let Some((x, y)) = cell_of(grid, pos) else {
                continue;
            };
            let light = lights.get(self.night.depth(scene, pos));
            let shade = |c: Rgb| light.map_or(c, |l| l.apply([c.r, c.g, c.b]).into());
            for x in x..x + TILE_W_CELLS {
                if let Some(&cell) = buf.get(x, y) {
                    let (fg, bg) = if fill {
                        (cell.fg, unlit)
                    } else {
                        (shade(cell.fg), shade(cell.bg))
                    };
                    buf.set(x, y, Cell { fg, bg, ..cell });
                }
            }
        }
        let glow = self.ink("map_glow", UiColor::Enemy);
        let pulse = pulse(scene.clock_ms);
        for (tiles, strength) in self.night.glow.iter().zip(GLOW) {
            for &pos in tiles {
                if let Some((x, y)) = cell_of(grid, pos) {
                    let cells = Rect::new(x, y, TILE_W_CELLS, 1);
                    if fill {
                        for x in x..x + TILE_W_CELLS {
                            if let Some(&cell) = buf.get(x, y) {
                                buf.set(x, y, Cell { bg: glow, ..cell });
                            }
                        }
                    } else {
                        buf.blend_bg(cells, glow, strength * pulse);
                    }
                }
            }
        }
    }

    // engine-friction: engine#3286
    /// The dark and the glow over the ground's pictures: each picture the
    /// ground painted on an unlit tile drawn again over it in the dark's
    /// light (the light's edge in `dark_edge`'s), and a wash of it in
    /// `map_glow` on a glowing tile. What else lies on the ground there
    /// (the ranges' tints and lines) is drawn again over that, as it was.
    fn paint_pictures(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer, from: usize) {
        let lights = &self.ctx.game.content.lighting;
        let shade = |name: &str| lights.get(name).map(Paint::Shaded);
        let (Some(deep), Some(edge)) = (shade(UNLIT.0), shade(UNLIT.1)) else {
            return;
        };
        let ground: Vec<Item> = buf.items()[from.min(buf.items().len())..].to_vec();
        for &pos in &self.night.unlit {
            let Some(tile) = grid.rect(pos) else {
                continue;
            };
            let paint = if self.night.depth(scene, pos) == UNLIT.0 {
                deep
            } else {
                edge
            };
            for item in &ground {
                match item {
                    Item::Sprite(s) => {
                        let Some(clip) = s.clip.intersect(&tile) else {
                            continue;
                        };
                        let mut copy = *s;
                        copy.clip = clip;
                        if matches!(s.paint, Paint::Image | Paint::Shaded(_)) {
                            copy.paint = paint;
                        }
                        buf.add_sprite(copy);
                    }
                    Item::Rect(o) => {
                        if let Some(rect) = o.rect.intersect(&tile) {
                            let mut copy = *o;
                            copy.rect = rect;
                            buf.add_overlay(copy);
                        }
                    }
                    _ => {}
                }
            }
        }
        let glow = self.ink("map_glow", UiColor::Enemy);
        let pulse = pulse(scene.clock_ms);
        for (tiles, strength) in self.night.glow.iter().zip(GLOW) {
            for &pos in tiles {
                let Some(tile) = grid.rect(pos) else {
                    continue;
                };
                for item in &ground {
                    let Item::Sprite(s) = item else {
                        continue;
                    };
                    let Some(clip) = s.clip.intersect(&tile) else {
                        continue;
                    };
                    if matches!(s.paint, Paint::Image | Paint::Shaded(_)) {
                        let mut wash = *s;
                        wash.clip = clip;
                        wash.paint = Paint::Solid(glow);
                        wash.opacity = crate::color::to_channel(255.0 * strength * pulse);
                        buf.add_sprite(wash);
                    }
                }
            }
        }
    }

    /// The eyes open at the scene's clock.
    fn paint_eyes(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        let open = self
            .night
            .eyes
            .iter()
            .copied()
            .filter(|&p| eyes_open(p, scene.clock_ms));
        if let Look::Pictures { .. } = self.look {
            let Some(image) = self.ctx.game.content.images.id(EYES_PATH) else {
                return;
            };
            let art = Rect::new(0, 0, 9, 3);
            for pos in open {
                let Some(tile) = grid.rect(pos) else {
                    continue;
                };
                let art_tile = grid.art_tile();
                let at = ((art_tile.w - art.w) / 2, (art_tile.h - art.h) / 2);
                let dest = grid.zoomed((tile.x, tile.y), Rect::new(at.0, at.1, art.w, art.h));
                let mut sprite = Sprite::new(image, art, dest, crate::glyph_buffer::Layer::Over);
                if let Some(clip) = dest.intersect(&grid.bounds()) {
                    sprite.clip = clip;
                    buf.add_sprite(sprite);
                }
            }
            return;
        }
        let fg = self.ink("map_eyes", UiColor::TextHighlight);
        for pos in open {
            let Some((x, y)) = cell_of(grid, pos) else {
                continue;
            };
            for x in x..x + TILE_W_CELLS {
                if let Some(&cell) = buf.get(x, y) {
                    buf.set(
                        x,
                        y,
                        Cell {
                            glyph: EYE,
                            fg,
                            ..cell
                        },
                    );
                }
            }
        }
    }
}

impl UnitPainter<UnitView> for InTheDark<'_> {
    fn paint_under(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        self.units.paint_under(scene, grid, buf);
        match self.look {
            Look::Glyph => self.paint_cells(scene, grid, buf, false),
            Look::OneBit => self.paint_cells(scene, grid, buf, true),
            Look::Pictures { ground_from } => self.paint_pictures(scene, grid, buf, ground_from),
        }
    }

    fn paint(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        self.units.paint(scene, grid, buf);
    }

    fn paint_over(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        self.units.paint_over(scene, grid, buf);
        self.paint_eyes(scene, grid, buf);
    }
}

#[cfg(test)]
mod tests;
