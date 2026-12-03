//! Delve files (`delves/*.ron`, ticket 1277, `docs/design/delves.md`):
//! each delve's rules, checked and attached to the world maps that place
//! it ([`WorldMapDef::delves`]), and a floor's battle, built while the game
//! runs from its plan ([`trpg_core::plan_floor`]) through the checks every
//! battle file gets (ADR-0104, ADR-0139).

use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use trpg_core::{
    BattleDef, BattleMap, Campaign, CharacterId, DelveDef, DelveTiles, Level, Loot, NodeKind,
    Objective, Pos, TileFeature, TileRect, Turn, UnitId,
};

use crate::audio::AudioManifest;
use crate::battle::{self, FloorParts};
use crate::character::CharacterTable;
use crate::error::ContentError;
use crate::map::MAX_MAP_SIZE;
use crate::ron_loader::parse_ron;
use crate::terrain::TerrainDisplayTable;
use crate::worldmap::{WORLDMAPS_DIR, WorldMapDef};
use crate::{Content, bundle};
use trpg_core::ItemTable;

/// Directory of delve files inside the asset bundle.
pub const DELVES_DIR: &str = "delves";
/// The floors' music when a delve names none (`audio.md`).
pub const DEFAULT_MUSIC: &str = "dungeon_tense";
/// The party sizes a delve may ask for (`delves.md`: 3 to 6).
pub const PARTY_SIZES: (usize, usize) = (3, 6);

/// A delve file as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDelve {
    floors: u32,
    party: (usize, usize),
    #[serde(default = "every_third")]
    way_out_every: u32,
    size: (u16, u16),
    level: Level,
    enemies: u32,
    templates: Vec<String>,
    chests: u32,
    loot: Vec<Loot>,
    count: Turn,
    rewinds: u8,
    /// Written bare: `last: "wyrm_lair"`.
    #[serde(default, deserialize_with = "battle::bare")]
    last: Option<String>,
    /// Written bare: `music: "dungeon_tense"`.
    #[serde(default, deserialize_with = "battle::bare")]
    music: Option<String>,
}

fn every_third() -> u32 {
    3
}

/// What a delve file is checked against.
#[derive(Clone, Copy)]
pub(crate) struct DelveRefs<'a> {
    /// Battles by id (a `last` floor).
    pub battles: &'a BTreeMap<String, BattleDef>,
    /// Generic templates.
    pub characters: &'a CharacterTable,
    /// Items (chest loot).
    pub items: &'a ItemTable,
    /// Music cues.
    pub audio: &'a AudioManifest,
    /// Terrain names.
    pub terrain: &'a TerrainDisplayTable,
}

/// Loads every delve file and attaches each to the world maps whose places
/// name it (with its level, for the place's marker). Reports every error,
/// and a place naming no delve.
pub(crate) fn load(
    maps: &mut BTreeMap<String, WorldMapDef>,
    refs: DelveRefs<'_>,
    errors: &mut Vec<ContentError>,
) {
    let loaded = bundle::load_each(DELVES_DIR, "ron", |file| {
        let raw: RawDelve = parse_ron(file.path, file.text).map_err(|e| vec![e])?;
        let mut problems = Vec::new();
        let def = build(file.stem, raw, refs, &mut |m| {
            problems.push(ContentError::new(file.path, m));
        });
        if problems.is_empty() {
            Ok(def)
        } else {
            Err(problems)
        }
    });
    let delves = match loaded {
        Ok(delves) => delves,
        Err(e) => return errors.extend(e),
    };
    for (id, map) in maps.iter_mut() {
        for node in &mut map.map.nodes {
            let NodeKind::Delve { delve } = &node.kind else {
                continue;
            };
            if let Some(def) = delves.get(delve) {
                node.level = Some(def.level);
                map.delves.insert(delve.clone(), def.clone());
            } else {
                let file = format!("{WORLDMAPS_DIR}/{id}.ron");
                let message = format!("place \"{}\": no delve \"{delve}\"", node.id);
                errors.push(ContentError::new(file, message));
            }
        }
    }
}

/// Builds delve `id` from `raw`, with every problem of it (`err`).
fn build(id: &str, raw: RawDelve, refs: DelveRefs<'_>, err: &mut dyn FnMut(String)) -> DelveDef {
    // `n.is_multiple_of(0)` holds only for 0, which the first test refuses.
    if raw.floors == 0 || !raw.floors.is_multiple_of(raw.way_out_every) {
        err("floors: a multiple of way_out_every (the last floor is a Way Out floor)".into());
    }
    let (least, most) = PARTY_SIZES;
    if !(least <= raw.party.0 && raw.party.0 <= raw.party.1 && raw.party.1 <= most) {
        err(format!("party: from {least} to {most}, smallest first"));
    }
    let side = 8..=MAX_MAP_SIZE;
    if !side.contains(&usize::from(raw.size.0)) || !side.contains(&usize::from(raw.size.1)) {
        err(format!("size: each side from 8 to {MAX_MAP_SIZE}"));
    }
    if raw.enemies == 0 || raw.count == 0 || raw.level == 0 {
        err("enemies, count and level: at least 1".into());
    }
    if raw.templates.is_empty() {
        err("templates: at least one".into());
    }
    for template in &raw.templates {
        if !refs.characters.generics.contains_key(template) {
            err(format!("templates: no generic template \"{template}\""));
        }
    }
    if raw.chests > 0 && raw.loot.is_empty() {
        err("loot: chests need loot".into());
    }
    for loot in &raw.loot {
        match loot {
            Loot::Gold(0) => err("loot: Gold(0)".into()),
            Loot::Item(item) if refs.items.get(item).is_none() => {
                err(format!("loot: no item \"{}\"", item.0));
            }
            _ => {}
        }
    }
    if let Some(last) = &raw.last {
        match refs.battles.get(last) {
            None => err(format!("last: no battle \"{last}\"")),
            Some(b) if b.player_slots.len() < raw.party.1 => {
                err(format!(
                    "last: \"{last}\" needs a slot for each of the party"
                ));
            }
            Some(_) => {}
        }
    }
    let music = raw.music.unwrap_or_else(|| DEFAULT_MUSIC.to_owned());
    if !refs.audio.music.contains_key(&music) {
        err(format!("music: no music cue \"{music}\""));
    }
    let mut terrain = |name: &str| {
        refs.terrain.id_of(name).unwrap_or_else(|| {
            err(format!("no terrain \"{name}\""));
            trpg_core::TerrainId(0)
        })
    };
    let tiles = DelveTiles {
        floor: terrain("floor"),
        wall: terrain("wall"),
        door: terrain("door"),
    };
    DelveDef {
        id: id.to_owned(),
        floors: raw.floors,
        party: raw.party,
        way_out_every: raw.way_out_every,
        size: raw.size,
        level: raw.level,
        enemies: raw.enemies,
        templates: raw.templates,
        chests: raw.chests,
        loot: raw.loot,
        count: raw.count,
        rewinds: raw.rewinds,
        last: raw.last,
        music,
        tiles,
    }
}

impl Content {
    /// Delve `id`, from the world map that places it.
    pub fn delve(&self, id: &str) -> Option<&DelveDef> {
        self.worldmaps.values().find_map(|m| m.delves.get(id))
    }
}

/// The battle of the floor `campaign`'s delve is on, dark (ticket 1278,
/// `delves.md`, *The dark*): its plan
/// ([`trpg_core::plan_floor`]) as an ordinary battle, the party on the
/// group's tiles and the units left behind where they landed, the enemies
/// that followed added as they were; or the delve's authored last battle,
/// the party in its slots in order (*Claude's starting rule*: nothing
/// follows into it).
pub fn floor_battle(
    content: &Content,
    campaign: &Campaign,
) -> Result<BattleDef, Vec<ContentError>> {
    let problem = |m: &str| vec![ContentError::new(DELVES_DIR, m)];
    let state = campaign.delve.as_ref().ok_or_else(|| problem("no delve"))?;
    let def = content
        .delve(&state.delve)
        .ok_or_else(|| problem("no such delve"))?;
    if def.is_last(state.floor)
        && let Some(last) = &def.last
    {
        let mut battle = content
            .battles
            .get(last)
            .cloned()
            .ok_or_else(|| problem("no last battle"))?;
        battle.player_slots.truncate(state.party.len());
        for (slot, who) in battle.player_slots.iter_mut().zip(&state.party) {
            slot.character = who.clone();
        }
        battle.preparations = false;
        battle.default_pack.clone_from(&state.pack);
        battle.map.dark = true;
        return Ok(battle);
    }
    let plan = trpg_core::plan_floor(def, state.floor, state.seed, &state.carried());
    let mut map = BattleMap::new(def.id.clone(), plan.tiles);
    for (pos, loot) in &plan.chests {
        map.features.insert(*pos, TileFeature::Chest(loot.clone()));
    }
    let mut players: Vec<(CharacterId, Pos)> =
        state.with_group().cloned().zip(plan.party).collect();
    players.extend(plan.left_behind);
    let objective = plan.hole.map_or(Objective::Rout { turn_limit: None }, |p| {
        Objective::WayDown {
            area: TileRect {
                x: p.x,
                y: p.y,
                w: 1,
                h: 1,
            },
            count: def.count,
        }
    });
    let enemies = plan.enemies.into_iter();
    let parts = FloorParts {
        id: format!("{}_floor_{}", def.id, state.floor),
        map,
        players,
        enemies: enemies.map(|e| (e.template, e.level, e.pos)).collect(),
        objective,
        pack: state.pack.clone(),
        music: def.music.clone(),
        seed: plan.seed,
    };
    let mut battle = battle::floor(parts, &content.battle_refs())?;
    let mut next = BattleDef::first_enemy_id(battle.player_slots.len())
        + u32::try_from(battle.enemies.len()).unwrap_or(u32::MAX);
    for ((unit, _), pos) in state.followers.iter().zip(plan.followers) {
        let mut unit = unit.clone();
        unit.id = UnitId(next);
        unit.pos = pos;
        unit.acted = false;
        next = next.saturating_add(1);
        battle.enemies.push(unit);
    }
    Ok(battle)
}

#[cfg(test)]
mod tests;
