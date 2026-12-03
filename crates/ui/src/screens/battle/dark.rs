//! A dark floor on the battle screen (ticket 1278, `docs/design/delves.md`,
//! *The dark* and *Hints of enemies you can't see*): what the player sees,
//! the dark laid on the scene's other tiles, and the hints of the enemies
//! it hides, eyes or a red glow as the Options say (`Unseen enemies`).
//! Plain data on the scene ([`dark`]); the skins paint it.
//!
//! # Where the hints go (*Claude's starting rules*)
//!
//! From the battle's hints ([`BattleState::hints`]: a direction from the
//! party's centre, about how many, about how near), never from a tile:
//!
//! - **Eyes:** for each hint, one pair for one enemy, two for a few, three
//!   for many, and one pair more; the skins blink each pair on a beat of
//!   its own, so at any moment some are shut and they can't be counted.
//!   They sit on dark open tiles in the hint's direction, as far from the
//!   party's nearest unit as its nearness says (3–4 tiles close, 5–6 near,
//!   7–10 far; any of them if none is free), chosen by a hash of the
//!   battle's turn and the direction, no two side by side, and **never on
//!   a tile a unit stands on**. So they move only when the turn changes or
//!   the party's light does.
//! - **Red glow:** the lit tiles at the light's edge (with a dark tile
//!   beside them) in the hint's direction glow red: faint for one far
//!   enemy, strong for many or close ones (amount and nearness each count
//!   0 to 2: a sum of 0–1 faint, 2 plain, 3–4 strong).

use crate::prelude::*;

use trpg_core::{
    Amount, BattleState, Compass, Faction, HINT_REACH, Hint, Nearness, Pos, TileSet, UnitId,
};

use crate::map_view::MapScene;
use crate::map_view::scene::dark;
use crate::settings::UnseenEnemies;

/// What the player sees of `state`, with unit `moved` drawn on another
/// tile (a move being shown or about to be made): every tile on a lit map.
pub fn player_sight(state: &BattleState, moved: Option<(UnitId, Pos)>) -> TileSet {
    state.visible_to_with(Faction::Player, moved)
}

/// Whether a unit of `faction` on `pos` is shown to the player who sees
/// `sight`: the player's side always is.
pub fn shown(sight: &TileSet, faction: Faction, pos: Pos) -> bool {
    Faction::Player.is_allied_to(faction) || sight.contains(pos)
}

/// Lays a dark floor's layers on `scene`: the tiles outside `sight`, then
/// the hints as `hint` says. Nothing on a lit map.
pub fn lay(scene: &mut MapScene, state: &BattleState, sight: &TileSet, hint: UnseenEnemies) {
    if !state.is_dark() {
        return;
    }
    let tiles = &state.map().tiles;
    scene.tint(
        tiles.positions().filter(|&p| !sight.contains(p)),
        dark::UNLIT,
    );
    let hints = state.hints(Faction::Player);
    match hint {
        UnseenEnemies::Eyes => scene.tint(eyes(state, sight, &hints), dark::EYES),
        UnseenEnemies::RedGlow => {
            for (level, glowing) in glow(state, sight, &hints).into_iter().enumerate() {
                scene.tint(glowing, dark::GLOW[level]);
            }
        }
    }
}

/// The player's units' tiles and their centre.
fn party(state: &BattleState) -> (Vec<Pos>, Option<Pos>) {
    let eyes: Vec<Pos> = state
        .units()
        .iter()
        .filter(|u| Faction::Player.is_allied_to(u.faction))
        .map(|u| u.pos)
        .collect();
    let centre = trpg_core::battle::centre(&eyes);
    (eyes, centre)
}

/// How many pairs of eyes a hint of `amount` shows, the extra one counted.
pub fn pairs(amount: Amount) -> usize {
    match amount {
        Amount::One => 2,
        Amount::Few => 3,
        Amount::Many => 4,
    }
}

/// The distances from the party a hint of `nearness` puts its eyes at.
fn band(nearness: Nearness) -> core::ops::RangeInclusive<u32> {
    match nearness {
        Nearness::Close => 3..=4,
        Nearness::Near => 5..=6,
        Nearness::Far => 7..=HINT_REACH,
    }
}

/// Where the eyes of `hints` blink (see the module docs).
pub fn eyes(state: &BattleState, sight: &TileSet, hints: &[Hint]) -> Vec<Pos> {
    let (party, Some(centre)) = party(state) else {
        return Vec::new();
    };
    let tiles = &state.map().tiles;
    let open = |p: Pos| {
        tiles.get(p).is_some_and(|&t| {
            state
                .terrain()
                .get(t)
                .is_some_and(|r| r.move_cost.iter().any(Option::is_some))
        })
    };
    let taken: Vec<Pos> = state.units().iter().map(|u| u.pos).collect();
    let mut out: Vec<Pos> = Vec::new();
    for hint in hints {
        let away = |p: &Pos| party.iter().map(|&e| Pos::manhattan(e, *p)).min();
        let toward: Vec<Pos> = tiles
            .positions()
            .filter(|&p| !sight.contains(p) && open(p) && !taken.contains(&p))
            .filter(|p| Compass::of(p.x - centre.x, p.y - centre.y) == hint.dir)
            .filter(|p| away(p).is_some_and(|d| d <= HINT_REACH))
            .collect();
        let banded: Vec<Pos> = toward
            .iter()
            .copied()
            .filter(|p| away(p).is_some_and(|d| band(hint.nearness).contains(&d)))
            .collect();
        let mut free = if banded.is_empty() { toward } else { banded };
        for i in 0..pairs(hint.amount) {
            free.retain(|p| out.iter().all(|&o| Pos::manhattan(o, *p) > 1));
            if free.is_empty() {
                break;
            }
            let roll = jitter(state.turn(), hint.dir, i);
            let at = free.remove(usize::try_from(roll % free.len() as u64).unwrap_or(0));
            out.push(at);
        }
    }
    out
}

/// A hash of the turn, a direction and a pair's index: where its eyes go.
fn jitter(turn: u32, dir: Compass, i: usize) -> u64 {
    let mut z = u64::from(turn) << 32 | (dir as u64) << 8 | i as u64;
    // SplitMix64's finaliser.
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The red glow of `hints`: the light's edge tiles in each hint's
/// direction, by strength (faint, plain, strong; see the module docs).
pub fn glow(state: &BattleState, sight: &TileSet, hints: &[Hint]) -> [Vec<Pos>; 3] {
    let mut out: [Vec<Pos>; 3] = Default::default();
    let (_, Some(centre)) = party(state) else {
        return out;
    };
    let tiles = &state.map().tiles;
    let dark = |p: Pos| tiles.get(p).is_some() && !sight.contains(p);
    let edge: Vec<Pos> = sight
        .iter()
        .filter(|&p| tiles.neighbors4(p).any(dark))
        .collect();
    for hint in hints {
        let score = hint.amount as usize + hint.nearness as usize;
        let level = match score {
            0 | 1 => 0,
            2 => 1,
            _ => 2,
        };
        let side = edge
            .iter()
            .copied()
            .filter(|p| Compass::of(p.x - centre.x, p.y - centre.y) == hint.dir);
        out[level].extend(side);
    }
    out
}

#[cfg(test)]
mod tests;
