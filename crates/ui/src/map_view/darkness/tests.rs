//! Tests of how the skins paint a dark floor (ticket 1278): a test of a
//! look, so it reads cells, colours and items.

use super::*;
use crate::glyph_buffer::{Item, Paint};
use crate::map_view::MapSkin;
use crate::map_view::sprite::tests::{p, painted, plains, skin};
use crate::screen::tests::ctx;

/// [`plains`] with (2, 0) and (2, 1) unlit, eyes on (2, 1), and (0, 1)
/// glowing strongly.
fn dark_plains(c: &Ctx) -> MapScene {
    let mut scene = plains(c);
    scene.tint([p(2, 0), p(2, 1)], dark::UNLIT);
    scene.tint([p(2, 1)], dark::EYES);
    scene.tint([p(0, 1)], dark::GLOW[2]);
    scene
}

/// The colours of the two cells of tile `(dx, dy)` of a glyph map painted
/// at (2, 1).
fn cells(buf: &GlyphBuffer, dx: i32, dy: i32) -> [Cell; 2] {
    let x = 2 + dx * TILE_W_CELLS;
    [0, 1].map(|i| *buf.get(x + i, 1 + dy).unwrap())
}

#[test]
fn the_layers_come_off_the_scene_and_a_lit_scene_has_none() {
    let c = ctx();
    let mut scene = dark_plains(&c);
    let night = Night::take(&mut scene).unwrap();
    assert!(scene.ranges.is_empty());
    assert_eq!(night.unlit, [p(2, 0), p(2, 1)].into_iter().collect());
    assert_eq!(night.eyes, [p(2, 1)]);
    assert_eq!(night.glow, [vec![], vec![], vec![p(0, 1)]]);
    assert_eq!(Night::take(&mut plains(&c)), None);
}

#[test]
fn the_glyph_look_washes_an_unlit_tile_towards_navy_and_draws_open_eyes() {
    let c = ctx();
    let skin = MapSkin::glyph();
    let lit = painted(&c, &skin, &plains(&c));
    let mut scene = dark_plains(&c);
    // At a moment the eyes on (2, 1) are open.
    scene.clock_ms = (0..20_000).find(|&t| eyes_open(p(2, 1), t)).unwrap();
    let dark = painted(&c, &skin, &scene);
    // The unlit tile beside a lit one: on the light's edge, its colours
    // shaded by the `dark_edge` light, darker and bluer.
    let edge = c.game.content.lighting.get(UNLIT.1).unwrap();
    let shade = |c: Rgb| Rgb::from(edge.apply([c.r, c.g, c.b]));
    let [before, after] = [cells(&lit, 2, 0)[0], cells(&dark, 2, 0)[0]];
    assert_eq!(after.bg, shade(before.bg));
    assert_eq!(after.fg, shade(before.fg));
    assert!(after.fg.r < before.fg.r && after.fg.b > after.fg.r / 2);
    // A lit tile is as it was.
    assert_eq!(cells(&dark, 0, 0), cells(&lit, 0, 0));
    // The eyes: a pair of eye glyphs in their colour.
    let eyes = c.palette.get(UiColor::TextHighlight);
    for cell in cells(&dark, 2, 1) {
        assert_eq!((cell.glyph, cell.fg), (EYE, eyes));
    }
    // The glowing tile is redder than it was.
    let glow = cells(&dark, 0, 1)[0].bg;
    assert!(glow.r > cells(&lit, 0, 1)[0].bg.r);
}

#[test]
fn eyes_blink_on_beats_of_their_own() {
    let shut = |pos| {
        (0..20_000u64)
            .step_by(50)
            .filter(|&t| !eyes_open(pos, t))
            .count()
    };
    let (a, b) = (shut(p(2, 1)), shut(p(5, 7)));
    // Each is shut part of the time, open most of it.
    for n in [a, b] {
        assert!(n > 0 && n < 400 / 2, "{n}");
    }
    let open_at = |pos| {
        (0..400u64)
            .map(|i| eyes_open(pos, i * 50))
            .collect::<Vec<_>>()
    };
    assert_ne!(open_at(p(2, 1)), open_at(p(5, 7)));
}

#[test]
fn the_playdate_fills_an_unlit_tile_with_its_dither() {
    let c = ctx();
    let lit = painted(&c, &MapSkin::playdate(), &plains(&c));
    // Two tiles across show beside the map's side cells: (1, 0) unlit.
    let mut scene = plains(&c);
    scene.tint([p(1, 0)], dark::UNLIT);
    let dark = painted(&c, &MapSkin::playdate(), &scene);
    // The Playdate palette's dither; the PC's has none, and falls back.
    let unlit = c
        .palette
        .lookup("map_unlit")
        .unwrap_or_else(|| c.palette.get(UiColor::Black));
    let filled = |buf: &GlyphBuffer| {
        (0..32)
            .flat_map(|y| (0..100).map(move |x| (x, y)))
            .filter(|&(x, y)| buf.get(x, y).is_some_and(|c| c.bg == unlit))
            .count()
    };
    assert_eq!(filled(&lit), 0);
    assert_eq!(filled(&dark), 2);
}

#[test]
fn the_picture_look_draws_the_ground_again_in_the_dark_light() {
    let c = ctx();
    let s = skin(&c);
    let lit = painted(&c, &s, &plains(&c));
    // Only 2 × 2 tiles of the test tileset show: (1, 1) unlit.
    let mut scene = plains(&c);
    scene.tint([p(1, 1)], dark::UNLIT);
    let dark = painted(&c, &s, &scene);
    let shaded = |buf: &GlyphBuffer| {
        buf.items()
            .iter()
            .filter(|i| matches!(i, Item::Sprite(sp) if matches!(sp.paint, Paint::Shaded(_))))
            .count()
    };
    assert_eq!(shaded(&lit), 0);
    assert!(shaded(&dark) > 0);
    let light = c.game.content.lighting.get("dark_edge").unwrap();
    assert!(
        dark.items()
            .iter()
            .any(|i| matches!(i, Item::Sprite(sp) if sp.paint == Paint::Shaded(light)))
    );
}
