//! Tests of the shared shop flow (ticket 1216) on a fake trader: the
//! dispatch, the count's ends, the special weapon's question, a line gone
//! after a trade, the sounds and the view. Each shop's own trader is
//! tested with its screen (`battle/shop/tests.rs`, `town/tests.rs`,
//! `preparations/tests.rs`).

use trpg_core::ShopKind;

use super::*;
use crate::audio::{AUDIO, AudioRequest};
use crate::screen::tests::ctx;

/// A shop over a list of wares to buy and a stock to sell, at 10 gold a
/// copy sold; a Blacksmith's one worn weapon, held by Mara.
#[derive(Debug, Clone)]
struct Fake {
    kind: ShopKind,
    items: ItemTable,
    gold: Gold,
    wares: Vec<ItemId>,
    stock: Vec<(ItemId, usize)>,
    /// What was made: the line's trade and how many.
    made: Vec<((Tab, usize), usize)>,
}

impl Fake {
    fn new(kind: ShopKind, gold: Gold, wares: &[&str], stock: &[(&str, usize)]) -> Self {
        Self {
            kind,
            items: ctx().game.content.items.clone(),
            gold,
            wares: wares.iter().map(|w| ItemId::new(w)).collect(),
            stock: stock.iter().map(|(s, n)| (ItemId::new(s), *n)).collect(),
            made: vec![],
        }
    }
}

impl ShopLines for Fake {
    type Trade = (Tab, usize);

    fn kind(&self) -> ShopKind {
        self.kind
    }

    fn items(&self) -> &ItemTable {
        &self.items
    }

    fn gold(&self) -> Gold {
        self.gold
    }

    fn rows(&self, tab: Tab) -> Vec<ShopRow<(Tab, usize)>> {
        match tab {
            Tab::Buy => buy_rows(&self.wares, &self.items, |id| {
                let i = self.wares.iter().position(|w| *w == id).unwrap_or(0);
                (Tab::Buy, i)
            })
            .into_iter()
            .map(|r| ShopRow {
                enabled: r.gold <= self.gold,
                ..r
            })
            .collect(),
            Tab::Sell => (self.stock.iter().enumerate())
                .map(|(i, (id, count))| ShopRow {
                    count: *count,
                    ..ShopRow::new((Tab::Sell, i), id, 10)
                })
                .collect(),
            Tab::Repair => vec![ShopRow {
                durability: Some((12, 20)),
                ..ShopRow::new((Tab::Repair, 0), &ItemId::new("iron_sword"), 70)
            }],
        }
    }

    fn holder(&self, _: Words<'_>, trade: &(Tab, usize)) -> Option<String> {
        (trade.0 == Tab::Repair).then(|| "Mara".to_owned())
    }
}

impl Trader for Fake {
    fn make(&mut self, row: &ShopRow<(Tab, usize)>, count: usize) -> bool {
        let (tab, i) = row.trade;
        if tab == Tab::Sell {
            self.stock[i].1 -= count;
            self.stock.retain(|(_, n)| *n > 0);
            self.gold += 10 * Gold::try_from(count).unwrap_or(0);
        } else {
            self.gold -= row.gold;
        }
        self.made.push((row.trade, count));
        true
    }
}

/// A Vendor with 1 000 gold selling a Potion, an Iron Sword and an
/// Elixir, its party holding 3 Potions and 2 Elixirs.
fn vendor() -> Fake {
    Fake::new(
        ShopKind::Vendor,
        1000,
        &["potion", "iron_sword", "elixir"],
        &[("potion", 3), ("elixir", 2)],
    )
}

/// The picker of `fake`'s shop, its list showing 5 lines.
fn picker(fake: &Fake) -> ShopPicker {
    ShopPicker::new(fake.kind, 5)
}

/// The sounds `actions` play on `picker`.
fn sounds(picker: &mut ShopPicker, fake: &mut Fake, actions: &[Action]) -> Vec<String> {
    let mut audio = AudioQueue::new(AUDIO);
    for &action in actions {
        picker.step(fake, action, &mut audio);
    }
    audio
        .take()
        .iter()
        .filter(|r| matches!(r, AudioRequest::PlaySound { .. }))
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

/// No sound.
const NONE: [&str; 0] = [];
const MOVE: &str = "menu_move";
const SELECT: &str = "menu_select";
/// Cancel's sound, which is also a refusal's.
const BACK: &str = "menu_cancel";

#[test]
fn up_and_down_move_through_the_lines_and_wrap() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::CursorUp]), [MOVE]);
    assert_eq!(p.focus(), 2);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::CursorDown]), [MOVE]);
    assert_eq!(p.focus(), 0);
    // One line: nowhere to move, no sound.
    let mut one = Fake::new(ShopKind::Vendor, 0, &["potion"], &[]);
    let mut p = picker(&one);
    assert_eq!(sounds(&mut p, &mut one, &[Action::CursorDown]), NONE);
}

#[test]
fn left_and_right_switch_tabs_and_a_blacksmith_has_one() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    sounds(&mut p, &mut fake, &[Action::CursorDown]);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::CursorLeft]), [MOVE]);
    assert_eq!((p.tab(), p.focus()), (Tab::Sell, 0));
    sounds(&mut p, &mut fake, &[Action::CursorRight]);
    assert_eq!(p.tab(), Tab::Buy);
    sounds(&mut p, &mut fake, &[Action::CursorRight]);
    assert_eq!(p.tab(), Tab::Sell);
    let mut smith = Fake::new(ShopKind::Blacksmith, 0, &[], &[]);
    let mut p = picker(&smith);
    let turns = [Action::CursorLeft, Action::CursorRight];
    assert_eq!(sounds(&mut p, &mut smith, &turns), NONE);
    assert_eq!(p.tab(), Tab::Repair);
}

#[test]
fn cancel_on_the_lists_leaves() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    let mut audio = AudioQueue::new(AUDIO);
    let step = p.step(&mut fake, Action::Cancel, &mut audio);
    assert_eq!(step, ShopStep::Leave);
    assert_eq!(audio.pending().len(), 1);
    assert_eq!(
        p.step(&mut fake, Action::Confirm, &mut audio),
        ShopStep::Stay
    );
}

#[test]
fn a_buy_is_made_at_once_and_one_that_cant_be_chosen_is_refused() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::Confirm]), [SELECT]);
    assert_eq!(fake.made, [((Tab::Buy, 0), 1)]);
    let mut broke = Fake::new(ShopKind::Vendor, 0, &["potion"], &[]);
    let mut p = picker(&broke);
    assert_eq!(sounds(&mut p, &mut broke, &[Action::Confirm]), [BACK]);
    assert_eq!(broke.made, []);
    // An empty list has nothing to choose.
    let mut empty = Fake::new(ShopKind::Vendor, 0, &[], &[]);
    let mut p = picker(&empty);
    assert_eq!(sounds(&mut p, &mut empty, &[Action::Confirm]), [BACK]);
}

/// Nick (2026-10-28): selling asks first, with up and down for how many,
/// from 1 to the copies there are.
#[test]
fn the_count_of_a_sale_stays_between_one_and_all() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    sounds(&mut p, &mut fake, &[Action::CursorRight]);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::Confirm]), [SELECT]);
    assert_eq!(p.selling(), Some(SellConfirm { line: 0, count: 1 }));
    assert_eq!(sounds(&mut p, &mut fake, &[Action::CursorDown]), NONE);
    let up = [Action::CursorUp; 3];
    assert_eq!(sounds(&mut p, &mut fake, &up), [MOVE, MOVE]);
    assert_eq!(p.selling().map(|s| s.count), Some(3));
    // Left and right do nothing; nothing is sold until Confirm.
    assert_eq!(sounds(&mut p, &mut fake, &[Action::CursorLeft]), NONE);
    assert_eq!(fake.made, []);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::Confirm]), [SELECT]);
    assert_eq!(fake.made, [((Tab::Sell, 0), 3)]);
    assert_eq!(p.selling(), None);
}

#[test]
fn cancel_on_a_sale_sells_nothing() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    let asked = [Action::CursorRight, Action::Confirm, Action::CursorUp];
    sounds(&mut p, &mut fake, &asked);
    assert_eq!(sounds(&mut p, &mut fake, &[Action::Cancel]), [BACK]);
    assert_eq!((p.selling(), fake.made.len()), (None, 0));
    // Back on the list: Confirm asks again.
    sounds(&mut p, &mut fake, &[Action::Confirm]);
    assert!(p.selling().is_some());
}

/// The last line sold out is gone, and the highlight stays on a line.
#[test]
fn a_line_sold_out_is_gone_and_the_highlight_stays_on_a_line() {
    let mut fake = vendor();
    let mut p = picker(&fake);
    let sell_all = [
        Action::CursorRight,
        Action::CursorDown,
        Action::Confirm,
        Action::CursorUp,
        Action::Confirm,
    ];
    sounds(&mut p, &mut fake, &sell_all);
    assert_eq!(fake.made, [((Tab::Sell, 1), 2)]);
    assert_eq!(fake.rows(Tab::Sell).len(), 1);
    assert_eq!(p.focus(), 0);
    let view = p.view(&ctx(), &fake, header(true));
    assert_eq!((view.lines.len(), view.focus), (1, 0));
}

/// `combat-arts.md`, *Special weapons*: selling one asks first, on No;
/// only Yes sells it, one.
#[test]
fn a_special_weapon_asks_first_on_no_and_only_yes_sells_it() {
    let mut fake = Fake::new(ShopKind::Vendor, 0, &[], &[("moonblade", 1)]);
    let mut p = picker(&fake);
    let ask = [Action::CursorRight, Action::Confirm];
    assert_eq!(sounds(&mut p, &mut fake, &ask), [MOVE, SELECT]);
    assert_eq!((p.selling_special(), p.selling()), (Some(0), None));
    // Confirm on No, and Cancel, sell nothing.
    for action in [Action::Confirm, Action::Cancel] {
        assert_eq!(sounds(&mut p, &mut fake, &[action]), [BACK], "{action:?}");
        assert_eq!(p.selling_special(), None);
        sounds(&mut p, &mut fake, &[Action::Confirm]);
    }
    assert_eq!(fake.made, []);
    // To Yes and back to No, with the question's move sound.
    let there_and_back = [Action::CursorRight, Action::CursorLeft];
    assert_eq!(sounds(&mut p, &mut fake, &there_and_back), [MOVE, MOVE]);
    let yes = [Action::CursorRight, Action::Confirm];
    assert_eq!(sounds(&mut p, &mut fake, &yes), [MOVE, SELECT]);
    assert_eq!(fake.made, [((Tab::Sell, 0), 1)]);
    assert_eq!(p.selling_special(), None);
}

/// Up from the last line of a list longer than its box keeps the first
/// line shown (1238).
#[test]
fn up_from_the_last_line_keeps_the_window() {
    let mut fake = Fake::new(ShopKind::Vendor, 0, &["potion"; 40], &[]);
    let mut p = picker(&fake);
    sounds(&mut p, &mut fake, &[Action::CursorUp]);
    assert_eq!((p.focus(), p.first_shown()), (39, 35));
    sounds(&mut p, &mut fake, &[Action::CursorUp, Action::CursorUp]);
    assert_eq!((p.focus(), p.first_shown()), (37, 35));
}

fn header(standalone: bool) -> ShopHeader {
    ShopHeader {
        name: "Millbrook".into(),
        empty: "battle.shop.empty",
        standalone,
    }
}

#[test]
fn the_view_shows_the_shop_its_lines_and_the_gold() {
    let c = ctx();
    let fake = vendor();
    let view = picker(&fake).view(&c, &fake, header(true));
    assert_eq!((&*view.shop, &*view.gold), ("Vendor", "Gold 1 000"));
    assert_eq!((view.unit.as_str(), view.tabs.len()), ("Millbrook", 2));
    let potion = &view.lines[0];
    assert_eq!(
        (&*potion.name, &*potion.detail),
        ("Potion", "Restore 20 HP")
    );
    let sword = &view.lines[1].detail;
    assert!(sword.starts_with("20/20  E  Mt 5"), "{sword}");
    assert_eq!(view.help.plain(), c.text_with(HELP, &[]));
    // On the Sell tab a count past one is named.
    let mut p = picker(&fake);
    p.tab = 1;
    let view = p.view(&c, &fake, header(true));
    let names: Vec<_> = view.lines.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Potion ×3", "Elixir ×2"]);
}

/// A Repair line says whose weapon it mends when the trader names it, and
/// a Blacksmith's help line has no tabs to switch.
#[test]
fn a_repair_line_names_the_holder() {
    let c = ctx();
    let smith = Fake::new(ShopKind::Blacksmith, 0, &[], &[]);
    let view = picker(&smith).view(&c, &smith, header(true));
    assert_eq!(view.lines[0].detail, "12/20 → 20/20  Mara");
    assert_eq!(view.help.plain(), c.text_with(HELP_ONE_TAB, &[]));
}

/// A specialty store dims what it won't take, saying why in place of
/// the price and the numbers.
#[test]
fn a_specialty_store_says_why_it_refuses() {
    let c = ctx();
    let tailor = Fake::new(ShopKind::Tailor, 0, &[], &[("potion", 2)]);
    let mut p = picker(&tailor);
    p.tab = 1;
    let line = &p.view(&c, &tailor, header(true)).lines[0];
    let why = "The Tailor buys only cloth and leather armor.";
    assert_eq!((&*line.gold, &*line.detail, line.enabled), ("", why, false));
}

#[test]
fn the_questions_show_with_their_help_lines() {
    let c = ctx();
    let mut fake = vendor();
    let mut p = picker(&fake);
    sounds(
        &mut p,
        &mut fake,
        &[Action::CursorRight, Action::Confirm, Action::CursorUp],
    );
    let view = p.view(&c, &fake, header(true));
    let sell = view.selling.expect("asked");
    assert_eq!(sell.question, "Sell Potion?");
    assert_eq!((sell.count, sell.max, &*sell.gold), (2, 3, "For 20 gold"));
    assert_eq!(view.help.plain(), c.text_with(HELP_SELL, &[]));
    assert_eq!(p.asking_help(), Some(HELP_SELL));
    let mut fake = Fake::new(ShopKind::Vendor, 0, &[], &[("moonblade", 1)]);
    let mut p = picker(&fake);
    sounds(&mut p, &mut fake, &[Action::CursorRight, Action::Confirm]);
    let view = p.view(&c, &fake, header(true));
    let ask = view.special.expect("asked");
    assert_eq!(
        ask.text,
        "Sell Moonblade for 10? No shop sells it, so it can't be bought back."
    );
    let answers: Vec<_> = ask.answers.iter().map(|a| a.label.as_str()).collect();
    assert_eq!((answers, ask.focused()), (vec!["No", "Yes"], Some(false)));
    assert_eq!(p.asking_help(), Some(HELP_SPECIAL));
    // Inside another screen, the shop shows no help line of its own.
    let inside = p.view(&c, &fake, header(false));
    assert!(inside.help.plain().is_empty() && inside.debug_hint.is_none());
}

#[test]
fn gold_is_shown_with_its_thousands_apart() {
    assert_eq!(gold_text(0), "0");
    assert_eq!(gold_text(999), "999");
    assert_eq!(gold_text(1250), "1 250");
    assert_eq!(gold_text(1_000_000), "1 000 000");
}

/// Each specialty store names its goods when it refuses an item; the
/// other shops give no reason.
#[test]
fn each_specialty_store_says_what_it_buys() {
    let c = ctx();
    let reason = |kind| wont_take_key(kind).map(|k| c.text(k).to_owned());
    assert_eq!(
        reason(ShopKind::Alchemist).as_deref(),
        Some("The Alchemist buys only consumables.")
    );
    assert_eq!(
        reason(ShopKind::Tailor).as_deref(),
        Some("The Tailor buys only cloth and leather armor.")
    );
    for kind in [
        ShopKind::Armoury,
        ShopKind::Vendor,
        ShopKind::Blacksmith,
        ShopKind::Basic,
    ] {
        assert_eq!(reason(kind), None, "{kind:?}");
    }
    assert_eq!(c.text(kind_key(ShopKind::Alchemist)), "Alchemist");
    assert_eq!(Tab::of(ShopKind::Alchemist), [Tab::Buy, Tab::Sell]);
}

/// `stat_line` of a weapon, each armour weight class and an accessory.
#[test]
fn stat_line_names_every_number_of_an_item() {
    let c = ctx();
    let items = &c.game.content.items;
    let line = |id: &str| stat_line(c.words(), items.get(&ItemId::new(id)).expect(id));
    assert_eq!(line("steel_bow"), "D  Mt 9  Hit 70  Crit 0  Rng 2  Wt 5");
    assert_eq!(line("linen_robe"), "Cloth  Res +4  Wt 0");
    assert_eq!(line("leather_vest"), "Leather  Def +2  Res +2  Wt 1");
    assert_eq!(line("chain_mail"), "Chain  Def +4  Res +1  Wt 3");
    assert_eq!(line("iron_plate"), "Plate  Def +8  Res -3  Wt 6");
    assert_eq!(line("speed_ring"), "Spd +2");
    assert_eq!(line("potion"), "Restore 20 HP");
}
