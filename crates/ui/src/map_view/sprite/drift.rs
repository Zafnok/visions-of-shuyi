// engine-friction: 1316 (the kit's MapScene has no slot for a look of the game's own over the whole map, so the battle's view carries the effect beside its scene)
//! The effect drifting over the battle map, on the sprite skin (ticket
//! 1316, `docs/design/look-and-feel.md`, *Moving tiles and effects*):
//! the battle's [`Effect`], a drawn loop whose every frame tiles
//! seamlessly, laid over the whole map from its top-left corner (so it
//! moves with the map as the view scrolls) at the frame and shift
//! [`Effect::placed`] gives for the battle's seed and the scene's clock.
//! The game draws none of its pixels (ADR-0038): each copy of the frame is
//! a sprite item of the effect's sheet.
//!
//! **Draw order.** Over the ground and the units, under the cursor, the
//! threat arrows and the edge arrows, and under everything a screen draws
//! over the map (menus, the panel): the kit's `paint_over` step.
//!
//! Like the moving tiles ([`super::moving`]), it plays at the `Full` tier
//! only (`ctx.platform.graphics`: the Playdate is `Reduced`, where an
//! effect shows nothing) and holds its frame at time 0 while idle motion
//! is off. It is in the map's light, unless it makes its own (fireflies).

use crate::prelude::*;

use trpg_content::effect::Effect;
use trpg_content::motion::{Drawn, Show};
use trpg_core::{Grid, Pos, TerrainId};

use crate::glyph_buffer::{GlyphBuffer, Layer, Paint, PxRect, Rect, Sprite};
use crate::map_view::grid::Grid as TileGrid;
use crate::map_view::scene::MapScene;
use crate::screen::{Ctx, IdleMotion};

use super::{side, src_rect};

/// The effect a battle map shows drifting over it: plain data for the
/// screen's view, beside its scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    /// The effect's id, in the content's [`Effects`](trpg_content::Effects).
    pub effect: String,
    /// Where in its loop the map starts and how far its tiling is shifted
    /// ([`Effect::placed`]): the battle's own.
    pub seed: u64,
}

impl Drift {
    /// The effect battle `battle` names in `ctx`'s content, if any, with
    /// the battle's seed ([`seed_of`]).
    pub fn of_battle(ctx: &Ctx, battle: &str) -> Option<Self> {
        let effect = ctx.game.content.effects.battles.get(battle)?;
        Some(Self {
            effect: effect.clone(),
            seed: seed_of(battle),
        })
    }
}

/// A battle's seed for its effect: its id's FNV-1a hash, so a battle shows
/// its effect the same way every time it is played.
pub fn seed_of(battle: &str) -> u64 {
    battle.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Paints `drift` over `scene` in `grid`, a part of the map whose terrain
/// is `map` (`None`: the scene is the map), with `ctx`'s tier, idle motion
/// and lights. Nothing for an effect the content hasn't or whose picture
/// this build lacks.
pub fn paint(
    ctx: &Ctx,
    drift: &Drift,
    scene: &MapScene,
    grid: &TileGrid,
    map: Option<&Grid<TerrainId>>,
    buf: &mut GlyphBuffer,
) {
    let Some(effect) = ctx.game.content.effects.effects.get(&drift.effect) else {
        return;
    };
    let Some(image) = effect.image else {
        return;
    };
    let t_ms = match effect.motion.drawn(ctx.platform.graphics) {
        Drawn::Still(Show::Nothing) => return,
        Drawn::Still(Show::FirstFrame) => 0,
        Drawn::Moving => match ctx.idle_motion {
            IdleMotion::On => scene.clock_ms,
            IdleMotion::Off => 0,
        },
    };
    let Some(shown) = shown(scene, grid, map) else {
        return;
    };
    let placed = effect.placed(drift.seed, t_ms);
    let src = src_rect(effect.frame_rect(placed.frame));
    let paint = paint_of(ctx, effect, scene);
    let (w, h) = (side(effect.frame_px.0), side(effect.frame_px.1));
    let (fw, fh) = (w * grid.zoom(), h * grid.zoom());
    // The map's top-left corner, the tiling shifted up and left from it.
    let (cx, cy) = grid.tile_px(Pos::new(0, 0));
    let x0 = cx - side(placed.shift.0) * grid.zoom();
    let y0 = cy - side(placed.shift.1) * grid.zoom();
    let top = shown.y - (shown.y - y0).rem_euclid(fh);
    let left = shown.x - (shown.x - x0).rem_euclid(fw);
    for y in (top..shown.y + shown.h).step_by(step(fh)) {
        for x in (left..shown.x + shown.w).step_by(step(fw)) {
            let dest = Rect::new(x, y, fw, fh);
            if let Some(clip) = dest.intersect(&shown) {
                let mut sprite = Sprite::new(image, src, dest, Layer::Over);
                sprite.clip = clip;
                sprite.paint = paint;
                buf.add_sprite(sprite);
            }
        }
    }
}

/// A frame's side in pixels as a step of a range: at least 1.
fn step(px: i32) -> usize {
    usize::try_from(px).unwrap_or(1).max(1)
}

/// The pixels the effect covers: the drawn tiles that are on the map.
fn shown(scene: &MapScene, grid: &TileGrid, map: Option<&Grid<TerrainId>>) -> Option<PxRect> {
    let view = grid.bounds();
    let (w, h) = match map {
        Some(map) => (i32::from(map.width()), i32::from(map.height())),
        // The scene is the map: its own tiles.
        None => scene.size,
    };
    let origin = match map {
        Some(_) => Pos::new(0, 0),
        None => scene.origin,
    };
    let (x, y) = grid.tile_px(origin);
    let (tw, th) = grid.tile;
    view.intersect(&Rect::new(x, y, tw * w, th * h))
}

/// How the effect's pixels are coloured: in the scene's light, unless it
/// makes its own.
fn paint_of(ctx: &Ctx, effect: &Effect, scene: &MapScene) -> Paint {
    if effect.glows {
        return Paint::Image;
    }
    match ctx.game.content.lighting.get(&scene.look.light) {
        Some(light) if !light.is_plain() => Paint::Shaded(light),
        _ => Paint::Image,
    }
}

#[cfg(test)]
mod tests;
