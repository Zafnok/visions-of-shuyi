use shuyi_assets::image::ImageInfo;

use super::icons::IconKind;
use super::*;

const GOOD: &str = r##"(
    frames: {
        "panel": (picture: "panel.png", borders: (left: 22, top: 33, right: 22, bottom: 32), fill: "#3a2c36", outset: 5),
        "menu": (picture: "menu.png", borders: (left: 22, top: 22, right: 22, bottom: 22), fill: "#382b33"),
        "map_menu": (picture: "map_menu.png", borders: (left: 22, top: 33, right: 22, bottom: 32), fill: "#1f3f80", outset: 5),
        "options": (picture: "options.png", borders: (left: 22, top: 33, right: 22, bottom: 32), fill: "#31353a", outset: 5),
        "dialogue": (picture: "dialogue.png", borders: (left: 22, top: 29, right: 22, bottom: 27), fill: "#3a2c36", outset: 5),
        "portrait": (picture: "portrait.png", borders: (left: 34, top: 38, right: 34, bottom: 38), fill: "#3a2c36", outset: 43, half_step: true),
    },
    plates: {
        "title": (picture: "plate.png", caps: (left: 16, right: 16), pad: 6, text_top: 8),
    },
    cursor: (bar: "focus.png", borders: (left: 6, top: 4, right: 6, bottom: 4), hand: "hand.png"),
    gauge: (
        picture: "gauge.png",
        caps: (left: 35, right: 35),
        slot: (left: 16, top: 11, right: 16, bottom: 11),
        fills: (high: "gauge_green.png", mid: "gauge_gold.png", low: "gauge_red.png"),
    ),
)"##;

/// The bought pictures' sizes, or none of them (a public build).
fn images(bought: bool) -> ImageTable {
    images_but(bought, &[])
}

/// [`images`] without the pictures `missing`.
fn images_but(bought: bool, missing: &[&str]) -> ImageTable {
    let panel = ImageInfo::new(96, 96);
    let all = [
        ("ui/panel.png", panel),
        ("ui/menu.png", panel),
        ("ui/map_menu.png", panel),
        ("ui/options.png", panel),
        ("ui/dialogue.png", panel),
        ("ui/portrait.png", ImageInfo::new(144, 144)),
        ("ui/plate.png", ImageInfo::new(33, 32)),
        ("ui/focus.png", ImageInfo::new(78, 18)),
        ("ui/hand.png", ImageInfo::new(28, 20)),
        ("ui/gauge.png", ImageInfo::new(142, 26)),
        ("ui/gauge_green.png", ImageInfo::new(1, 4)),
        ("ui/gauge_gold.png", ImageInfo::new(1, 4)),
        ("ui/gauge_red.png", ImageInfo::new(1, 4)),
        ("ui/icons/sword.png", ImageInfo::new(16, 16)),
    ];
    let wanted = if bought { &all[..] } else { &[] };
    let kept = wanted.iter().filter(|(name, _)| !missing.contains(name));
    ImageTable::new(kept.copied().collect())
}

fn errors(source: &str) -> Vec<String> {
    from_source("ui/frames.ron", source, &images(true))
        .unwrap_err()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn the_frames_and_the_plate_load_with_their_pictures() {
    let ui = from_source("ui/frames.ron", GOOD, &images(true)).unwrap();
    let panel = ui.frame("panel").unwrap();
    assert_eq!(panel.fill, [0x3a, 0x2c, 0x36]);
    assert_eq!(panel.outset, 5);
    assert_eq!(
        panel.slice.borders,
        Borders {
            left: 22,
            top: 33,
            right: 22,
            bottom: 32
        }
    );
    assert_eq!(
        panel.slice.picture.rect,
        ImageRect {
            x: 0,
            y: 0,
            w: 96,
            h: 96
        }
    );
    assert_eq!(ui.frame("menu").unwrap().outset, 0);
    // Only the portraits' frame is drawn at 1.5x (ticket 1381).
    assert!(ui.frame("portrait").unwrap().slice.half_step);
    assert_eq!(ui.frame("portrait").unwrap().outset, 43);
    assert!(!panel.slice.half_step);
    let title = ui.plate("title").unwrap();
    assert_eq!((title.pad, title.text_top), (6, 8));
    assert_eq!(
        title.slice.borders,
        Borders {
            left: 16,
            top: 0,
            right: 16,
            bottom: 0
        }
    );
}

#[test]
fn without_the_pictures_there_are_no_frames() {
    let ui = from_source("ui/frames.ron", GOOD, &images(false)).unwrap();
    assert_eq!(ui, UiFrames::default());
    assert_eq!(ui.frame("panel"), None);
}

#[test]
fn a_missing_or_unknown_name_is_an_error() {
    let missing = GOOD.replace("\"menu\":", "\"menus\":");
    let found = errors(&missing);
    assert!(
        found.iter().any(|e| e.contains("no frame \"menu\"")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|e| e.contains("frame \"menus\": no window asks")),
        "{found:?}"
    );
    let no_plate = GOOD.replace("\"title\":", "\"name\":");
    assert!(
        errors(&no_plate)
            .iter()
            .any(|e| e.contains("no plate \"title\""))
    );
}

#[test]
fn borders_and_caps_must_leave_a_middle_and_a_fill_must_be_a_colour() {
    let wide = GOOD.replace(
        "left: 22, top: 22, right: 22",
        "left: 50, top: 22, right: 46",
    );
    assert!(errors(&wide).iter().any(|e| e.contains("leave no middle")));
    let tall = GOOD.replace(
        "left: 22, top: 22, right: 22, bottom: 22",
        "left: 22, top: 50, right: 22, bottom: 46",
    );
    assert!(errors(&tall).iter().any(|e| e.contains("leave no middle")));
    let caps = GOOD.replace("left: 16, right: 16", "left: 16, right: 17");
    assert!(errors(&caps).iter().any(|e| e.contains("leave no body")));
    let fill = GOOD.replace("#382b33", "plum");
    assert!(
        errors(&fill)
            .iter()
            .any(|e| e.contains("frame \"menu\": fill"))
    );
}

#[test]
fn the_embedded_file_loads() {
    let bought = load(&images(true)).unwrap();
    assert_eq!(bought.frames.len(), FRAME_NAMES.len());
    assert_eq!(bought.plates.len(), PLATE_NAMES.len());
    assert_eq!(load(&images(false)).unwrap(), UiFrames::default());
    // The icons come with them, those whose pictures the build has.
    let sword = IconKind::Weapon(trpg_core::weapon::WeaponKind::Sword);
    assert!(bought.icons.get(sword).is_some());
    assert_eq!(bought.icons.get(IconKind::Seal), None);
}

#[test]
fn the_cursor_and_the_gauge_load_with_their_pictures() {
    let ui = from_source("ui/frames.ron", GOOD, &images(true)).unwrap();
    let cursor = ui.cursor.unwrap();
    assert_eq!(
        cursor.bar.borders,
        Borders {
            left: 6,
            top: 4,
            right: 6,
            bottom: 4
        }
    );
    assert_eq!((cursor.hand.rect.w, cursor.hand.rect.h), (28, 20));
    let gauge = ui.gauge.unwrap();
    assert_eq!(
        gauge.slice.borders,
        Borders {
            left: 35,
            top: 0,
            right: 35,
            bottom: 0
        }
    );
    assert_eq!(
        gauge.slot,
        Borders {
            left: 16,
            top: 11,
            right: 16,
            bottom: 11
        }
    );
    assert_eq!(gauge.fills.map(|f| (f.rect.w, f.rect.h)), [(1, 4); 3]);
    // A slot or caps that leave no room are errors.
    let caps = GOOD.replace("left: 35, right: 35", "left: 71, right: 71");
    assert!(errors(&caps).iter().any(|e| e.contains("gauge: caps")));
    let slot = GOOD.replace(
        "top: 11, right: 16, bottom: 11",
        "top: 13, right: 16, bottom: 13",
    );
    assert!(errors(&slot).iter().any(|e| e.contains("gauge: slot")));
    let bar = GOOD.replace(
        "left: 6, top: 4, right: 6, bottom: 4",
        "left: 6, top: 9, right: 6, bottom: 9",
    );
    assert!(errors(&bar).iter().any(|e| e.contains("cursor: borders")));
    // Each sum is checked, not its product or its difference: 40 and 38
    // fill the bar's 78 columns, 1 and 17 its 18 rows.
    let borders = [
        "left: 40, top: 4, right: 38, bottom: 4",
        "left: 6, top: 1, right: 6, bottom: 17",
    ];
    for b in borders {
        let bar = GOOD.replace("left: 6, top: 4, right: 6, bottom: 4", b);
        assert!(
            errors(&bar).iter().any(|e| e.contains("cursor: borders")),
            "{b}"
        );
    }
    let slot = GOOD.replace(
        "slot: (left: 16, top: 11, right: 16",
        "slot: (left: 71, top: 11, right: 71",
    );
    assert!(errors(&slot).iter().any(|e| e.contains("gauge: slot")));
    // Without a fill's picture, or the hand's, there is no gauge, or no
    // cursor.
    let some = images_but(true, &["ui/gauge_red.png", "ui/hand.png"]);
    let ui = from_source("ui/frames.ron", GOOD, &some).unwrap();
    assert_eq!((ui.cursor, ui.gauge), (None, None));
}
