use super::*;

use crate::motion::{Drawn, GraphicsTier, Show};
use shuyi_assets::anim::Repeat;

/// The game's own table, without its pictures (the gates never read the
/// bought art).
fn game() -> Bursts {
    let source = bundle::file(BURSTS_PATH).expect("the table is in the bundle");
    from_source(BURSTS_PATH, &source, &ImageTable::default()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The sheets and places of `bursts`.
fn named(bursts: &[Burst]) -> Vec<(&str, Spot)> {
    bursts.iter().map(|b| (b.sheet.as_str(), b.at)).collect()
}

#[test]
fn each_strike_throws_what_the_design_picked() {
    let t = game();
    for kind in [WeaponKind::Sword, WeaponKind::Spear, WeaponKind::Axe] {
        assert_eq!(
            named(t.of_weapon(kind)),
            [("spark", Spot::Edge)],
            "{kind:?}"
        );
    }
    assert_eq!(named(t.of_weapon(WeaponKind::Bow)), [("star", Spot::Edge)]);
    assert_eq!(
        named(t.of_weapon(WeaponKind::Gauntlet)),
        [("poof", Spot::Edge), ("dust", Spot::Feet)]
    );
    assert_eq!(named(t.of_spell(Element::Fire)), [("fire", Spot::Edge)]);
    assert_eq!(named(t.of_spell(Element::Ice)), [("ice", Spot::Edge)]);
    // No element, and an element with no row of its own: arcane.
    for element in [Element::None, Element::Water, Element::Lightning] {
        assert_eq!(named(t.of_spell(element)), [("arcane", Spot::Edge)]);
    }
    assert_eq!(named(&t.crit), [("crit", Spot::Edge)]);
    assert_eq!(named(&t.miss), [("landdust", Spot::Feet)]);
    assert_eq!(named(&t.absorb), [("heal", Spot::Feet)]);
    let arrow = &t.flights[&WeaponKind::Bow];
    assert_eq!(
        (arrow.sheet.as_str(), arrow.rows, arrow.ms),
        ("arrow", (0, 4), 200)
    );
    assert_eq!(t.flights.len(), 1);
}

#[test]
fn the_sheets_carry_the_packs_numbers_and_play_at_full_only() {
    let t = game();
    let spark = &t.sheets["spark"];
    assert_eq!(spark.book.image, None);
    assert_eq!(
        (spark.book.frame_px, spark.book.anchor),
        ((64, 64), (32, 32))
    );
    // A dense shower of sparks: 12 frames of 50 ms, three takes.
    let clips = &spark.book.clips;
    assert_eq!(
        clips.iter().map(|c| c.frames.len()).collect::<Vec<_>>(),
        [12, 12, 12]
    );
    assert!(clips.iter().flat_map(|c| &c.frames).all(|f| f.ms == 50));
    assert_eq!(spark.book.length_ms(0), 600);
    assert!(
        t.sheets["arrow"]
            .book
            .clips
            .iter()
            .all(|c| c.repeat == Repeat::Loop)
    );
    assert_eq!(spark.glyph.marks, "*+");
    for (name, motion) in moving_rows(&t) {
        assert_eq!(motion.drawn(GraphicsTier::Full), Drawn::Moving, "{name}");
        for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
            assert_eq!(motion.drawn(tier), Drawn::Still(Show::Nothing), "{name}");
        }
    }
    assert_eq!(moving_rows(&t).len(), 11);
}

#[test]
fn a_table_naming_a_sheet_or_row_it_hasnt_is_refused() {
    let source = r#"(
        sheets: {
            "a": (frames: (image: "a.png", frame_px: (8, 8), ms: 50, anchor: (4, 4), rows: [2]),
                  glyph: (marks: "*", color: "white"), motion: ()),
        },
        weapons: {Sword: [(sheet: "b", at: Edge)]},
        spells: {},
        flights: {Bow: (sheet: "a", rows: (0, 4), ms: 100)},
        crit: [], miss: [], absorb: [(sheet: "a", at: Feet)],
    )"#;
    let errors = from_source("t.ron", source, &ImageTable::default()).expect_err("refused");
    let texts: Vec<String> = errors.iter().map(|e| format!("{e}")).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts[0].contains("no sheet \"b\""), "{texts:?}");
    assert!(texts[1].contains("sheet \"a\": no row 4"), "{texts:?}");
    let bad_sheet = source.replace("ms: 50", "ms: 0").replace("\"b\"", "\"a\"");
    let errors = from_source("t.ron", &bad_sheet, &ImageTable::default()).expect_err("refused");
    let texts: Vec<String> = errors.iter().map(|e| format!("{e}")).collect();
    assert!(texts[0].contains("sheet \"a\": frame_px, ms"), "{texts:?}");
}
