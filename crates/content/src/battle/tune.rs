//! A battle file whose enemy list the autobalance changes (ticket 0509),
//! written back over the file's own text. Only the enemy list changes:
//! the rest of the file, comments too, stays as written. An enemy that
//! changes keeps its own text, only the changed fields rewritten; one
//! added is a copy of its original's text on its own line after it; one
//! removed takes the comment lines just above it with it.
use crate::prelude::*;

use alloc::sync::Arc;
use core::fmt::Write as _;
use core::ops::Range;

use shuyi_assets::ron_text;
use trpg_core::{BattleDef, ItemId, Level, LoadoutDef};

use super::{BattleRefs, RawEnemy, from_source};
use crate::error::ContentError;
use crate::ron_loader::parse_ron;

/// One enemy entry, as the file writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its generic template, if it is one.
    pub template: Option<String>,
    /// Its `level`, if the file gives one.
    pub level: Option<Level>,
    /// Its tile.
    pub pos: (i32, i32),
    /// Its `loadout`, if the file gives one.
    pub loadout: Option<LoadoutDef>,
    /// A generic enemy the story doesn't name: a template with no `id`,
    /// no `name`, not a boss and not a green unit.
    pub unnamed: bool,
}

/// One enemy of the changed list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Foe {
    /// The entry it is, or is a copy of: its index in the file's list.
    pub entry: usize,
    /// Added: a copy of the entry.
    pub copy: bool,
    /// Its generic template.
    pub template: Option<String>,
    /// Its level, `None` for its template's.
    pub level: Option<Level>,
    /// Its tile.
    pub pos: (i32, i32),
    /// Its loadout, `None` for its template's.
    pub loadout: Option<LoadoutDef>,
}

/// A battle file, its enemy list changed by [`foes`](Self::foes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleText {
    file: Arc<File>,
    /// The enemy list, in order: as authored, [`BattleText::parse`] gives
    /// one per entry.
    pub foes: Vec<Foe>,
}

/// What [`BattleText`] keeps of the file as authored.
#[derive(Debug, PartialEq, Eq)]
struct File {
    /// Its human-facing name.
    path: String,
    /// The battle's id (the file stem).
    stem: String,
    source: String,
    /// Each enemy entry's text, `(` to `)`.
    spans: Vec<Range<usize>>,
    entries: Vec<Entry>,
}

impl BattleText {
    /// Battle file `source` (named `path`, for battle `stem`), with its
    /// enemy list as authored.
    pub fn parse(path: &str, stem: &str, source: &str) -> Result<Self, ContentError> {
        let root = ron_text::parse(source).map_err(|e| {
            let (line, column) = e.line_column();
            let at = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            ContentError::new(path, e.message()).at(at(line), Some(at(column)))
        })?;
        let spans: Vec<Range<usize>> = root.at(&["enemies"]).map_or_else(Vec::new, |list| {
            list.items().iter().map(ron_text::Item::span).collect()
        });
        let entries = spans
            .iter()
            .map(|span| parse_ron::<RawEnemy>(path, &source[span.clone()]).map(|e| entry(&e)))
            .collect::<Result<Vec<_>, _>>()?;
        let foes = entries
            .iter()
            .enumerate()
            .map(|(i, e)| Foe {
                entry: i,
                copy: false,
                template: e.template.clone(),
                level: e.level,
                pos: e.pos,
                loadout: e.loadout.clone(),
            })
            .collect();
        let file = File {
            path: path.to_owned(),
            stem: stem.to_owned(),
            source: source.to_owned(),
            spans,
            entries,
        };
        Ok(Self {
            file: Arc::new(file),
            foes,
        })
    }

    /// The file's enemy entries as authored.
    pub fn entries(&self) -> &[Entry] {
        &self.file.entries
    }

    /// The battle as the content check loads it.
    pub fn load(&self, refs: &BattleRefs<'_>) -> Result<BattleDef, Vec<ContentError>> {
        from_source(&self.file.path, &self.file.stem, &self.text(), refs)
    }

    /// The file's text with the changed enemy list.
    pub fn text(&self) -> String {
        let File { source, spans, .. } = &*self.file;
        let (Some(first), Some(last)) = (spans.first(), spans.last()) else {
            return source.clone();
        };
        let mut out = source[..first.start].to_owned();
        for (k, foe) in self.foes.iter().enumerate() {
            if k > 0 {
                match foe.entry {
                    e if !foe.copy && e > 0 => out += &source[spans[e - 1].end..spans[e].start],
                    e => {
                        out += ",\n";
                        out += &ron_text::indent_at(source, spans[e].start);
                    }
                }
            }
            out += &self.foe_text(foe);
        }
        let tail = &source[last.end..];
        out += if self.foes.is_empty() {
            tail.trim_start_matches(',')
        } else {
            tail
        };
        out
    }

    /// `foe`'s entry text: its entry's, the fields it changed rewritten.
    fn foe_text(&self, foe: &Foe) -> String {
        let File { source, spans, .. } = &*self.file;
        let authored = &self.file.entries[foe.entry];
        let mut text = source[spans[foe.entry].clone()].to_owned();
        if foe.template != authored.template
            && let Some(t) = &foe.template
        {
            text = set_field(text, "template", &format!("\"{t}\""));
        }
        if foe.level != authored.level
            && let Some(level) = foe.level
        {
            text = set_field(text, "level", &format!("Some({level})"));
        }
        if foe.pos != authored.pos {
            text = set_field(text, "pos", &format!("({}, {})", foe.pos.0, foe.pos.1));
        }
        if foe.loadout != authored.loadout
            && let Some(loadout) = &foe.loadout
        {
            text = set_field(text, "loadout", &format!("Some({})", loadout_text(loadout)));
        }
        text
    }
}

/// Entry `text` with field `key` set to `value`. The entry read as a
/// struct and every value given is one RON value, so the edit can't fail;
/// if it did, the text would stay as it is.
fn set_field(text: String, key: &str, value: &str) -> String {
    ron_text::set_field(&text, &[], key, value).unwrap_or(text)
}

fn entry(e: &RawEnemy) -> Entry {
    Entry {
        template: e.template.clone(),
        level: e.level,
        pos: e.pos,
        loadout: e.loadout.clone(),
        unnamed: e.template.is_some()
            && e.id.is_none()
            && e.name.is_none()
            && !e.boss
            && e.faction == trpg_core::Faction::Enemy,
    }
}

/// `(weapons: ["a"], armour: Some("b"))`, as a battle file writes a loadout.
fn loadout_text(loadout: &LoadoutDef) -> String {
    let quoted = |id: &ItemId| format!("\"{}\"", id.0);
    let weapons: Vec<String> = loadout.weapons.iter().map(quoted).collect();
    let mut text = format!("(weapons: [{}]", weapons.join(", "));
    for (key, item) in [
        ("armour", &loadout.armour),
        ("accessory", &loadout.accessory),
    ] {
        if let Some(item) = item {
            let _ = write!(text, ", {key}: Some({})", quoted(item));
        }
    }
    text + ")"
}

#[cfg(test)]
mod tests;
