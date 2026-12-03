//! How a unit looks on the Playdate's map, through the one-bit renderer.

use trpg_core::{Faction, Pos};

use super::*;
use crate::map_view::playdate::tests::{
    blank, c, p, painted, pd_ctx, plains, shown, tile_pixels, unit, white_at,
};
use crate::map_view::scene::range;
use crate::onebit::is_white;

/// `u` painted on plains, on tile (1, 1): cells (3, 1) and (4, 1), pixels
/// 24..40 × 16..32.
fn on_plains(u: UnitView) -> GlyphBuffer {
    let ctx = pd_ctx();
    let mut scene = plains(&ctx);
    scene.push_unit(u.at(p(1, 1)));
    painted(&ctx, &scene)
}

const CELL: (i32, i32) = (3, 1);
const TILE: PxRect = Rect::new(24, 16, 16, 16);

fn cells(buf: &GlyphBuffer) -> (Cell, Cell) {
    (*buf.get(3, 1).unwrap(), *buf.get(4, 1).unwrap())
}

#[test]
fn each_side_has_its_look() {
    let inks = Inks::of(&pd_ctx().palette);
    let look = |faction, acted| {
        let mut u = unit(faction, p(0, 0));
        u.acted = acted;
        look(&u, &inks)
    };
    let solid = |tile, letters| Look {
        tile: Some(c(tile)),
        letters: c(letters),
        outline: None,
    };
    assert_eq!(look(Faction::Player, false), solid("text", "panel_bg"));
    assert_eq!(
        look(Faction::Enemy, false),
        solid("window_text_off", "map_enemy_letters")
    );
    // A beast's own look (1095): white-edged letters on a dark grey tile,
    // apart from an enemy's grey one and from yours.
    let beast = look(Faction::Beast, false);
    assert_eq!(beast, solid("map_beast_tile", "map_enemy_letters"));
    assert_ne!(beast.tile, look(Faction::Enemy, false).tile);
    assert_ne!(beast.tile, look(Faction::Player, false).tile);
    let acted = Look {
        tile: Some(c("panel_bg")),
        letters: c("text"),
        outline: Some(c("text")),
    };
    for faction in [
        Faction::Player,
        Faction::Enemy,
        Faction::Ally,
        Faction::Neutral,
        Faction::Beast,
    ] {
        assert_eq!(look(faction, true), acted, "{faction:?}");
    }
    let letters = Look {
        tile: None,
        letters: c("map_enemy_letters"),
        outline: None,
    };
    assert_eq!(look(Faction::Ally, false), letters);
    assert_eq!(look(Faction::Neutral, false), letters);
    // On no side, on a conversation's place (0738): the letters alone.
    for faction in [Faction::Player, Faction::Enemy, Faction::Beast] {
        let u = unit(faction, p(0, 0)).on_no_side();
        assert_eq!(super::look(&u, &inks), letters, "{faction:?}");
    }
}

/// Your unit: the letters white in a solid black tile, its HP line white.
#[test]
fn your_unit_is_white_letters_in_a_black_tile() {
    let buf = on_plains(unit(Faction::Player, Pos::new(0, 0)));
    let (white, black) = (c("panel_bg"), c("text"));
    assert_eq!(
        cells(&buf),
        (Cell::new('B', white, black), Cell::new('r', white, black))
    );
    let frame = shown(&buf);
    for ((x, y), ink, _) in tile_pixels(['B', 'r'], CELL) {
        let hp = y >= 30 && (25..39).contains(&x);
        assert_eq!(is_white(&frame, x, y), ink || hp, "({x}, {y})");
    }
}

/// An enemy: the letters on a grey (50% checker) tile, each with a white
/// edge, its HP line black along the bottom.
#[test]
fn an_enemy_is_white_edged_letters_on_a_grey_tile() {
    let buf = on_plains(unit(Faction::Enemy, Pos::new(0, 0)));
    let (edged, grey) = (c("map_enemy_letters"), c("window_text_off"));
    assert_eq!(
        cells(&buf),
        (Cell::new('B', edged, grey), Cell::new('r', edged, grey))
    );
    let frame = shown(&buf);
    for ((x, y), ink, near) in tile_pixels(['B', 'r'], CELL) {
        let hp = y >= 30 && (25..39).contains(&x);
        let white = !ink && !hp && (near || white_at("window_text_off", x, y));
        assert_eq!(is_white(&frame, x, y), white, "({x}, {y})");
    }
}

/// A unit that has acted: an outline round black letters on white.
#[test]
fn a_unit_that_has_acted_is_outlined() {
    for faction in [Faction::Player, Faction::Enemy] {
        let mut u = unit(faction, Pos::new(0, 0));
        u.acted = true;
        let buf = on_plains(u);
        let (white, black) = (c("panel_bg"), c("text"));
        assert_eq!(
            cells(&buf),
            (Cell::new('B', black, white), Cell::new('r', black, white))
        );
        let sides: Vec<Overlay> = buf
            .overlays()
            .into_iter()
            .filter(|o| o.layer == Layer::Under)
            .collect();
        let side = |x, y, w, h| Overlay::new(Rect::new(x, y, w, h), black, Layer::Under);
        assert_eq!(
            sides,
            [
                side(24, 16, 16, 1),
                side(24, 31, 16, 1),
                side(24, 16, 1, 16),
                side(39, 16, 1, 16),
            ]
        );
        let frame = shown(&buf);
        for ((x, y), ink, _) in tile_pixels(['B', 'r'], CELL) {
            let edge = x == 24 || x == 39 || y == 16 || y >= 30;
            assert_eq!(
                is_white(&frame, x, y),
                !ink && !edge,
                "{faction:?} ({x}, {y})"
            );
        }
    }
}

/// Allies and neutral units (none in Chapter 1): their letters alone, with
/// a white edge, on the terrain and whatever range is on it.
#[test]
fn allies_and_neutral_units_are_their_letters_alone() {
    let ctx = pd_ctx();
    for faction in [Faction::Ally, Faction::Neutral] {
        let mut scene = plains(&ctx);
        scene.tint([p(1, 1)], crate::map_view::range::MOVE);
        scene.push_unit(unit(faction, p(1, 1)));
        let buf = painted(&ctx, &scene);
        let (edged, dots) = (c("map_enemy_letters"), c("move_range"));
        assert_eq!(
            cells(&buf),
            (Cell::new('B', edged, dots), Cell::new('r', edged, dots))
        );
    }
}

/// The HP line: along the bottom of the tile, a pixel in from each side, as
/// long as the HP left; none for someone who isn't fighting. An enemy's is
/// black with the HP lost white; yours is in its letters' ink with the HP
/// lost dithered grey (Nick, 1037).
#[test]
fn the_hp_line_is_as_long_as_the_hp_left() {
    use Faction::{Ally, Beast, Enemy, Neutral, Player};
    let (black, white, grey) = (c("text"), c("panel_bg"), c("window_text_off"));
    let line = |faction, hp: (i32, i32), acted: bool, sided: bool| {
        let mut u = unit(faction, Pos::new(0, 0));
        (u.hp, u.acted, u.sided) = (hp, acted, sided);
        let buf = on_plains(u);
        buf.overlays()
            .into_iter()
            .filter(|o| o.layer == Layer::Over)
            .map(|o| (o.rect, o.color))
            .collect::<Vec<_>>()
    };
    let bar = |x, w, color| (Rect::new(x, 30, w, 2), color);
    for side in [Enemy, Neutral, Beast] {
        assert_eq!(line(side, (30, 30), false, true), [bar(25, 14, black)]);
        assert_eq!(
            line(side, (15, 30), false, true),
            [bar(25, 7, black), bar(32, 7, white)]
        );
        assert_eq!(line(side, (0, 30), false, true), [bar(25, 14, white)]);
        assert_eq!(
            line(side, (15, 30), false, false),
            [] as [(shuyi_ui::frame::Rect, shuyi_ui::frame::Rgb); 0]
        );
    }
    assert_eq!(line(Player, (30, 30), false, true), [bar(25, 14, white)]);
    assert_eq!(
        line(Player, (15, 30), false, true),
        [bar(25, 7, white), bar(32, 7, grey)]
    );
    assert_eq!(line(Player, (0, 30), false, true), [bar(25, 14, grey)]);
    assert_eq!(
        line(Player, (15, 30), false, false),
        [] as [(shuyi_ui::frame::Rect, shuyi_ui::frame::Rgb); 0]
    );
    // Once it has acted: black letters, so a black line.
    assert_eq!(
        line(Player, (15, 30), true, true),
        [bar(25, 7, black), bar(32, 7, grey)]
    );
    // An ally (none in Chapter 1): as yours, in its letters' ink.
    let edged = c("map_enemy_letters");
    assert_eq!(
        line(Ally, (15, 30), false, true),
        [bar(25, 7, edged), bar(32, 7, grey)]
    );
    // On your black tile the HP lost shows as grey dots.
    let mut hurt = unit(Player, Pos::new(0, 0));
    hurt.hp = (15, 30);
    let frame = shown(&on_plains(hurt));
    assert!(is_white(&frame, 31, 31) && is_white(&frame, 25, 30));
    for (x, y) in [(32, 30), (33, 30), (38, 31), (39, 31)] {
        let dots = x < 39 && white_at("window_text_off", x, y);
        assert_eq!(is_white(&frame, x, y), dots, "({x}, {y})");
    }
}

/// A unit a battle note is about, or one a blow just landed on, is
/// flipped; a falling unit is gone past the middle of its fall.
#[test]
fn a_picked_out_or_struck_unit_is_flipped_and_a_fallen_one_gone() {
    let invert = |u: UnitView| {
        on_plains(u)
            .overlays()
            .into_iter()
            .filter(|o| o.color == c("cursor"))
            .map(|o| o.rect)
            .collect::<Vec<_>>()
    };
    let base = unit(Faction::Enemy, Pos::new(0, 0));
    assert_eq!(invert(base.clone()), [] as [shuyi_ui::frame::Rect; 0]);
    assert_eq!(invert(base.clone().highlighted(true)), [TILE]);
    for (flash, flipped) in [(0.5, true), (1.0, true), (0.49, false), (f32::NAN, false)] {
        let struck = UnitView {
            flash,
            ..base.clone()
        };
        assert_eq!(!invert(struck).is_empty(), flipped, "{flash}");
    }
    let ctx = pd_ctx();
    let plain = painted(&ctx, &plains(&ctx));
    for (fade, gone) in [(0.5, true), (2.0, true), (0.49, false), (f32::NAN, false)] {
        let buf = on_plains(base.clone().fading(fade));
        assert_eq!(buf == plain, gone, "{fade}");
    }
}

/// A label of one letter still fills the tile; one of three shows two.
#[test]
fn a_short_label_still_fills_its_tile() {
    let mut u = unit(Faction::Player, Pos::new(0, 0));
    u.label = "B".into();
    let (white, black) = (c("panel_bg"), c("text"));
    assert_eq!(cells(&on_plains(u.clone())).1, Cell::new(' ', white, black));
    u.label = "Bri".into();
    assert_eq!(cells(&on_plains(u)).1, Cell::new('r', white, black));
}

/// A unit's items are clipped: here to the tile's left 12 pixels.
#[test]
fn a_units_items_are_clipped() {
    let ctx = pd_ctx();
    let inks = Inks::of(&ctx.palette);
    let mut u = unit(Faction::Enemy, Pos::new(0, 0));
    u.acted = true;
    u.hp = (15, 30);
    u.highlight = true;
    let mut buf = blank();
    let clip = Rect::new(0, 0, 20, 16);
    draw_unit(&mut buf, &ctx.palette, &inks, &u, (1, 0), clip, None);
    let rects: Vec<Rect> = buf.overlays().iter().map(|o| o.rect).collect();
    let r = Rect::new;
    // Top, bottom, left (no right side); the HP left and lost; the flip.
    assert_eq!(
        rects,
        [
            r(8, 0, 12, 1),
            r(8, 15, 12, 1),
            r(8, 0, 1, 16),
            r(9, 14, 7, 2),
            r(16, 14, 4, 2),
            r(8, 0, 12, 16),
        ]
    );
}

/// A unit on the seize point (0488): its tile two pixels in from each
/// side, with a ring of the point's mark (vertical lines) round it.
#[test]
fn a_unit_on_the_seize_point_keeps_a_ring_of_its_mark() {
    let ctx = pd_ctx();
    for faction in [Faction::Player, Faction::Enemy] {
        let mut scene = plains(&ctx);
        scene.push_unit(unit(faction, p(1, 1)));
        scene.tint([p(1, 1)], range::SEIZE);
        let buf = painted(&ctx, &scene);
        let tile = look(&unit(faction, p(1, 1)), &Inks::of(&ctx.palette))
            .tile
            .unwrap();
        assert_eq!(cells(&buf).0.bg, c("seize_point"), "{faction:?}");
        let inner = Overlay::new(Rect::new(26, 18, 12, 12), tile, Layer::Under);
        assert!(buf.overlays().contains(&inner), "{faction:?}");
        let frame = shown(&buf);
        for ((x, y), ink, near) in tile_pixels(['B', 'r'], CELL) {
            let ring = !(26..38).contains(&x) || !(18..30).contains(&y);
            let hp = y >= 30 && (25..39).contains(&x);
            if ring && !ink && !near && !hp {
                let want = white_at("seize_point", x, y);
                assert_eq!(is_white(&frame, x, y), want, "{faction:?} ({x}, {y})");
            }
        }
    }
    // Off the point, no ring.
    let buf = on_plains(unit(Faction::Enemy, Pos::new(0, 0)));
    assert_eq!(cells(&buf).0.bg, c("map_enemy_tile"));
}
