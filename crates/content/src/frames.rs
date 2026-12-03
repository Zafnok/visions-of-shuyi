//! The windows' picture frames (`assets/ui/frames.ron`, ticket 1380;
//! `docs/design/look-and-feel.md`, *Windows (the picture look)*): each
//! frame the skins ask for by name, with its picture in the bought art's
//! `ui/` folder, where its corners end, the colour its inside is filled
//! with and how far it reaches past its window; and the plates a title
//! sits on. Format: `assets/ui/README.md`.
//!
//! Ticket 1382 adds the menus' cursor (the focused row's bar and the
//! hand), the HP gauge and the icons before a weapon's or an item's name
//! ([`icons`], `assets/ui/icons.ron`).
//!
//! The pictures are bought art (ADR-0040): a build without them has no
//! frames here, and its windows keep their glyph lines.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use shuyi_assets::image::{ImageRect, Picture};
pub use shuyi_assets::nine_slice::{Borders, NineSlice};

use crate::bundle;
use crate::error::ContentError;
use crate::image::ImageTable;
use crate::palette::parse_hex;
use crate::ron_loader::parse_ron;

/// The frames file inside the asset bundle.
pub const FRAMES_PATH: &str = "ui/frames.ron";
/// The folder of the frames' pictures inside the asset bundle.
pub const UI_DIR: &str = "ui";
/// Every frame a skin asks for, by name: the side panel and the battle's
/// boxes, the unit menu, the map menu, Options, the dialogue box and the
/// dialogue portraits.
pub const FRAME_NAMES: [&str; 6] = [
    "panel", "menu", "map_menu", "options", "dialogue", "portrait",
];
/// Every title plate a skin asks for, by name.
pub const PLATE_NAMES: [&str; 1] = ["title"];

/// A window's frame: its picture in nine slices, how far it reaches past
/// the window in console pixels, and the colour of the window's inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// The picture and where its corners end.
    pub slice: NineSlice,
    /// Console pixels past the window on each side.
    pub outset: u16,
    /// The inside's colour.
    pub fill: [u8; 3],
}

/// A title's plate: its picture (two end caps and a body), the body's
/// console pixels each side of the title, and the picture pixels from its
/// top to the title's row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plate {
    /// The picture: its left and right borders are the caps.
    pub slice: NineSlice,
    /// Body each side of the title, in console pixels.
    pub pad: u16,
    /// Picture pixels from the top to the title's row.
    pub text_top: u16,
}

/// The frames and plates whose pictures this build has, by name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UiFrames {
    /// The frames, by name.
    pub frames: BTreeMap<String, Frame>,
    /// The plates, by name.
    pub plates: BTreeMap<String, Plate>,
    /// The menus' cursor, if this build has its pictures.
    pub cursor: Option<Cursor>,
    /// The HP gauge, if this build has its pictures.
    pub gauge: Option<Gauge>,
    /// The icons before weapons' and items' names whose pictures this
    /// build has.
    pub icons: icons::ItemIcons,
}

/// The menus' cursor (ticket 1382): a bar behind the focused row and a
/// hand pointing at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// The bar, stretched behind the row.
    pub bar: NineSlice,
    /// The hand, whole.
    pub hand: Picture,
}

/// The HP gauge (ticket 1382): a picture with a cap at each end, stretched
/// between them, and a slot inside it that a fill fills to the HP left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gauge {
    /// The picture: its left and right borders are the caps.
    pub slice: NineSlice,
    /// The slot: picture pixels from each side of the picture to it.
    pub slot: Borders,
    /// The fills above half the HP, down to a quarter, and below.
    pub fills: [Picture; 3],
}

impl UiFrames {
    /// The frame called `name`, if its picture is in this build.
    pub fn frame(&self, name: &str) -> Option<Frame> {
        self.frames.get(name).copied()
    }

    /// The plate called `name`, if its picture is in this build.
    pub fn plate(&self, name: &str) -> Option<Plate> {
        self.plates.get(name).copied()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FramesFile {
    frames: BTreeMap<String, FrameEntry>,
    plates: BTreeMap<String, PlateEntry>,
    cursor: CursorEntry,
    gauge: GaugeEntry,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CursorEntry {
    bar: String,
    borders: BordersEntry,
    hand: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FillsEntry {
    high: String,
    mid: String,
    low: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GaugeEntry {
    picture: String,
    caps: CapsEntry,
    slot: BordersEntry,
    fills: FillsEntry,
}

impl BordersEntry {
    const fn borders(&self) -> Borders {
        Borders {
            left: self.left,
            top: self.top,
            right: self.right,
            bottom: self.bottom,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BordersEntry {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameEntry {
    picture: String,
    borders: BordersEntry,
    fill: String,
    #[serde(default)]
    outset: u16,
    #[serde(default)]
    half_step: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapsEntry {
    left: u32,
    right: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlateEntry {
    picture: String,
    caps: CapsEntry,
    #[serde(default)]
    pad: u16,
    #[serde(default)]
    text_top: u16,
}

/// Loads the embedded frames file and icons file, checking them against
/// `images`.
pub fn load(images: &ImageTable) -> Result<UiFrames, Vec<ContentError>> {
    let embedded = |path: &str| {
        let file = bundle::display_path(path);
        bundle::file(path)
            .map(|source| (file.clone(), source))
            .ok_or_else(|| vec![ContentError::new(&file, "file not found in asset bundle")])
    };
    let (file, source) = embedded(FRAMES_PATH)?;
    let frames = from_source(&file, &source, images);
    let (file, source) = embedded(icons::ICONS_PATH)?;
    let icons = icons::from_source(&file, &source, images);
    match (frames, icons) {
        (Ok(frames), Ok(icons)) => Ok(UiFrames { icons, ..frames }),
        (frames, icons) => Err([frames.err(), icons.err()]
            .into_iter()
            .flatten()
            .flatten()
            .collect()),
    }
}

/// The picture at `ui/<relative>` in `images`, whole, or `None` if this
/// build lacks it.
fn picture(relative: &str, images: &ImageTable) -> Option<(Picture, (u32, u32))> {
    let image = images.id(&format!("{UI_DIR}/{relative}"))?;
    let info = images.info(image)?;
    let (w, h) = (info.width, info.height);
    let rect = ImageRect { x: 0, y: 0, w, h };
    Some((Picture { image, rect }, (w, h)))
}

/// Parses frames `source` (errors attributed to `file`), checking it
/// against `images`: every name in [`FRAME_NAMES`] and [`PLATE_NAMES`] is
/// there and no other, each fill is a colour, and each picture the build
/// has leaves room between its corners (its borders and its caps fit).
/// A picture the build lacks leaves its frame out. Reports every problem.
pub fn from_source(
    file: &str,
    source: &str,
    images: &ImageTable,
) -> Result<UiFrames, Vec<ContentError>> {
    let raw: FramesFile = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut errors = Vec::new();
    let mut error = |what: String| errors.push(ContentError::new(file, what));
    let names =
        |kind: &str, wanted: &[&str], given: Vec<&String>, error: &mut dyn FnMut(String)| {
            for name in wanted {
                if !given.iter().any(|g| g == name) {
                    error(format!("no {kind} \"{name}\": the windows ask for it"));
                }
            }
            for name in given {
                if !wanted.contains(&name.as_str()) {
                    error(format!("{kind} \"{name}\": no window asks for it"));
                }
            }
        };
    names(
        "frame",
        &FRAME_NAMES,
        raw.frames.keys().collect(),
        &mut error,
    );
    names(
        "plate",
        &PLATE_NAMES,
        raw.plates.keys().collect(),
        &mut error,
    );
    let mut out = UiFrames::default();
    for (name, f) in &raw.frames {
        let inside = parse_hex(&f.fill).map_err(|e| error(format!("frame \"{name}\": fill {e}")));
        let b = Borders {
            left: f.borders.left,
            top: f.borders.top,
            right: f.borders.right,
            bottom: f.borders.bottom,
        };
        let Some((pic, (w, h))) = picture(&f.picture, images) else {
            continue;
        };
        if b.left + b.right >= w || b.top + b.bottom >= h {
            error(format!(
                "frame \"{name}\": borders {}, {}, {}, {} leave no middle in {} ({w}×{h} px)",
                b.left, b.top, b.right, b.bottom, f.picture
            ));
            continue;
        }
        if let Ok(fill) = inside {
            let slice = NineSlice::new(pic, b).with_half_step(f.half_step);
            let frame = Frame {
                slice,
                outset: f.outset,
                fill,
            };
            out.frames.insert(name.clone(), frame);
        }
    }
    for (name, p) in &raw.plates {
        let Some((pic, (w, _))) = picture(&p.picture, images) else {
            continue;
        };
        if p.caps.left + p.caps.right >= w {
            error(format!(
                "plate \"{name}\": caps {} and {} leave no body in {} ({w} px wide)",
                p.caps.left, p.caps.right, p.picture
            ));
            continue;
        }
        let caps = Borders {
            left: p.caps.left,
            top: 0,
            right: p.caps.right,
            bottom: 0,
        };
        let slice = NineSlice::new(pic, caps);
        let plate = Plate {
            slice,
            pad: p.pad,
            text_top: p.text_top,
        };
        out.plates.insert(name.clone(), plate);
    }
    out.cursor = cursor(&raw.cursor, images, &mut error);
    out.gauge = gauge(&raw.gauge, images, &mut error);
    if errors.is_empty() {
        Ok(out)
    } else {
        Err(errors)
    }
}

/// The cursor of `c`, if `images` has its pictures; its borders must
/// leave a middle (an `error` otherwise).
fn cursor(c: &CursorEntry, images: &ImageTable, error: &mut dyn FnMut(String)) -> Option<Cursor> {
    let bar = c.borders.borders();
    let (pic, (w, h)) = picture(&c.bar, images)?;
    if bar.left + bar.right >= w || bar.top + bar.bottom >= h {
        error(format!(
            "cursor: borders {}, {}, {}, {} leave no middle in {} ({w}×{h} px)",
            bar.left, bar.top, bar.right, bar.bottom, c.bar
        ));
        return None;
    }
    let (hand, _) = picture(&c.hand, images)?;
    Some(Cursor {
        bar: NineSlice::new(pic, bar),
        hand,
    })
}

/// The gauge of `g`, if `images` has all its pictures; its caps and slot
/// must leave room (an `error` otherwise).
fn gauge(g: &GaugeEntry, images: &ImageTable, error: &mut dyn FnMut(String)) -> Option<Gauge> {
    let (pic, (w, h)) = picture(&g.picture, images)?;
    let slot = g.slot.borders();
    let caps = Borders {
        left: g.caps.left,
        top: 0,
        right: g.caps.right,
        bottom: 0,
    };
    if caps.left + caps.right >= w {
        error(format!(
            "gauge: caps {} and {} leave no middle in {} ({w} px wide)",
            caps.left, caps.right, g.picture
        ));
        return None;
    }
    if slot.left + slot.right >= w || slot.top + slot.bottom >= h {
        error(format!(
            "gauge: slot {}, {}, {}, {} leaves no room in {} ({w}×{h} px)",
            slot.left, slot.top, slot.right, slot.bottom, g.picture
        ));
        return None;
    }
    let fills = [&g.fills.high, &g.fills.mid, &g.fills.low].map(|f| picture(f, images));
    let [Some(high), Some(mid), Some(low)] = fills else {
        return None;
    };
    Some(Gauge {
        slice: NineSlice::new(pic, caps),
        slot,
        fills: [high.0, mid.0, low.0],
    })
}

pub mod icons;

#[cfg(test)]
mod tests;
