// engine-friction: engine#2231 (AnimationClip and frame_at: a sheet's frame size, frame time and anchor, and the frame at a time from its start; the tileset's frames and trees write it too, sweep 1397)
//! A flipbook (ticket 1333): a sheet of frames an artist drew, one row per
//! take or direction, each frame shown for the same time, played once
//! from its start (or looping), placed by its anchor. The game draws none
//! of its pixels (ADR-0038); which frame shows is [`Flipbook::frame_at`],
//! a pure function of the time since it started (the `shuyi-animate`
//! skill). The hits' bursts read it ([`crate::effect::bursts`]), and the
//! map's touches (1334) will.
//!
//! As written, the numbers of the pack's own `.json` beside the sheet
//! (`frame_w`, `frame_h`, `ms`, `anchor`, each row's `frames`, `loop`):
//!
//! ```ron
//! (image: "effects/bursts/spark.png", frame_px: (64, 64), ms: 50,
//!  anchor: (32, 32), rows: [12, 12, 12]),
//! ```
use crate::prelude::*;

use serde::Deserialize;

use crate::image::{ImageId, ImageTable};
use crate::tileset::ImageRect;

/// A flipbook as written.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlipbookFile {
    image: String,
    frame_px: (u32, u32),
    ms: u32,
    anchor: (u32, u32),
    rows: Vec<u32>,
    #[serde(default)]
    loops: bool,
}

/// A sheet of frames played from its start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flipbook {
    /// The sheet, if this build has it (bought art).
    pub image: Option<ImageId>,
    /// A frame's size, across × down.
    pub frame_px: (u32, u32),
    /// How long each frame shows, in ms (at least 1).
    pub ms: u32,
    /// The pixel of a frame placed on the point it plays at.
    pub anchor: (u32, u32),
    /// How many frames each row has, top to bottom (each at least 1).
    pub rows: Vec<u32>,
    /// Whether a row starts again when it ends; else it is gone.
    pub loops: bool,
}

impl Flipbook {
    /// The frame of row `row` shown `t_ms` after it started: `None` for a
    /// row the sheet hasn't, or once a row that doesn't loop has ended.
    pub fn frame_at(&self, row: u32, t_ms: u64) -> Option<u32> {
        let frames = u64::from(*self.rows.get(usize::try_from(row).ok()?)?);
        let n = t_ms / u64::from(self.ms.max(1));
        let frame = if self.loops {
            n.checked_rem(frames)?
        } else {
            n
        };
        u32::try_from(frame).ok().filter(|&f| u64::from(f) < frames)
    }

    /// How long row `row` plays once, in ms (0 for a row it hasn't).
    pub fn length_ms(&self, row: u32) -> u64 {
        let frames = usize::try_from(row)
            .ok()
            .and_then(|r| self.rows.get(r))
            .copied()
            .unwrap_or(0);
        u64::from(frames) * u64::from(self.ms)
    }

    /// The part of the sheet frame `frame` of row `row` is.
    pub fn rect(&self, row: u32, frame: u32) -> ImageRect {
        let (w, h) = self.frame_px;
        ImageRect {
            x: frame.saturating_mul(w),
            y: row.saturating_mul(h),
            w,
            h,
        }
    }
}

/// `file` checked against `images`: every problem, as text.
pub fn read(file: FlipbookFile, images: &ImageTable) -> Result<Flipbook, Vec<String>> {
    let mut problems = Vec::new();
    let (w, h) = file.frame_px;
    if w.min(h) == 0 || file.ms == 0 || file.rows.is_empty() || file.rows.contains(&0) {
        problems.push("frame_px, ms and each row's frames must be more than 0".to_owned());
    }
    if file.anchor.0 >= w || file.anchor.1 >= h {
        problems.push(format!(
            "anchor {:?}: outside a frame of {w}×{h} px",
            file.anchor
        ));
    }
    let image = images.id(&file.image);
    if let Some(info) = image.and_then(|id| images.info(id)) {
        let across = file
            .rows
            .iter()
            .max()
            .copied()
            .unwrap_or(0)
            .saturating_mul(w);
        let down = u32::try_from(file.rows.len())
            .unwrap_or(u32::MAX)
            .saturating_mul(h);
        if across > info.width || down > info.height {
            problems.push(format!(
                "image \"{}\": needs {across}×{down} px for its rows, and it is {}×{} px",
                file.image, info.width, info.height
            ));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(Flipbook {
        image,
        frame_px: file.frame_px,
        ms: file.ms,
        anchor: file.anchor,
        rows: file.rows,
        loops: file.loops,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::image::png_header;
    use crate::ron_loader::parse_ron;

    fn file(source: &str) -> FlipbookFile {
        parse_ron("a.ron", source).unwrap_or_else(|e| panic!("{e}"))
    }

    fn sheet(w: u32, h: u32) -> ImageTable {
        let png = png_header(w, h);
        crate::image::from_files([("a.png", png.as_slice())]).expect("the sheet")
    }

    /// Three takes of 4 frames of 32×16 px at 50 ms.
    const BOOK: &str =
        r#"(image: "a.png", frame_px: (32, 16), ms: 50, anchor: (16, 12), rows: [4, 4, 3])"#;

    #[test]
    fn a_row_plays_once_frame_by_frame_then_is_gone() {
        let book = read(file(BOOK), &sheet(128, 48)).expect("it loads");
        assert_eq!(book.image, sheet(128, 48).id("a.png"));
        let at = |row, t| book.frame_at(row, t);
        assert_eq!(
            [at(0, 0), at(0, 49), at(0, 50), at(0, 199), at(0, 200)],
            [Some(0), Some(0), Some(1), Some(3), None]
        );
        assert_eq!([at(2, 149), at(2, 150)], [Some(2), None]);
        assert_eq!(at(3, 0), None);
        assert_eq!(
            [book.length_ms(0), book.length_ms(2), book.length_ms(9)],
            [200, 150, 0]
        );
        assert_eq!(
            book.rect(2, 1),
            ImageRect {
                x: 32,
                y: 32,
                w: 32,
                h: 16
            }
        );
    }

    #[test]
    fn a_looping_row_starts_again() {
        let looping = BOOK.replace("[4, 4, 3])", "[4, 4, 3], loops: true)");
        let book = read(file(&looping), &sheet(128, 48)).expect("it loads");
        assert_eq!(book.frame_at(0, 200), Some(0));
        assert_eq!(book.frame_at(2, 160), Some(0));
        assert_eq!(
            book.frame_at(0, u64::MAX),
            Some(u32::try_from(u64::MAX / 50 % 4).unwrap())
        );
    }

    #[test]
    fn a_bad_flipbook_names_each_problem() {
        let bad = r#"(image: "a.png", frame_px: (32, 0), ms: 0, anchor: (40, 2), rows: [4, 0])"#;
        let problems = read(file(bad), &sheet(128, 48)).expect_err("refused");
        assert_eq!(problems.len(), 2, "{problems:?}");
        let small = read(file(BOOK), &sheet(96, 48)).expect_err("refused");
        assert_eq!(
            small,
            ["image \"a.png\": needs 128×48 px for its rows, and it is 96×48 px"]
        );
        // Each refused alone, and an anchor on a frame's far edge.
        for bad in [
            BOOK.replace("(32, 16)", "(0, 16)"),
            BOOK.replace("(32, 16)", "(32, 0)"),
            BOOK.replace("ms: 50", "ms: 0"),
            BOOK.replace("[4, 4, 3]", "[]"),
            BOOK.replace("[4, 4, 3]", "[4, 0, 3]"),
            BOOK.replace("(16, 12)", "(32, 12)"),
            BOOK.replace("(16, 12)", "(16, 16)"),
        ] {
            // The first problem is the one made (a frame of no size has
            // its anchor outside it too).
            let problems = read(file(&bad), &ImageTable::default()).expect_err(&bad);
            let made = if bad.contains("anchor: (16, 12)") {
                "frame_px"
            } else {
                "anchor"
            };
            assert!(problems[0].starts_with(made), "{bad}: {problems:?}");
        }
        let edge = BOOK.replace("(16, 12)", "(31, 15)");
        assert!(read(file(&edge), &sheet(128, 48)).is_ok());
        let short = read(file(BOOK), &sheet(128, 47)).expect_err("refused");
        assert_eq!(
            short,
            ["image \"a.png\": needs 128×48 px for its rows, and it is 128×47 px"]
        );
        // A sheet this build hasn't: no picture, still checked.
        let missing = read(file(BOOK), &ImageTable::default()).expect("it loads");
        assert_eq!(missing.image, None);
    }
}
