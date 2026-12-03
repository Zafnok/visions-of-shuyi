//! `cargo xtask ui-import`: cuts the bought UI kit's pictures the windows
//! are framed with (ticket 1380, `docs/design/look-and-feel.md`, *Windows
//! (the picture look)*) into `assets-private/game/ui/`, where the game's
//! frames file (`assets/ui/frames.ron`) names them.
//!
//! Which picture is which is the source list `assets-src/ui/pictures.ron`:
//! a picture is copied as it is, recoloured (its cool pixels moved to a
//! hue, its gold kept: the map menu's royal blue, Options' slate), its
//! fill swapped for another colour and one corner mirrored to the other
//! three (the dialogue portraits' Dragon Regalia, ticket 1381), or cut
//! down to a plate (two end caps and one plain column between them, which
//! the game stretches to a title's width). Ticket 1382 adds a colour made
//! clear (the hand cursor's grey ground), a picture made symmetric (its
//! right half mirrored to the left: the HP gauge) and a rectangle cut out
//! (the hand, a fill strip's one column, an icon of a sheet).
//!
//! The output is bought art (ADR-0040): it goes to the private assets
//! checkout, never into this repository; but a picture marked `public`, a
//! free work whose licence lets anyone have it (the portraits' CC0 Dragon
//! Regalia), goes to `assets/ui/`, so its credit can name its own licence.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use shuyi_cli::codec::{decode_png, encode_png};

use crate::battler_import::{to_hsv, to_rgb};

/// The source list, from the repository's root.
pub const SOURCES: &str = "assets-src/ui/pictures.ron";
/// Where the pictures go, from the repository's root.
pub const OUT_DIR: &str = "assets-private/game/ui";
/// Where a `public` picture goes, from the repository's root.
pub const PUBLIC_DIR: &str = "assets/ui";
/// What a source's path is under, from the repository's root.
pub const PRIVATE_DIR: &str = "assets-private";

/// `--help`.
pub const USAGE: &str = "usage: cargo xtask ui-import [--list]\n\
    cuts the UI kit's pictures named in assets-src/ui/pictures.ron into assets-private/game/ui/";

/// The source list's file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    /// Each picture written.
    pub pictures: Vec<Picture>,
}

/// One picture written: its name in `game/ui/`, the file it comes from,
/// and what is done to it on the way.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Picture {
    /// Its file name in `game/ui/`.
    pub out: String,
    /// The bought file, under `assets-private/`.
    pub from: String,
    /// Its cool pixels moved to a hue.
    #[serde(default)]
    pub recolour: Option<Recolour>,
    /// Cut to a plate's caps and one column.
    #[serde(default)]
    pub plate: Option<PlateCut>,
    /// Every pixel of one colour made another.
    #[serde(default)]
    pub swap: Option<Swap>,
    /// Its top-right corner, this many pixels square, mirrored to the
    /// other three.
    #[serde(default)]
    pub mirror: Option<u32>,
    /// Every pixel of this colour (`#rrggbb`) made clear.
    #[serde(default)]
    pub clear: Option<String>,
    /// Made symmetric: its columns from this one rightwards kept, and
    /// mirrored to the left of them in place of the rest.
    #[serde(default)]
    pub symmetric: Option<u32>,
    /// Cut down to this rectangle, last of all but the plate.
    #[serde(default)]
    pub cut: Option<Cut>,
    /// Written to `assets/ui/` in this repository, not the private
    /// checkout: a free work whose licence lets anyone have it.
    #[serde(default)]
    pub public: bool,
}

/// A rectangle of a picture, in its pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cut {
    /// Its left column.
    pub x: u32,
    /// Its top row.
    pub y: u32,
    /// Its width.
    pub w: u32,
    /// Its height.
    pub h: u32,
}

/// Makes every pixel of the RGBA8 `pixels` coloured `rgb` clear.
pub fn clear(pixels: &mut [u8], rgb: [u8; 3]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        if pixel[..3] == rgb {
            *pixel = [0; 4];
        }
    }
}

/// The `w × h` RGBA8 `pixels` made symmetric about their column `from`:
/// the columns from `from` rightwards, with their mirror image to their
/// left; `2 × (w - from)` wide.
pub fn symmetric(w: u32, h: u32, pixels: &[u8], from: u32) -> Result<(u32, Vec<u8>), String> {
    if from >= w {
        return Err(format!("column {from} is past a picture {w} wide"));
    }
    let half: Vec<u32> = (from..w).collect();
    let columns: Vec<u32> = half.iter().rev().chain(&half).copied().collect();
    Ok((2 * (w - from), pick_columns(w, h, pixels, &columns)))
}

/// The `w × h` RGBA8 `pixels`' rectangle `cut`.
pub fn cut_rect(w: u32, h: u32, pixels: &[u8], cut: Cut) -> Result<Vec<u8>, String> {
    let fits = cut.w > 0 && cut.h > 0 && cut.x + cut.w <= w && cut.y + cut.h <= h;
    if !fits {
        return Err(format!(
            "a cut of {}×{} at ({}, {}) doesn't fit a picture {w}×{h}",
            cut.w, cut.h, cut.x, cut.y
        ));
    }
    let mut out = Vec::with_capacity((cut.w * cut.h * 4) as usize);
    for y in cut.y..cut.y + cut.h {
        let at = ((y * w + cut.x) * 4) as usize;
        out.extend_from_slice(&pixels[at..at + (cut.w * 4) as usize]);
    }
    Ok(out)
}

/// Each row of the `w × h` RGBA8 `pixels` as its `columns`, in order.
fn pick_columns(w: u32, h: u32, pixels: &[u8], columns: &[u32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(columns.len() * h as usize * 4);
    for y in 0..h {
        for &x in columns {
            let at = ((y * w + x) * 4) as usize;
            out.extend_from_slice(&pixels[at..at + 4]);
        }
    }
    out
}

/// A colour swapped for another: the Dragon Regalia's blue fill made the
/// windows' plum. Colours are `#rrggbb`; alpha is kept.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swap {
    /// The colour replaced.
    pub from: String,
    /// What it becomes.
    pub to: String,
}

/// `#rrggbb` as its three channels.
fn hex(text: &str) -> Result<[u8; 3], String> {
    let digits = text
        .strip_prefix('#')
        .filter(|d| d.len() == 6 && d.is_ascii())
        .ok_or_else(|| format!("{text:?} isn't a #rrggbb colour"))?;
    let channel =
        |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).map_err(|e| format!("{text:?}: {e}"));
    Ok([channel(0)?, channel(2)?, channel(4)?])
}

/// Makes every pixel of the RGBA8 `pixels` coloured `from` the colour
/// `to`, its alpha kept.
pub fn swap(pixels: &mut [u8], from: [u8; 3], to: [u8; 3]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        if pixel[..3] == from {
            pixel[..3].copy_from_slice(&to);
        }
    }
}

/// Mirrors the `w × h` RGBA8 `pixels`' top-right `n × n` corner to the
/// other three: left to right into the top-left, top to bottom into the
/// bottom-right, both into the bottom-left. An error if two corners
/// would overlap.
pub fn mirror_corner(w: u32, h: u32, pixels: &mut [u8], n: u32) -> Result<(), String> {
    if n == 0 || 2 * n > w || 2 * n > h {
        return Err(format!(
            "a {n}-pixel corner mirrored four ways doesn't fit a picture {w}×{h}"
        ));
    }
    let at = |x: u32, y: u32| ((y * w + x) * 4) as usize;
    for y in 0..n {
        for dx in 0..n {
            let x = w - n + dx;
            let from = at(x, y);
            let px: [u8; 4] = pixels[from..from + 4].try_into().unwrap_or_default();
            let (mx, my) = (w - 1 - x, h - 1 - y);
            for (tx, ty) in [(mx, y), (x, my), (mx, my)] {
                let to = at(tx, ty);
                pixels[to..to + 4].copy_from_slice(&px);
            }
        }
    }
    Ok(())
}

/// A recolour (1379's mockup's): every pixel that isn't clear and isn't
/// warm (a hue from 14.4 to 61.2 degrees at saturation over 0.25: the
/// gold) takes `hue`, its saturation raised to at least 0.35 and then
/// multiplied by `sat`, its brightness multiplied by `val` (both kept to 1
/// at most).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recolour {
    /// The new hue, in degrees.
    pub hue: f32,
    /// What the saturation is multiplied by.
    pub sat: f32,
    /// What the brightness is multiplied by.
    pub val: f32,
}

/// A plate cut down: its `left` and `right` columns kept as end caps, and
/// the one column `column` between them as its plain body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlateCut {
    /// The left cap's width.
    pub left: u32,
    /// The body's column.
    pub column: u32,
    /// The right cap's width.
    pub right: u32,
}

/// Whether `rgb` is the kit's gold, kept by a [`Recolour`]: a hue from
/// 14.4 to 61.2 degrees, saturated over a quarter (its brightest channel
/// more than four times as far from its darkest as from black).
fn warm(rgb: [u8; 3]) -> bool {
    let [red, green, blue] = rgb;
    let (max, min) = (red.max(green).max(blue), red.min(green).min(blue));
    let strong = 4 * u16::from(max - min) > u16::from(max);
    strong && (14.4..=61.2).contains(&to_hsv(rgb).0)
}

/// Recolours the RGBA8 `pixels` by `r`.
pub fn recolour(pixels: &mut [u8], r: Recolour) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let [red, green, blue, alpha] = *pixel;
        if alpha == 0 || warm([red, green, blue]) {
            continue;
        }
        let (_, sat, val) = to_hsv([red, green, blue]);
        let [red, green, blue] = to_rgb(
            r.hue,
            (sat.max(0.35) * r.sat).min(1.0),
            (val * r.val).min(1.0),
        );
        *pixel = [red, green, blue, alpha];
    }
}

/// The `w × h` RGBA8 `pixels` cut down by `cut`: `left + 1 + right` wide.
pub fn cut_plate(w: u32, h: u32, pixels: &[u8], cut: PlateCut) -> Result<(u32, Vec<u8>), String> {
    if cut.left + cut.right > w || cut.column >= w {
        return Err(format!(
            "a plate of caps {} and {} with its body at column {} doesn't fit a picture {w} wide",
            cut.left, cut.right, cut.column
        ));
    }
    let columns: Vec<u32> = (0..cut.left)
        .chain([cut.column])
        .chain(w - cut.right..w)
        .collect();
    let width = u32::try_from(columns.len()).map_err(|e| e.to_string())?;
    Ok((width, pick_columns(w, h, pixels, &columns)))
}

/// Reads the source list.
pub fn read_sources(root: &Path) -> Result<Sources, String> {
    let path = root.join(SOURCES);
    let text = fs::read_to_string(&path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{SOURCES}: {e}"))
}

/// `--list`: one line per picture.
pub fn list(sources: &Sources) -> String {
    let mut out = String::new();
    for s in &sources.pictures {
        let mut how = match (s.recolour, s.plate) {
            (Some(r), _) => format!(" (recoloured to hue {})", r.hue),
            (None, Some(_)) => " (cut to a plate)".to_owned(),
            (None, None) => String::new(),
        };
        if let Some(swap) = &s.swap {
            let _ = write!(how, " ({} made {})", swap.from, swap.to);
        }
        if let Some(n) = s.mirror {
            let _ = write!(how, " (its {n}-pixel corner mirrored)");
        }
        if let Some(c) = &s.clear {
            let _ = write!(how, " ({c} made clear)");
        }
        if let Some(n) = s.symmetric {
            let _ = write!(how, " (symmetric from column {n})");
        }
        if let Some(c) = s.cut {
            let _ = write!(how, " (cut {}×{} at {}, {})", c.w, c.h, c.x, c.y);
        }
        if s.public {
            how.push_str(" (public)");
        }
        let _ = writeln!(out, "{} <- {}{how}", s.out, s.from);
    }
    out
}

/// Writes every picture of the source list into `game/ui/`.
pub fn run(root: &Path) -> Result<String, String> {
    let sources = read_sources(root)?;
    let private = root.join(PRIVATE_DIR);
    let out_dir = root.join(OUT_DIR);
    if !private.join("library").is_dir() || !private.join("game").is_dir() {
        return Err(format!(
            "{PRIVATE_DIR}/library/ or {PRIVATE_DIR}/game/ is missing: run `cargo shuyi private-assets --library` first"
        ));
    }
    fs::create_dir_all(&out_dir).map_err(|e| format!("creating {}: {e}", out_dir.display()))?;
    for s in &sources.pictures {
        let path = private.join(&s.from);
        let bytes = fs::read(&path).map_err(|e| format!("reading {}: {e}", path.display()))?;
        let (mut w, mut h, mut pixels) =
            decode_png(&bytes).map_err(|e| format!("{}: {e}", s.from))?;
        if let Some(r) = s.recolour {
            recolour(&mut pixels, r);
        }
        if let Some(sw) = &s.swap {
            let (from, to) = (hex(&sw.from)?, hex(&sw.to)?);
            swap(&mut pixels, from, to);
        }
        if let Some(c) = &s.clear {
            clear(&mut pixels, hex(c)?);
        }
        if let Some(n) = s.symmetric {
            (w, pixels) = symmetric(w, h, &pixels, n).map_err(|e| format!("{}: {e}", s.out))?;
        }
        if let Some(n) = s.mirror {
            mirror_corner(w, h, &mut pixels, n).map_err(|e| format!("{}: {e}", s.out))?;
        }
        if let Some(c) = s.cut {
            pixels = cut_rect(w, h, &pixels, c).map_err(|e| format!("{}: {e}", s.out))?;
            (w, h) = (c.w, c.h);
        }
        if let Some(cut) = s.plate {
            (w, pixels) = cut_plate(w, h, &pixels, cut).map_err(|e| format!("{}: {e}", s.out))?;
        }
        let out = if s.public {
            root.join(PUBLIC_DIR).join(&s.out)
        } else {
            out_dir.join(&s.out)
        };
        if let Some(folder) = out.parent() {
            fs::create_dir_all(folder)
                .map_err(|e| format!("creating {}: {e}", folder.display()))?;
        }
        fs::write(&out, encode_png(w, h, &pixels)?)
            .map_err(|e| format!("writing {}: {e}", out.display()))?;
    }
    Ok(format!(
        "ui-import: wrote {} pictures to {OUT_DIR}/ (the public ones to {PUBLIC_DIR}/); commit and \
         push in assets-private/, then run `cargo xtask assets-pin --add`",
        sources.pictures.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLD: [u8; 4] = [196, 162, 115, 255];
    const PLUM: [u8; 4] = [58, 44, 54, 255];
    const CLEAR: [u8; 4] = [0, 0, 0, 0];

    #[test]
    fn a_recolour_moves_the_plum_and_keeps_the_gold_and_the_clear() {
        let mut pixels = [GOLD, PLUM, CLEAR].concat();
        recolour(
            &mut pixels,
            Recolour {
                hue: 218.0,
                sat: 1.6,
                val: 1.5,
            },
        );
        assert_eq!(&pixels[0..4], &GOLD);
        assert_eq!(&pixels[8..12], &CLEAR);
        let (hue, sat, val) = to_hsv([pixels[4], pixels[5], pixels[6]]);
        assert!((hue - 218.0).abs() < 2.0, "hue {hue}");
        // Saturation 0.35 at least, times 1.6; brightness 58/255 × 1.5.
        assert!((sat - 0.56).abs() < 0.03, "sat {sat}");
        assert!((val - 87.0 / 255.0).abs() < 0.01, "val {val}");
        assert_eq!(pixels[7], 255);
        // A greyish yellow isn't gold (too little colour), and a strong
        // blue isn't (another hue): both move.
        let (grey, blue) = ([120, 115, 100, 255], [40, 60, 200, 255]);
        let mut pixels = [grey, blue].concat();
        recolour(
            &mut pixels,
            Recolour {
                hue: 0.0,
                sat: 1.0,
                val: 1.0,
            },
        );
        assert_ne!(&pixels[0..4], &grey);
        assert_ne!(&pixels[4..8], &blue);
        // Gold at exactly a quarter's saturation (50 of 200) isn't gold
        // enough; a step more is.
        assert!(!warm([200, 175, 150]));
        assert!(warm([200, 175, 149]));
    }

    #[test]
    fn a_plate_keeps_its_caps_and_one_column() {
        // 5 wide, 2 tall: columns are 0..5, rows multiply by 10.
        let px = |x: u8, y: u8| [x + 10 * y, 0, 0, 255];
        let pixels: Vec<u8> = (0..2)
            .flat_map(|y| (0..5).flat_map(move |x| px(x, y)))
            .collect();
        let cut = PlateCut {
            left: 1,
            column: 2,
            right: 1,
        };
        let (w, out) = cut_plate(5, 2, &pixels, cut).unwrap();
        assert_eq!(w, 3);
        let reds: Vec<u8> = out.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds, [0, 2, 4, 10, 12, 14]);
        let wide = PlateCut {
            left: 3,
            column: 2,
            right: 3,
        };
        assert!(cut_plate(5, 2, &pixels, wide).is_err());
        let past = PlateCut {
            left: 1,
            column: 5,
            right: 1,
        };
        assert!(cut_plate(5, 2, &pixels, past).is_err());
        // Caps of 2 and 3 fill 5 columns exactly: that fits.
        let full = PlateCut {
            left: 2,
            column: 2,
            right: 3,
        };
        assert_eq!(cut_plate(5, 2, &pixels, full).map(|(w, _)| w), Ok(6));
        // Caps of 1 and 5 are 6 columns: too many for 5.
        let lopsided = PlateCut {
            left: 1,
            column: 2,
            right: 5,
        };
        assert!(cut_plate(5, 2, &pixels, lopsided).is_err());
    }

    #[test]
    fn a_swap_changes_one_colour_and_keeps_alpha() {
        let blue = [0x43, 0x93, 0xd6, 200];
        let mut pixels = [blue, GOLD, [0x43, 0x93, 0xd7, 255]].concat();
        let from = hex("#4393d6").unwrap();
        swap(&mut pixels, from, [58, 44, 54]);
        assert_eq!(&pixels[0..4], &[58, 44, 54, 200]);
        assert_eq!(&pixels[4..8], &GOLD);
        assert_eq!(
            &pixels[8..12],
            &[0x43, 0x93, 0xd7, 255],
            "one step off isn't it"
        );
        assert!(hex("4393d6").is_err());
        assert!(hex("#4393d").is_err());
        assert!(hex("#4393dg").is_err());
    }

    #[test]
    fn a_corner_mirrors_to_the_other_three() {
        // 4 × 4, each pixel's red its index: the top-right 2 × 2 corner
        // (2, 3, 6, 7) goes to the other corners, flipped.
        let mut pixels: Vec<u8> = (0..16u8).flat_map(|i| [i, 0, 0, 255]).collect();
        mirror_corner(4, 4, &mut pixels, 2).unwrap();
        let reds: Vec<u8> = pixels.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds, [3, 2, 2, 3, 7, 6, 6, 7, 7, 6, 6, 7, 3, 2, 2, 3]);
        // A wider picture keeps its middle columns.
        let mut wide: Vec<u8> = (0..10u8).flat_map(|i| [i, 0, 0, 255]).collect();
        mirror_corner(5, 2, &mut wide, 1).unwrap();
        let reds: Vec<u8> = wide.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds, [4, 1, 2, 3, 4, 4, 6, 7, 8, 4]);
        assert!(mirror_corner(4, 4, &mut pixels, 3).is_err());
        assert!(mirror_corner(4, 4, &mut pixels, 0).is_err());
        assert!(mirror_corner(6, 4, &mut pixels, 3).is_err(), "too tall");
        // Two 3-pixel corners need 6: a picture 5 wide or 5 tall is too
        // small, though 3 + 2 would fit.
        let mut five = vec![0; 5 * 6 * 4];
        assert!(mirror_corner(5, 6, &mut five, 3).is_err(), "too narrow");
        assert!(mirror_corner(6, 5, &mut five, 3).is_err(), "too short");
        assert!(mirror_corner(6, 6, &mut [0; 6 * 6 * 4], 3).is_ok());
    }

    #[test]
    fn a_clear_colour_symmetry_and_a_cut() {
        let grey = [192, 192, 192, 255];
        let mut pixels = [grey, GOLD].concat();
        clear(&mut pixels, [192, 192, 192]);
        assert_eq!(pixels, [CLEAR, GOLD].concat());
        // 3 wide, 2 tall, each pixel's red its index: from column 1, the
        // columns 1 and 2 with their mirror before them.
        let pixels: Vec<u8> = (0..6u8).flat_map(|i| [i, 0, 0, 255]).collect();
        let (w, out) = symmetric(3, 2, &pixels, 1).unwrap();
        assert_eq!(w, 4);
        let reds: Vec<u8> = out.as_chunks::<4>().0.iter().map(|p| p[0]).collect();
        assert_eq!(reds, [2, 1, 1, 2, 5, 4, 4, 5]);
        assert!(symmetric(3, 2, &pixels, 3).is_err());
        // 4 wide from column 1: three columns and their three mirrored.
        let wide: Vec<u8> = (0..4u8).flat_map(|i| [i, 0, 0, 255]).collect();
        assert_eq!(symmetric(4, 1, &wide, 1).map(|(w, _)| w), Ok(6));
        let cut = Cut {
            x: 1,
            y: 1,
            w: 2,
            h: 1,
        };
        let reds: Vec<u8> = cut_rect(3, 2, &pixels, cut)
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0])
            .collect();
        assert_eq!(reds, [4, 5]);
        for bad in [
            Cut {
                x: 2,
                y: 0,
                w: 2,
                h: 1,
            },
            Cut {
                x: 0,
                y: 1,
                w: 1,
                h: 2,
            },
            Cut {
                x: 0,
                y: 0,
                w: 0,
                h: 1,
            },
            // No rows.
            Cut {
                x: 0,
                y: 0,
                w: 1,
                h: 0,
            },
            // A step past the right edge, though 1 × 3 is 3.
            Cut {
                x: 1,
                y: 0,
                w: 3,
                h: 1,
            },
        ] {
            assert!(cut_rect(3, 2, &pixels, bad).is_err(), "{bad:?}");
        }
        // The whole picture is a cut that fits.
        assert!(
            cut_rect(
                3,
                2,
                &pixels,
                Cut {
                    x: 0,
                    y: 0,
                    w: 3,
                    h: 2
                }
            )
            .is_ok()
        );
    }

    #[test]
    fn the_source_list_reads_and_lists() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let sources = read_sources(&root).unwrap();
        let listed = list(&sources);
        for name in [
            "panel.png",
            "menu.png",
            "map_menu.png",
            "plate.png",
            "options.png",
            "dialogue.png",
            "portrait.png",
        ] {
            assert!(listed.contains(name), "{listed}");
        }
        assert!(listed.contains("recoloured to hue 218"));
        assert!(listed.contains("recoloured to hue 215"));
        assert!(listed.contains("#4393d6 made #3a2c36"), "{listed}");
        assert!(listed.contains("its 72-pixel corner mirrored) (public)"));
        assert!(listed.contains("cut to a plate"));
        assert!(listed.contains("hand.png"), "{listed}");
        assert!(listed.contains("#c0c0c0 made clear"), "{listed}");
        assert!(listed.contains("symmetric from column 70"), "{listed}");
        assert!(listed.contains("cut 16×16 at"), "{listed}");
    }

    #[test]
    fn a_missing_checkout_is_an_error() {
        let root = std::env::temp_dir().join("trpg-ui-import-missing");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("assets-src/ui")).unwrap();
        fs::write(root.join(SOURCES), "(pictures: [])").unwrap();
        let err = run(&root).unwrap_err();
        assert!(err.contains("private-assets --library"), "{err}");
        // The bought art's folder alone isn't enough: the library too.
        fs::create_dir_all(root.join("assets-private/game")).unwrap();
        let err = run(&root).unwrap_err();
        assert!(err.contains("private-assets --library"), "{err}");
        // Nor the library alone.
        fs::remove_dir_all(root.join("assets-private/game")).unwrap();
        fs::create_dir_all(root.join("assets-private/library")).unwrap();
        let err = run(&root).unwrap_err();
        assert!(err.contains("private-assets --library"), "{err}");
        // Both: an empty list writes nothing, and says so.
        fs::create_dir_all(root.join("assets-private/game")).unwrap();
        assert!(run(&root).unwrap().contains("wrote 0 pictures"));
        let _ = fs::remove_dir_all(&root);
    }
}
