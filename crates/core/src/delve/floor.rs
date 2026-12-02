//! A delve floor's plan (ticket 1277): rooms carved from a seed, the
//! party's tiles, the hole down, the enemies and chests, and where what a
//! cave-in carried lands. Pure and deterministic: the same delve, floor,
//! seed and carried units give the same plan (ADR-0139).
//!
//! # Rules
//!
//! *Claude's starting rules*, all tunable by the bots (`delves.md` says
//! only "rooms and corridors of about 14 × 10"):
//!
//! - **Rooms.** The floor is solid wall with its inside split in two
//!   across its longer side, again and again while both halves can be at
//!   least [`MIN_PART`]; each last part holds one room, a wall's width
//!   short of its right and bottom edges. Each split joins a room of each
//!   half with an L-shaped corridor, so every room can be walked to.
//! - **Doors** are closed (the `door` terrain is impassable): one is set,
//!   one time in two, in the wall above a room, where only the room is
//!   open beside it, so it blocks no way.
//! - **The party's tiles**: the open tiles nearest, by walking, the centre
//!   of a random room, as many as the largest party.
//! - **The hole** (not on the last floor): a random open tile at least
//!   three fifths of the longest walk from there.
//! - **Enemies**: on random open tiles at least [`ENEMY_GAP`] steps from
//!   there, of a random template of the delve's, at its level.
//! - **Chests**: on random free open tiles, with a random loot of the
//!   delve's.
//! - **What the cave-in carried** (`delves.md`): each unit left behind,
//!   then each enemy that followed, on the free open tile whose distance
//!   (Manhattan) to the nearest party tile is closest to its distance from
//!   the hole, random among equals; no safe spot, enemies may be near.
//!
//! engine-friction: engine#2119 (BSP rooms and connectivity repair) is
//! parked; the carver here is its stand-in until the pin bump after it.

use crate::prelude::*;

use alloc::collections::{BTreeSet, VecDeque};

use super::DelveDef;
use crate::battle::TileRect;
use crate::geom::{Grid, Pos};
use crate::rng::{RandomSource, SimRng, mix_at, mix64};
use crate::shop::Loot;
use crate::terrain::TerrainId;
use crate::unit::{CharacterId, Level};

/// The smallest part a split leaves, in tiles (width, height).
pub const MIN_PART: (i32, i32) = (4, 3);
/// The fewest steps between the party's anchor and an enemy.
pub const ENEMY_GAP: u32 = 4;

/// What the last floor's cave-in carries to the next: the units left
/// behind and the enemies that follow, each with its distance from the
/// hole.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carried {
    /// The units left behind.
    pub players: Vec<(CharacterId, u32)>,
    /// The enemies that follow, in order.
    pub enemies: Vec<u32>,
}

/// An enemy of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedEnemy {
    /// Its generic template.
    pub template: String,
    /// Its level.
    pub level: Level,
    /// Its tile.
    pub pos: Pos,
}

/// A planned floor (see the module docs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloorPlan {
    /// The terrain.
    pub tiles: Grid<TerrainId>,
    /// The group's tiles, nearest the anchor first.
    pub party: Vec<Pos>,
    /// The hole down; none on the last floor.
    pub hole: Option<Pos>,
    /// The enemies.
    pub enemies: Vec<PlannedEnemy>,
    /// The chests.
    pub chests: Vec<(Pos, Loot)>,
    /// Where each unit left behind lands.
    pub left_behind: Vec<(CharacterId, Pos)>,
    /// Where each enemy that followed lands, in order.
    pub followers: Vec<Pos>,
    /// The floor's battle seed.
    pub seed: u64,
}

/// Plans floor `floor` of delve `def` for the visit seeded `seed`, with what
/// the last floor's cave-in `carried` (see the module docs).
pub fn plan_floor(def: &DelveDef, floor: u32, seed: u64, carried: &Carried) -> FloorPlan {
    let floor_seed = mix_at(seed, u64::from(floor));
    let mut rng = SimRng::new(floor_seed);
    let (w, h) = def.size;
    let ground = def.tiles.floor;
    let mut tiles = Grid::filled(w, h, def.tiles.wall);
    let inside = TileRect {
        x: 1,
        y: 1,
        w: i32::from(w) - 2,
        h: i32::from(h) - 2,
    };
    let mut rooms = Vec::new();
    carve(inside, &mut rng, &mut tiles, ground, &mut rooms);
    for room in &rooms {
        let x = room.x + rng.range(0..room.w);
        let above = Pos::new(x, room.y - 1);
        // Only the room below is open next to it: it blocks no way.
        let open_beside = tiles
            .neighbors4(above)
            .filter(|&n| tiles.get(n) == Some(&ground))
            .count();
        if rng.chance(1, 2)
            && room.y > 1
            && open_beside == 1
            && tiles.get(above) == Some(&def.tiles.wall)
            && let Some(t) = tiles.get_mut(above)
        {
            *t = def.tiles.door;
        }
    }
    let anchor = rng.pick(&rooms).map_or(Pos::new(1, 1), centre);
    let steps = walk(&tiles, ground, anchor);
    let mut open: Vec<(u32, Pos)> = tiles
        .positions()
        .filter_map(|p| Some((steps.get(p).copied().flatten()?, p)))
        .collect();
    open.sort_by_key(|&(d, p)| (d, p.y, p.x));
    let party: Vec<Pos> = open.iter().take(def.party.1).map(|&(_, p)| p).collect();
    let mut taken: BTreeSet<Pos> = party.iter().copied().collect();
    let farthest = open.last().map_or(0, |&(d, _)| d);
    let hole = if def.is_last(floor) {
        None
    } else {
        let far: Vec<Pos> = free(&open, &taken, |d| d * 5 >= farthest * 3);
        let hole = rng.pick(&far).copied();
        taken.extend(hole);
        hole
    };
    let mut left_behind = Vec::new();
    for (who, distance) in &carried.players {
        if let Some(pos) = land(&open, &taken, &party, *distance, &mut rng) {
            taken.insert(pos);
            left_behind.push((who.clone(), pos));
        }
    }
    let mut followers = Vec::new();
    for distance in &carried.enemies {
        if let Some(pos) = land(&open, &taken, &party, *distance, &mut rng) {
            taken.insert(pos);
            followers.push(pos);
        }
    }
    let mut spots = free(&open, &taken, |d| d >= ENEMY_GAP);
    rng.shuffle(&mut spots);
    let mut enemies = Vec::new();
    for pos in spots.into_iter().take(def.enemies as usize) {
        if let Some(template) = rng.pick(&def.templates) {
            taken.insert(pos);
            enemies.push(PlannedEnemy {
                template: template.clone(),
                level: def.level,
                pos,
            });
        }
    }
    let mut spots = free(&open, &taken, |_| true);
    rng.shuffle(&mut spots);
    let chests = spots
        .into_iter()
        .take(def.chests as usize)
        .filter_map(|pos| Some((pos, rng.pick(&def.loot)?.clone())))
        .collect();
    FloorPlan {
        tiles,
        party,
        hole,
        enemies,
        chests,
        left_behind,
        followers,
        seed: mix64(floor_seed),
    }
}

/// The open tiles of `open` not `taken` whose steps pass `far`, in order.
fn free(open: &[(u32, Pos)], taken: &BTreeSet<Pos>, far: impl Fn(u32) -> bool) -> Vec<Pos> {
    open.iter()
        .filter(|&&(d, p)| far(d) && !taken.contains(&p))
        .map(|&(_, p)| p)
        .collect()
}

/// The free open tile whose distance to the nearest of `party` is closest
/// to `distance`, random among equals.
fn land(
    open: &[(u32, Pos)],
    taken: &BTreeSet<Pos>,
    party: &[Pos],
    distance: u32,
    rng: &mut SimRng,
) -> Option<Pos> {
    let mut spots = free(open, taken, |_| true);
    rng.shuffle(&mut spots);
    let from_party = |p: Pos| party.iter().map(|&q| Pos::manhattan(p, q)).min();
    spots
        .into_iter()
        .min_by_key(|&p| from_party(p).unwrap_or(0).abs_diff(distance))
}

/// The centre of `room`.
fn centre(room: &TileRect) -> Pos {
    Pos::new(room.x + room.w / 2, room.y + room.h / 2)
}

/// Carves `area` into rooms (see the module docs), adding them to `rooms`;
/// returns one of them, to join to the rest.
pub(super) fn carve(
    area: TileRect,
    rng: &mut SimRng,
    tiles: &mut Grid<TerrainId>,
    ground: TerrainId,
    rooms: &mut Vec<TileRect>,
) -> TileRect {
    let across = area.w >= area.h;
    let (len, min) = if across {
        (area.w, MIN_PART.0)
    } else {
        (area.h, MIN_PART.1)
    };
    if len < 2 * min {
        let room = room_in(area, rng);
        fill(tiles, room, ground);
        rooms.push(room);
        return room;
    }
    let cut = rng.range(min..len - min + 1);
    let (a, b) = if across {
        let left = TileRect { w: cut, ..area };
        (
            left,
            TileRect {
                x: area.x + cut,
                w: area.w - cut,
                ..area
            },
        )
    } else {
        let top = TileRect { h: cut, ..area };
        (
            top,
            TileRect {
                y: area.y + cut,
                h: area.h - cut,
                ..area
            },
        )
    };
    let a = carve(a, rng, tiles, ground, rooms);
    let b = carve(b, rng, tiles, ground, rooms);
    let (from, to) = (centre(&a), centre(&b));
    let corner = if rng.chance(1, 2) {
        Pos::new(to.x, from.y)
    } else {
        Pos::new(from.x, to.y)
    };
    for (p, q) in [(from, corner), (corner, to)] {
        let line = TileRect {
            x: p.x.min(q.x),
            y: p.y.min(q.y),
            w: (p.x - q.x).abs() + 1,
            h: (p.y - q.y).abs() + 1,
        };
        fill(tiles, line, ground);
    }
    if rng.chance(1, 2) { a } else { b }
}

/// A random room in `area`, a wall's width short of its right and bottom
/// edges, at least 2 × 2 where the area allows.
fn room_in(area: TileRect, rng: &mut SimRng) -> TileRect {
    let size = |len: i32, rng: &mut SimRng| {
        let most = (len - 1).max(1);
        rng.range(most.min(2)..most + 1)
    };
    let (w, h) = (size(area.w, rng), size(area.h, rng));
    TileRect {
        x: area.x + rng.range(0..(area.w - w).max(1)),
        y: area.y + rng.range(0..(area.h - h).max(1)),
        w,
        h,
    }
}

/// Sets every tile of `rect` to `ground`.
fn fill(tiles: &mut Grid<TerrainId>, rect: TileRect, ground: TerrainId) {
    for y in rect.y..rect.y + rect.h {
        for x in rect.x..rect.x + rect.w {
            if let Some(t) = tiles.get_mut(Pos::new(x, y)) {
                *t = ground;
            }
        }
    }
}

/// The steps from `from` to every `ground` tile it can walk to (4-way).
pub fn walk(tiles: &Grid<TerrainId>, ground: TerrainId, from: Pos) -> Grid<Option<u32>> {
    let mut steps = Grid::filled(tiles.width(), tiles.height(), None);
    if tiles.get(from) != Some(&ground) {
        return steps;
    }
    if let Some(s) = steps.get_mut(from) {
        *s = Some(0);
    }
    let mut queue = VecDeque::from([(from, 0)]);
    while let Some((at, d)) = queue.pop_front() {
        for next in tiles.neighbors4(at).collect::<Vec<_>>() {
            if tiles.get(next) == Some(&ground) && steps.get(next) == Some(&None) {
                if let Some(s) = steps.get_mut(next) {
                    *s = Some(d + 1);
                }
                queue.push_back((next, d + 1));
            }
        }
    }
    steps
}
