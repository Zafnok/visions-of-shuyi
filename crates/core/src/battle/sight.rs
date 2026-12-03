//! Sight on a dark floor (ticket 1278; `docs/design/delves.md`, *The
//! dark* and *Hints of enemies you can't see*). Pure and deterministic
//! (ADR-0004): what a side sees is worked out from the state alone.
//!
//! # Rules
//!
//! On a map that is [dark](crate::BattleMap::dark):
//!
//! - **Each unit sees 2 tiles** round it ([`SIGHT_RADIUS`]): a circle of
//!   radius 2 on the grid, 5 × 5 at its widest without the four corners
//!   ([`in_sight`]). Walls don't block it *(Claude's starting rule: the
//!   design names only the distance)*.
//! - **A side sees** what any unit allied to it sees
//!   ([`Faction::is_allied_to`]): the player's army with the green
//!   allies, each other faction with its own units *(Claude's starting
//!   rule)*. A unit is seen when its tile is; a side always sees its own
//!   units, as each sees its own tile.
//! - **A side can't target what it can't see**: an attack or an attack
//!   spell at a unit its side doesn't see, the attacker counted on the
//!   tile it attacks from, is refused ([`CommandError::Unseen`]). Every
//!   other action with a target reaches only units next to it or near it,
//!   always seen.
//! - **Hints** ([`BattleState::hints`]): the unseen hostile units within
//!   [`HINT_REACH`] tiles (Manhattan) of a unit of the side, grouped by
//!   which of eight directions they lie in from the side's centre (the
//!   mean of its units' tiles), each group with a fuzzy count and how near
//!   its nearest is. No tile and no exact count.
//!
//! On a lit map every side sees every tile, and there are no hints.

use crate::prelude::*;

use alloc::collections::BTreeMap;

use super::{BattleState, CommandError};
use crate::geom::Pos;
use crate::movement::TileSet;
use crate::unit::{Faction, Unit, UnitId};

/// How far a unit sees on a dark floor, in tiles (`delves.md`).
pub const SIGHT_RADIUS: i32 = 2;

/// The most `dx² + dy²` a unit sees: radius 2's circle, `r² + r` (the
/// sums of two squares go 4, 5, 8, so any of 5 to 7 draws the same
/// circle).
const SIGHT_SQUARED: u64 = 6;

/// How far from a unit of a side an unseen enemy is still hinted at, in
/// tiles (Manhattan; `delves.md`'s starting value, tunable).
pub const HINT_REACH: u32 = 10;

/// Whether a unit on `from` sees `to` on a dark floor: within the circle
/// of radius [`SIGHT_RADIUS`] (`dx² + dy² ≤ r² + r`, 5 × 5 without its
/// corners).
pub fn in_sight(from: Pos, to: Pos) -> bool {
    let d = |a: i32, b: i32| u64::from(a.abs_diff(b));
    let (dx, dy) = (d(from.x, to.x), d(from.y, to.y));
    dx * dx + dy * dy <= SIGHT_SQUARED
}

/// One of eight directions on the map, `N` up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Compass {
    /// Up.
    N,
    /// Up and right.
    NE,
    /// Right.
    E,
    /// Down and right.
    SE,
    /// Down.
    S,
    /// Down and left.
    SW,
    /// Left.
    W,
    /// Up and left.
    NW,
}

impl Compass {
    /// Every direction, clockwise from `N`.
    pub const ALL: [Compass; 8] = [
        Compass::N,
        Compass::NE,
        Compass::E,
        Compass::SE,
        Compass::S,
        Compass::SW,
        Compass::W,
        Compass::NW,
    ];

    /// The direction of the step `(dx, dy)` (`dy` down): a straight one
    /// when one part is more than twice the other, else a diagonal; `N`
    /// for no step.
    pub fn of(dx: i32, dy: i32) -> Compass {
        let (ax, ay) = (dx.unsigned_abs(), dy.unsigned_abs());
        // A part less than half the other counts as none.
        let sx = if ay > 2 * ax { 0 } else { dx.signum() };
        let sy = if ax > 2 * ay { 0 } else { dy.signum() };
        match (sx, sy) {
            (1, -1) => Compass::NE,
            (1, 0) => Compass::E,
            (1, 1) => Compass::SE,
            (0, 1) => Compass::S,
            (-1, 1) => Compass::SW,
            (-1, 0) => Compass::W,
            (-1, -1) => Compass::NW,
            _ => Compass::N,
        }
    }

    /// Its unit step: `(dx, dy)`, each `-1`, `0` or `1`.
    pub fn step(self) -> (i32, i32) {
        match self {
            Compass::N => (0, -1),
            Compass::NE => (1, -1),
            Compass::E => (1, 0),
            Compass::SE => (1, 1),
            Compass::S => (0, 1),
            Compass::SW => (-1, 1),
            Compass::W => (-1, 0),
            Compass::NW => (-1, -1),
        }
    }
}

/// How many unseen enemies a hint is about, fuzzily.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Amount {
    /// One.
    One,
    /// Two or three.
    Few,
    /// Four or more.
    Many,
}

impl Amount {
    /// The amount of `n` enemies (`n` ≥ 1).
    pub fn of(n: usize) -> Amount {
        match n {
            0 | 1 => Amount::One,
            2 | 3 => Amount::Few,
            _ => Amount::Many,
        }
    }
}

/// How near a hint's nearest unseen enemy is to a unit of the side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Nearness {
    /// 7 to [`HINT_REACH`] tiles.
    Far,
    /// 5 or 6 tiles.
    Near,
    /// 4 tiles or fewer (an unseen enemy is at least 3 away).
    Close,
}

impl Nearness {
    /// The nearness of an enemy `distance` tiles away.
    pub fn of(distance: u32) -> Nearness {
        match distance {
            0..=4 => Nearness::Close,
            5..=6 => Nearness::Near,
            _ => Nearness::Far,
        }
    }
}

/// A hint of unseen enemies: which way, about how many, about how near.
/// Never a tile (ticket 1278).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Hint {
    /// Which way they are from the side's centre.
    pub dir: Compass,
    /// About how many.
    pub amount: Amount,
    /// How near the nearest is.
    pub nearness: Nearness,
}

impl BattleState {
    /// Whether the battle is on a dark floor ([`BattleMap::dark`]).
    ///
    /// [`BattleMap::dark`]: crate::BattleMap::dark
    pub fn is_dark(&self) -> bool {
        self.map.dark
    }

    /// The units whose eyes `faction` sees with: those allied to it.
    fn eyes_of(&self, faction: Faction) -> impl Iterator<Item = &Unit> {
        self.units
            .iter()
            .filter(move |u| faction.is_allied_to(u.faction))
    }

    /// The tiles `faction` sees (see the module docs): every tile on a lit
    /// map.
    pub fn visible_to(&self, faction: Faction) -> TileSet {
        self.visible_to_with(faction, None)
    }

    /// [`visible_to`](Self::visible_to) with unit `moved.0` on tile
    /// `moved.1` instead of its own: what a move about to be made would
    /// show (the player's screen, while it picks the move's action).
    pub fn visible_to_with(&self, faction: Faction, moved: Option<(UnitId, Pos)>) -> TileSet {
        let tiles = &self.map.tiles;
        let mut seen = TileSet::new(tiles.width(), tiles.height());
        if !self.is_dark() {
            for pos in tiles.positions() {
                seen.insert(pos);
            }
            return seen;
        }
        let eyes: Vec<Pos> = self
            .eyes_of(faction)
            .map(|unit| match moved {
                Some((id, to)) if id == unit.id => to,
                _ => unit.pos,
            })
            .collect();
        for pos in tiles.positions() {
            if eyes.iter().any(|&at| in_sight(at, pos)) {
                seen.insert(pos);
            }
        }
        seen
    }

    /// Whether `faction` sees tile `pos`: always on a lit map.
    pub fn sees(&self, faction: Faction, pos: Pos) -> bool {
        !self.is_dark() || self.eyes_of(faction).any(|u| in_sight(u.pos, pos))
    }

    /// Whether `unit`'s side would see `pos` with `unit` on `dest`.
    pub(crate) fn sees_from(&self, unit: &Unit, dest: Pos, pos: Pos) -> bool {
        !self.is_dark()
            || in_sight(dest, pos)
            || self
                .eyes_of(unit.faction)
                .any(|u| u.id != unit.id && in_sight(u.pos, pos))
    }

    /// Refuses an attack by `unit` from `dest` at a unit on `pos` its side
    /// wouldn't see there.
    pub(super) fn check_seen(
        &self,
        unit: &Unit,
        dest: Pos,
        target: &Unit,
    ) -> Result<(), CommandError> {
        if self.sees_from(unit, dest, target.pos) {
            Ok(())
        } else {
            Err(CommandError::Unseen(target.id))
        }
    }

    /// The units on the map `faction` sees, in the battle's order: all of
    /// them on a lit map.
    pub fn seen_units(&self, faction: Faction) -> Vec<Unit> {
        self.units
            .iter()
            .filter(|u| self.sees(faction, u.pos))
            .cloned()
            .collect()
    }

    /// The hints `faction` has of the hostile units it can't see (see the
    /// module docs), clockwise from `N`; none on a lit map.
    pub fn hints(&self, faction: Faction) -> Vec<Hint> {
        if !self.is_dark() {
            return Vec::new();
        }
        let eyes: Vec<Pos> = self.eyes_of(faction).map(|u| u.pos).collect();
        let Some(centre) = centre(&eyes) else {
            return Vec::new();
        };
        let mut groups: BTreeMap<Compass, (usize, u32)> = BTreeMap::new();
        for unit in &self.units {
            if !faction.is_hostile_to(unit.faction) || eyes.iter().any(|&e| in_sight(e, unit.pos)) {
                continue;
            }
            let near = eyes.iter().map(|&e| Pos::manhattan(e, unit.pos)).min();
            let Some(distance) = near.filter(|&d| d <= HINT_REACH) else {
                continue;
            };
            let dir = Compass::of(unit.pos.x - centre.x, unit.pos.y - centre.y);
            let group = groups.entry(dir).or_insert((0, u32::MAX));
            group.0 += 1;
            group.1 = group.1.min(distance);
        }
        groups
            .into_iter()
            .map(|(dir, (n, distance))| Hint {
                dir,
                amount: Amount::of(n),
                nearness: Nearness::of(distance),
            })
            .collect()
    }
}

/// The mean of `tiles`, rounded down; `None` for none.
pub fn centre(tiles: &[Pos]) -> Option<Pos> {
    let n = i32::try_from(tiles.len()).ok().filter(|&n| n > 0)?;
    let (sx, sy) = tiles.iter().fold((0, 0), |(x, y), p| (x + p.x, y + p.y));
    Some(Pos::new(sx.div_euclid(n), sy.div_euclid(n)))
}
