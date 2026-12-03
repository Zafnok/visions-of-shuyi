//! `cargo xtask act1-coverage` (ticket 0877): a table of what each Act 1
//! chapter still lacks, read from the loaded content, the bought art in
//! `assets-private/game/` and the voice folder when they are checked out.
//! A report, never a gate: it exits 0 whatever it finds.
//!
//! The default output is counts only, so it can be pasted into a public
//! ticket or page; `--list` adds the ids behind each count. A gap a
//! decision defers is printed `deferred (<id>)` from [`DEFERRED`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use trpg_content::bundle;
use trpg_content::map::DEFAULT_TILES;
use trpg_content::{ChapterDef, Content, Scene, Step};
use trpg_core::lead::{LEAD_ID, PORTRAIT_FEMALE, PORTRAIT_MALE};
use trpg_core::worldmap::{NodeCondition, NodeKind, WorldMap};
use trpg_core::{BattleDef, BattleMusic, Loot, TileFeature};

use crate::voice;

pub const USAGE: &str = "usage: cargo xtask act1-coverage [--list]\n\n\
a table of what each Act 1 chapter (Ch1-Ch8) still lacks, and the systems whose\n\
data table is empty. Each cell is ok, n/m, missing or deferred (<ticket>)\n\
(crates/tools/src/act1_coverage/deferred.ron). A report: it always exits 0.\n  \
--list    also print the ids behind each count (not for a public page)";

/// The chapters of Act 1.
pub const CHAPTERS: std::ops::RangeInclusive<u32> = 1..=8;
/// The act's world map.
const WORLD_MAP: &str = "act1";
/// The hand-kept deferrals.
pub const DEFERRED: &str = include_str!("act1_coverage/deferred.ron");
/// The bought art.
const ART: &str = "assets-private/game";
/// The voice folder of the source language.
const VOICE: &str = "assets-private/voice/en";

/// The table's columns, in order.
pub const COLUMNS: [&str; 11] = [
    "battle",
    "map",
    "script",
    "faces",
    "battle art",
    "map art",
    "voice",
    "backdrop",
    "music",
    "seals",
    "supports",
];

/// One cell of the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    Ok,
    Part(usize, usize),
    Missing,
    Deferred(String),
    /// The column's files aren't checked out: what is missing.
    Skipped(&'static str),
}

impl Cell {
    /// `n` of `m`: `ok` when all, `missing` when none.
    fn count(n: usize, m: usize) -> Self {
        match (n, m) {
            (_, 0) | (0, _) => Self::Missing,
            (n, m) if n >= m => Self::Ok,
            (n, m) => Self::Part(n, m),
        }
    }

    fn of(ok: bool) -> Self {
        if ok { Self::Ok } else { Self::Missing }
    }

    fn says(&self) -> String {
        match self {
            Self::Ok => "ok".to_owned(),
            Self::Part(n, m) => format!("{n}/{m}"),
            Self::Missing => "missing".to_owned(),
            Self::Deferred(by) => format!("deferred ({by})"),
            Self::Skipped(what) => what.to_string(),
        }
    }
}

/// A unit placed in a battle: its character, if named, and its class.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Placed {
    pub character: Option<String>,
    pub class: String,
}

impl Placed {
    /// The ids a picture of it may be filed under: the character's (the
    /// lead's gendered ones too), then the class's.
    fn ids(&self) -> Vec<&str> {
        let mut ids = Vec::new();
        if let Some(c) = &self.character {
            if c == LEAD_ID {
                ids.extend([PORTRAIT_MALE, PORTRAIT_FEMALE]);
            }
            ids.push(c.as_str());
        }
        ids.push(&self.class);
        ids
    }

    /// What `--list` names it by: its character and class, or its class.
    fn name(&self) -> String {
        match &self.character {
            Some(c) => format!("{c} ({})", self.class),
            None => self.class.clone(),
        }
    }
}

/// What the content says of one chapter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chapter {
    pub number: u32,
    /// Its chapter file names a battle that exists.
    pub battle: bool,
    /// Its `.dlg` file exists.
    pub script: bool,
    /// Every scene it plays: its own, its battles' triggers', its
    /// world-map places'.
    pub scenes: BTreeSet<String>,
    /// The speakers its scenes place on screen.
    pub speakers: BTreeSet<String>,
    /// The units placed in its battles, one per placement.
    pub units: Vec<Placed>,
    /// Each battle's map: its battle id and its tiles look.
    pub looks: Vec<(String, String)>,
    /// Each battle and whether its music exists.
    pub music: Vec<(String, bool)>,
    /// The seals its shops, chests and rewards give.
    pub seals: BTreeSet<String>,
    /// Who is in the army by the chapter's end.
    pub army: BTreeSet<String>,
}

/// The bought art's ids, read from `assets-private/game/`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Art {
    /// Portrait sets, by character id.
    pub portraits: BTreeSet<String>,
    /// Battle pictures, by character or class id.
    pub battlers: BTreeSet<String>,
    /// Tileset units, by character or class id (not its fallback).
    pub units: BTreeSet<String>,
    /// The tiles looks and terrains with a backdrop of their own.
    pub backdrops: BTreeSet<String>,
}

/// How a chapter's lines stand in the voice folder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineCounts {
    pub voiced: usize,
    pub stale: usize,
    pub missing: usize,
}

/// A deferral of `deferred.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deferral {
    pub chapters: (u32, u32),
    pub column: String,
    pub by: String,
}

/// Parses `deferred.ron`, refusing a column the table hasn't.
pub fn deferrals(source: &str) -> Result<Vec<Deferral>, String> {
    let list: Vec<Deferral> =
        ron::from_str(source).map_err(|e| format!("act1_coverage/deferred.ron: {e}"))?;
    for d in &list {
        if !COLUMNS.contains(&d.column.as_str()) {
            return Err(format!(
                "act1_coverage/deferred.ron: no column \"{}\"",
                d.column
            ));
        }
    }
    Ok(list)
}

/// `cell` of chapter `number`'s `column`, deferred if an entry covers it
/// and it isn't `ok` or skipped.
pub fn merge(cell: Cell, number: u32, column: &str, deferred: &[Deferral]) -> Cell {
    if matches!(cell, Cell::Ok | Cell::Skipped(_)) {
        return cell;
    }
    let by = deferred
        .iter()
        .find(|d| d.column == column && (d.chapters.0..=d.chapters.1).contains(&number));
    by.map_or(cell, |d| Cell::Deferred(d.by.clone()))
}

/// What the cells are made from besides the chapter.
pub struct Inputs<'a> {
    pub art: Option<&'a Art>,
    /// Each chapter's lines, by number; `None` without a voice checkout.
    pub voice: Option<&'a BTreeMap<u32, LineCounts>>,
    /// The support pairs.
    pub pairs: &'a [(String, String)],
    /// How many seals the items table defines.
    pub seals: usize,
}

/// The row of `chapter`, column by column, before the deferrals.
pub fn row(chapter: &Chapter, inputs: &Inputs<'_>) -> Vec<Cell> {
    const NO_ART: Cell = Cell::Skipped("no art checkout");
    let units = |has: &dyn Fn(&str) -> bool| {
        let drawn = chapter
            .units
            .iter()
            .filter(|u| u.ids().into_iter().any(has));
        Cell::count(drawn.count(), chapter.units.len())
    };
    let art = |cell: &dyn Fn(&Art) -> Cell| inputs.art.map_or(NO_ART, cell);
    let faces = art(&|a| {
        let has = chapter.speakers.iter().filter(|s| has_face(a, s));
        Cell::count(has.count(), chapter.speakers.len())
    });
    let voice = inputs
        .voice
        .map_or(Cell::Skipped("no voice checkout"), |v| {
            let lines = v.get(&chapter.number).copied().unwrap_or_default();
            let all = lines.voiced + lines.stale + lines.missing;
            Cell::count(lines.voiced, all)
        });
    let backdrop = art(&|a| {
        let own = chapter.looks.iter().filter(|(_, t)| has_backdrop(a, t));
        Cell::count(own.count(), chapter.looks.len())
    });
    let music = chapter.music.iter().filter(|(_, ok)| *ok).count();
    let pairs = inputs.pairs.iter().filter(|p| joined(chapter, p)).count();
    vec![
        Cell::of(chapter.battle),
        Cell::of(chapter.battle),
        Cell::of(chapter.script),
        faces,
        art(&|a| units(&|id| a.battlers.contains(id))),
        art(&|a| units(&|id| a.units.contains(id))),
        voice,
        backdrop,
        Cell::count(music, chapter.music.len()),
        Cell::count(chapter.seals.len(), inputs.seals),
        Cell::count(pairs, inputs.pairs.len()),
    ]
}

fn has_face(art: &Art, speaker: &str) -> bool {
    let lead = speaker == LEAD_ID
        && (art.portraits.contains(PORTRAIT_MALE) || art.portraits.contains(PORTRAIT_FEMALE));
    lead || art.portraits.contains(speaker)
}

/// Whether a map of tiles look `tiles` has a backdrop of its own: the
/// default backdrop is the outdoor one, drawn for the default look.
fn has_backdrop(art: &Art, tiles: &str) -> bool {
    tiles == DEFAULT_TILES || art.backdrops.contains(tiles)
}

fn joined(chapter: &Chapter, (a, b): &(String, String)) -> bool {
    chapter.army.contains(a) && chapter.army.contains(b)
}

/// The table: a header, one row a chapter.
pub fn table(chapters: &[Chapter], inputs: &Inputs<'_>, deferred: &[Deferral]) -> String {
    let mut rows = vec![
        std::iter::once("chapter".to_owned())
            .chain(COLUMNS.iter().map(|c| (*c).to_owned()))
            .collect::<Vec<_>>(),
    ];
    for chapter in chapters {
        let cells = row(chapter, inputs).into_iter().zip(COLUMNS);
        let cells = cells.map(|(cell, column)| merge(cell, chapter.number, column, deferred));
        rows.push(
            std::iter::once(format!("Ch{}", chapter.number))
                .chain(cells.map(|c| c.says()))
                .collect(),
        );
    }
    let widths: Vec<usize> = (0..rows[0].len())
        .map(|i| rows.iter().map(|r| r[i].len()).max().unwrap_or(0))
        .collect();
    let mut out = String::new();
    for row in &rows {
        let cells: Vec<String> = row
            .iter()
            .zip(&widths)
            .map(|(c, w)| format!("{c:<w$}"))
            .collect();
        let _ = writeln!(out, "{}", cells.join("  ").trim_end());
    }
    out
}

/// The **Systems with no data** section: one warning a shipped system
/// whose data table is empty.
pub fn empty_systems(content: &Content) -> String {
    let tables = [
        (
            "supports",
            "data/supports.ron pairs",
            content.supports.pairs().count(),
        ),
        ("camp", "data/camp.ron events", content.camp.len()),
        ("cinematics", "cinematics/", content.cinematics.len()),
        ("openings", "openings/", content.openings.len()),
        ("world maps", "worldmaps/", content.worldmaps.len()),
    ];
    empty_tables(&tables)
}

/// The section for `tables`: each a system, its table and how many
/// entries it has.
pub fn empty_tables(tables: &[(&str, &str, usize)]) -> String {
    let mut out = "Systems with no data:\n".to_owned();
    let empty: Vec<_> = tables.iter().filter(|(_, _, n)| *n == 0).collect();
    if empty.is_empty() {
        out.push_str("  (none)\n");
    }
    for (system, table, _) in empty {
        let _ = writeln!(out, "  warning: {system}: {table} is empty");
    }
    out
}

/// `--list`: the ids behind each count that isn't whole.
pub fn list(chapters: &[Chapter], inputs: &Inputs<'_>) -> String {
    let mut out = String::new();
    for chapter in chapters {
        let mut lines = Vec::new();
        let mut name = |what: &str, ids: BTreeSet<String>| {
            if !ids.is_empty() {
                let ids: Vec<String> = ids.into_iter().collect();
                lines.push(format!("  {what}: {}", ids.join(", ")));
            }
        };
        if let Some(art) = inputs.art {
            let lacking = |has: &dyn Fn(&str) -> bool| {
                let units = chapter.units.iter();
                let lacking = units.filter(|u| !u.ids().into_iter().any(has));
                lacking.map(Placed::name).collect()
            };
            let faceless = chapter.speakers.iter().filter(|s| !has_face(art, s));
            name("speakers without faces", faceless.cloned().collect());
            name(
                "units without battle art",
                lacking(&|id| art.battlers.contains(id)),
            );
            name(
                "units without map art",
                lacking(&|id| art.units.contains(id)),
            );
            let plain = chapter.looks.iter().filter(|(_, t)| !has_backdrop(art, t));
            name(
                "battles without their own backdrop",
                plain.map(|(b, _)| b.clone()).collect(),
            );
        }
        let silent = chapter.music.iter().filter(|(_, ok)| !*ok);
        name(
            "battles without music",
            silent.map(|(b, _)| b.clone()).collect(),
        );
        name("seals given", chapter.seals.clone());
        let pairs = inputs.pairs.iter().filter(|p| joined(chapter, p));
        name(
            "support pairs",
            pairs.map(|(a, b)| format!("{a}+{b}")).collect(),
        );
        if let Some(v) = inputs.voice.and_then(|v| v.get(&chapter.number))
            && v.stale + v.missing > 0
        {
            lines.push(format!(
                "  voice: {} voiced, {} stale, {} missing",
                v.voiced, v.stale, v.missing
            ));
        }
        if !lines.is_empty() {
            let _ = writeln!(out, "Ch{}\n{}", chapter.number, lines.join("\n"));
        }
    }
    out
}

/// The speakers `scene` places on screen (`@left`/`@right`), in or out of
/// its choices and `@if` blocks.
pub fn placed(scene: &Scene) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    walk(&scene.steps, &mut found);
    found
}

fn walk(steps: &[Step], found: &mut BTreeSet<String>) {
    for step in steps {
        match step {
            Step::Place { character, .. } => {
                found.insert(character.0.clone());
            }
            Step::Choice { options } => {
                for option in options {
                    walk(&option.steps, found);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                walk(then, found);
                walk(otherwise, found);
            }
            _ => {}
        }
    }
}

/// A chapter's number from its id (`ch06` is 6), for a chapter a world
/// map names that has no file yet.
fn number_of(content: &Content, chapter: &str) -> Option<u32> {
    let own = content.chapters.get(chapter).and_then(|c| c.number);
    own.or_else(|| chapter.strip_prefix("ch")?.parse().ok())
}

/// The chapter each place of `map` opens in: a story battle's chapter's;
/// otherwise the latest of what its conditions wait for (a cleared story
/// battle opens it in the chapter after, a cleared place in that place's,
/// the chapters it names in their first), else the map's first chapter.
pub fn node_chapters(
    map: &WorldMap,
    number: &dyn Fn(&str) -> Option<u32>,
    first: u32,
) -> BTreeMap<String, u32> {
    fn of(
        id: &str,
        map: &WorldMap,
        number: &dyn Fn(&str) -> Option<u32>,
        first: u32,
        seen: &mut BTreeMap<String, Option<u32>>,
    ) -> u32 {
        match seen.get(id) {
            Some(Some(known)) => return *known,
            Some(None) => return first, // a loop: the map refuses one
            None => {}
        }
        seen.insert(id.to_owned(), None);
        let Some(node) = map.nodes.iter().find(|n| n.id == id) else {
            return first;
        };
        let found = if let NodeKind::StoryBattle(chapter) = &node.kind {
            number(chapter).unwrap_or(first)
        } else {
            let waits = node.opens_when.iter().filter_map(|c| match c {
                NodeCondition::Cleared(place) => Some(cleared(place, map, number, first, seen)),
                NodeCondition::Chapter(chapters) => chapters.iter().filter_map(|c| number(c)).min(),
                _ => None,
            });
            waits.collect::<Vec<_>>().into_iter().max().unwrap_or(first)
        };
        seen.insert(id.to_owned(), Some(found));
        found
    }
    fn cleared(
        place: &str,
        map: &WorldMap,
        number: &dyn Fn(&str) -> Option<u32>,
        first: u32,
        seen: &mut BTreeMap<String, Option<u32>>,
    ) -> u32 {
        let story = map
            .nodes
            .iter()
            .find(|n| n.id == place)
            .and_then(|n| match &n.kind {
                NodeKind::StoryBattle(c) => number(c),
                _ => None,
            });
        story.map_or_else(|| of(place, map, number, first, seen), |n| n + 1)
    }
    let mut seen = BTreeMap::new();
    map.nodes
        .iter()
        .map(|n| (n.id.clone(), of(&n.id, map, number, first, &mut seen)))
        .collect()
}

/// The battle and scenes of a world-map place that is a side quest or a
/// fixed skirmish.
fn node_battle(kind: &NodeKind) -> Option<&trpg_core::worldmap::SideQuest> {
    match kind {
        NodeKind::SideQuest(quest) => Some(quest),
        NodeKind::FixedSkirmish { battle, .. } => Some(battle),
        _ => None,
    }
}

/// Every chapter of Act 1 as the content has it.
pub fn chapters(content: &Content, script: &dyn Fn(u32) -> bool) -> Vec<Chapter> {
    let number = |c: &str| number_of(content, c);
    let map = content.worldmaps.get(WORLD_MAP).map(|m| &m.map);
    let first = first_on_map(content.chapters.values(), WORLD_MAP);
    let at = map.map_or_else(BTreeMap::new, |m| node_chapters(m, &number, first));
    let by_number: BTreeMap<u32, &ChapterDef> = content
        .chapters
        .values()
        .filter_map(|c| Some((c.number?, c)))
        .collect();
    let story = trpg_bots::story_chapters(content);
    CHAPTERS
        .map(|n| {
            let def = by_number.get(&n).copied();
            let nodes: Vec<_> = map
                .iter()
                .flat_map(|m| &m.nodes)
                .filter(|node| at.get(&node.id) == Some(&n))
                .collect();
            let mut chapter = Chapter {
                number: n,
                battle: def.is_some_and(|d| content.battles.contains_key(&d.battle)),
                script: script(n),
                ..Chapter::default()
            };
            let mut battles: Vec<&BattleDef> = Vec::new();
            if let Some(def) = def {
                chapter.scenes.extend(def.scenes().cloned());
                battles.extend(content.battles.get(&def.battle));
            }
            for node in &nodes {
                if let Some(quest) = node_battle(&node.kind) {
                    let scenes = quest.intro_scenes.iter().chain(&quest.victory_scenes);
                    chapter.scenes.extend(scenes.cloned());
                    battles.extend(content.battles.get(&quest.battle));
                }
                if let NodeKind::Town { shops, later, .. } = &node.kind {
                    let stock = shops.iter().flat_map(|s| &s.stock);
                    let stock = stock.chain(later.iter().flat_map(|l| &l.stock));
                    chapter.seals.extend(seals(content, stock));
                }
            }
            chapter
                .seals
                .extend(seals(content, &content.basic_shop.shop(n).stock));
            for battle in &battles {
                add_battle(&mut chapter, content, battle);
            }
            for scene in chapter
                .scenes
                .iter()
                .filter_map(|s| content.dialogue.get(s))
            {
                chapter.speakers.extend(placed(scene));
            }
            chapter.army = army(content, &story, n, &chapter.scenes);
            chapter
        })
        .collect()
}

/// Adds `battle`'s units, map, music, rewards and trigger scenes.
fn add_battle(chapter: &mut Chapter, content: &Content, battle: &BattleDef) {
    let class_of = |c: &trpg_core::CharacterId| {
        let def = content.characters.characters.get(c);
        def.map_or_else(String::new, |d| d.class.0.clone())
    };
    let slots = battle.player_slots.iter().map(|s| Placed {
        character: Some(s.character.0.clone()),
        class: class_of(&s.character),
    });
    let others = battle
        .enemies
        .iter()
        .chain(battle.reinforcements.iter().map(|r| &r.unit))
        .map(|u| Placed {
            character: u.character.as_ref().map(|c| c.0.clone()),
            class: u.class.0.clone(),
        });
    chapter.units.extend(slots.chain(others));
    let look = content.map_look(&battle.map);
    chapter.looks.push((battle.id.clone(), look.tiles));
    let audio = &content.audio;
    let music = match &battle.music {
        BattleMusic::Cue(cue) => audio.music.contains_key(cue),
        BattleMusic::Pool(pool) => audio.pools.contains_key(pool),
    };
    chapter.music.push((battle.id.clone(), music));
    let given = given(battle.map.features.values(), &battle.clear_items);
    chapter.seals.extend(seals(content, given));
    chapter
        .scenes
        .extend(battle.triggers.iter().map(|t| t.scene.clone()));
}

/// The items a battle gives: its chests', its map shops' and its clear
/// rewards.
pub fn given<'a>(
    features: impl Iterator<Item = &'a TileFeature>,
    clear: &'a [trpg_core::ItemId],
) -> Vec<&'a trpg_core::ItemId> {
    let mut out = Vec::new();
    for feature in features {
        match feature {
            TileFeature::Chest(Loot::Item(item)) => out.push(item),
            TileFeature::Shop(shop) => out.extend(&shop.stock),
            TileFeature::Chest(_) => {}
        }
    }
    out.extend(clear);
    out
}

/// The seals among `items`.
fn seals<'a>(
    content: &Content,
    items: impl IntoIterator<Item = &'a trpg_core::ItemId>,
) -> BTreeSet<String> {
    let seals = items
        .into_iter()
        .filter(|i| content.items.seal(i).is_some());
    seals.map(|i| i.0.clone()).collect()
}

/// The story's chapter after chapter `n`, if it has one.
pub fn next_chapter<'a>(story: &[&'a ChapterDef], n: u32) -> Option<&'a ChapterDef> {
    story.iter().copied().find(|c| c.number == Some(n + 1))
}

/// The first chapter played on world map `map`, by number (1 if none).
pub fn first_on_map<'a>(chapters: impl IntoIterator<Item = &'a ChapterDef>, map: &str) -> u32 {
    let on_map = chapters
        .into_iter()
        .filter(|c| c.world_map.as_deref() == Some(map));
    on_map.filter_map(|c| c.number).min().unwrap_or(1)
}

/// Who is in the army by the end of chapter `n`: the story's roster when
/// the next chapter begins (the whole story's when there is none), and
/// whoever `scenes` (its world-map places' too) recruit.
fn army(
    content: &Content,
    story: &[&ChapterDef],
    n: u32,
    scenes: &BTreeSet<String>,
) -> BTreeSet<String> {
    let roster = trpg_bots::roster_by(content, next_chapter(story, n).map_or("", |c| &c.id));
    let joins = scenes
        .iter()
        .filter_map(|s| content.dialogue.get(s))
        .flat_map(trpg_content::joins);
    roster.into_iter().chain(joins).map(|c| c.0).collect()
}

/// The bought art's ids in `game` (`assets-private/game/`), or `None`
/// when it isn't checked out.
pub fn art(game: &Path) -> Result<Option<Art>, String> {
    #[derive(Deserialize)]
    struct Tileset {
        units: Units,
    }
    #[derive(Deserialize)]
    struct Units {
        #[serde(default)]
        characters: BTreeMap<String, ron::Value>,
        #[serde(default)]
        classes: BTreeMap<String, ron::Value>,
    }
    #[derive(Deserialize)]
    struct Backdrops {
        #[serde(default)]
        terrain: BTreeMap<String, ron::Value>,
    }
    if !game.is_dir() {
        return Ok(None);
    }
    let read = |path: PathBuf| {
        fs::read_to_string(&path).map_err(|e| format!("reading {}: {e}", path.display()))
    };
    let Tileset { units } = ron::from_str(&read(game.join("tilesets/tiny_tales.ron"))?)
        .map_err(|e| format!("tilesets/tiny_tales.ron: {e}"))?;
    let backdrops: Backdrops = ron::from_str(&read(game.join("battlebacks/battlebacks.ron"))?)
        .map_err(|e| format!("battlebacks/battlebacks.ron: {e}"))?;
    Ok(Some(Art {
        portraits: stems(&game.join("portraits"))?,
        battlers: stems(&game.join("battlers"))?,
        units: units
            .characters
            .into_keys()
            .chain(units.classes.into_keys())
            .collect(),
        backdrops: backdrops.terrain.into_keys().collect(),
    }))
}

/// The stems of the `.ron` files in `dir`.
pub fn stems(dir: &Path) -> Result<BTreeSet<String>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("reading {}: {e}", dir.display()))?;
    Ok(entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "ron"))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_owned()))
        .collect())
}

/// Each chapter's lines in the voice folder, as `voice status` plans them.
pub fn voiced(
    root: &Path,
    content: &Content,
    chapters: &[Chapter],
) -> Result<Option<BTreeMap<u32, LineCounts>>, String> {
    let dir = root.join(VOICE);
    if !dir.is_dir() {
        return Ok(None);
    }
    let scripts = voice::Scripts::new(content, voice::story_scenes(root)?);
    let folder = voice::Folder {
        dir,
        refs: root.join(voice::REFS_DIR),
    };
    let tools = voice::Tools::lab(Path::new(""), Path::new(""), "en");
    let states = voice::line_states(&voice::plan(&folder, &scripts, &tools)?);
    Ok(Some(count_lines(&states, chapters)))
}

/// Each chapter's lines among `states` (a scene id and how it stands).
pub fn count_lines(
    states: &[(String, voice::LineState)],
    chapters: &[Chapter],
) -> BTreeMap<u32, LineCounts> {
    let mut out = BTreeMap::new();
    for chapter in chapters {
        let mut counts = LineCounts::default();
        let mine = states
            .iter()
            .filter(|(scene, _)| chapter.scenes.contains(scene));
        for (_, state) in mine {
            match state {
                voice::LineState::Voiced => counts.voiced += 1,
                voice::LineState::Stale => counts.stale += 1,
                voice::LineState::Missing => counts.missing += 1,
            }
        }
        out.insert(chapter.number, counts);
    }
    out
}

/// The report.
pub fn report(root: &Path, content: &Content, with_list: bool) -> Result<String, String> {
    let deferred = deferrals(DEFERRED)?;
    let chapters = chapters(content, &|n| {
        let path = format!("dialogue/ch{n:02}.dlg");
        bundle::story_only(|| bundle::file(&path).is_some())
    });
    let art = art(&root.join(ART))?;
    let voice = voiced(root, content, &chapters)?;
    let pairs: Vec<(String, String)> = content
        .supports
        .pairs()
        .map(|p| {
            let [a, b] = p.pair.members();
            (a.0.clone(), b.0.clone())
        })
        .collect();
    let seals = content
        .items
        .items
        .keys()
        .filter(|i| content.items.seal(i).is_some())
        .count();
    let inputs = Inputs {
        art: art.as_ref(),
        voice: voice.as_ref(),
        pairs: &pairs,
        seals,
    };
    let mut out = table(&chapters, &inputs, &deferred);
    let mut skipped = Vec::new();
    if art.is_none() {
        skipped.push(format!("faces, battle art, map art, backdrop (no {ART}/)"));
    }
    if voice.is_none() {
        skipped.push(format!("voice (no {VOICE}/)"));
    }
    if !skipped.is_empty() {
        let _ = writeln!(out, "\nskipped: {}", skipped.join("; "));
    }
    let _ = write!(out, "\n{}", empty_systems(content));
    if with_list {
        let _ = write!(out, "\n{}", list(&chapters, &inputs));
    }
    Ok(out)
}

/// The game's content without the test files a debug build embeds
/// (ADR-0057): the test chapter, its supports and camp events.
pub fn load() -> Result<Content, String> {
    bundle::story_only(trpg_content::load_embedded).map_err(|e| e.to_string())
}

/// `act1-coverage [--list]`: prints the report and exits 0, whatever it
/// finds (2 for wrong arguments).
pub fn command(root: &Path, args: &[String]) -> u8 {
    let with_list = match args {
        [] => false,
        [flag] if flag == "--list" => true,
        [flag] if flag == "--help" => {
            println!("{USAGE}");
            return 0;
        }
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    let content = match load() {
        Ok(content) => content,
        Err(e) => {
            eprintln!("act1-coverage: the content doesn't load: {e}");
            return 0;
        }
    };
    match report(root, &content, with_list) {
        Ok(out) => print!("{out}"),
        Err(e) => eprintln!("act1-coverage: {e}"),
    }
    0
}

#[cfg(test)]
mod tests;
