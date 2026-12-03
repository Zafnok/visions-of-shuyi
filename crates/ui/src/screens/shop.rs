//! The shop flow the three shops share (ticket 1216): the battle's on-map
//! shop (0409, [`battle::shop`](super::battle::shop)), the Preparations
//! screen's Shop tab (0443, [`preparations::shop`](super::preparations::shop))
//! and a town's shop (1007, [`town`](super::town)).
//!
//! A [`ShopPicker`] holds what the player is doing in the shop: its tab, the
//! highlighted line, the sale being asked about. It reads the lines from a
//! [`Trader`] and hands it each trade chosen; where a trade goes is the
//! trader's (the battle collects them into one command, Preparations and a
//! town make them at once). The picker plays its menu sounds on the
//! [`AudioQueue`] it is handed, as [`Ask::handle`] does, and builds the
//! [`ShopScreenView`] the shop skins paint (ADR-0054).
//!
//! - Up and down move the highlight (wrapping), left and right the tab,
//!   Confirm makes the trade, Cancel leaves ([`ShopStep::Leave`]).
//! - A Sell line asks first (Nick, 2026-10-28, `weapons-and-items.md`):
//!   up and down set how many to sell (1 up to the copies there are),
//!   Confirm sells them and Cancel sells nothing ([`SellConfirm`]).
//! - A special weapon (`combat-arts.md`, *Special weapons*) asks instead
//!   whether to sell it at all, for no shop sells it: `Sell Moonblade for
//!   1500? No shop sells it, so it can't be bought back.`, with No and Yes,
//!   the cursor on No. Only Yes sells it; No and Cancel go back.
//! - A line that can't be chosen is dimmed; an item a specialty store won't
//!   take says why in place of what it is (0320).

use crate::prelude::*;
use shuyi_ui::text::{StyledText, ToArg};

use trpg_core::{
    ArmourWeight, Gold, ItemDef, ItemId, ItemTable, ShopKind, Stock, StockItem, WeaponDef,
    WeaponInstance, sell_price,
};

use super::battle::info::{bonus_text, range_text};
use super::battle::items::effect_text;
use super::battle::view::{SellConfirmView, ShopLineView, ShopScreenView};
use crate::audio::{AudioQueue, MenuSound};
use crate::input::Action;
use crate::screen::Ctx;
use crate::widgets::{Ask, AskView, ListCursor, wrap_step};
use crate::words::Words;

/// Text key of the help line while it is open, for a shop with tabs.
pub const HELP: &str = "battle.shop.help";

/// Text key of the help line for a shop with one tab (a Blacksmith).
pub const HELP_ONE_TAB: &str = "battle.shop.help_one";

/// Text key of the help line while a sale is asked about.
pub const HELP_SELL: &str = "battle.shop.help_sell";

/// Text key of the help line while the sale of a special weapon is asked
/// about.
pub const HELP_SPECIAL: &str = "battle.shop.help_special";

/// Text key of the question before selling a special weapon.
pub const SELL_SPECIAL: &str = "battle.shop.sell_special";

/// A tab of a shop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// What the shop sells.
    Buy,
    /// What the party could sell.
    Sell,
    /// The party's worn weapons (a Blacksmith).
    Repair,
}

impl Tab {
    /// The tabs a shop of `kind` has.
    pub fn of(kind: ShopKind) -> &'static [Tab] {
        match kind {
            ShopKind::Armoury | ShopKind::Vendor | ShopKind::Alchemist | ShopKind::Tailor => {
                &[Tab::Buy, Tab::Sell]
            }
            ShopKind::Blacksmith => &[Tab::Repair],
            ShopKind::Basic => &[Tab::Buy, Tab::Sell, Tab::Repair],
        }
    }

    /// The key of its name.
    pub fn key(self) -> &'static str {
        match self {
            Tab::Buy => "battle.shop.buy",
            Tab::Sell => "battle.shop.sell",
            Tab::Repair => "battle.shop.repair",
        }
    }
}

/// The key of the name of a shop of `kind`.
pub fn kind_key(kind: ShopKind) -> &'static str {
    match kind {
        ShopKind::Armoury => "battle.shop.armoury",
        ShopKind::Vendor => "battle.shop.vendor",
        ShopKind::Blacksmith => "battle.shop.blacksmith",
        ShopKind::Basic => "battle.shop.basic",
        ShopKind::Alchemist => "battle.shop.alchemist",
        ShopKind::Tailor => "battle.shop.tailor",
    }
}

/// The key of why a shop of `kind` won't take an item, for a specialty
/// store; `None` for the others.
pub fn wont_take_key(kind: ShopKind) -> Option<&'static str> {
    match kind {
        ShopKind::Alchemist => Some("battle.shop.wont_take.alchemist"),
        ShopKind::Tailor => Some("battle.shop.wont_take.tailor"),
        _ => None,
    }
}

/// `1 250`: gold with its thousands apart.
pub fn gold_text(gold: Gold) -> String {
    let digits = gold.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(d);
    }
    out
}

/// The uses a new copy of `def` has, `(max, max)`, if it is a weapon.
pub fn new_uses(def: &ItemDef) -> Option<(u32, u32)> {
    match def {
        ItemDef::Weapon(w) => Some((w.durability, w.durability)),
        _ => None,
    }
}

/// A line of what `def` is (ticket 0486): a weapon's rank and numbers
/// (`E  Mt 5  Hit 90 …  Wt 2`), an armour's weight class, bonuses and
/// weight (`Leather  Def +2  Res +2  Wt 1`), an accessory's bonuses,
/// what a consumable does.
pub fn stat_line(words: Words<'_>, def: &ItemDef) -> String {
    match def {
        ItemDef::Weapon(w) => {
            let numbers = words.text_with(
                "battle.info.weapon_numbers",
                &[
                    ("might", &w.might),
                    ("hit", &w.hit),
                    ("crit", &w.crit),
                    ("range", &range_text(w.min_range, w.max_range)),
                    ("weight", &w.weight),
                ],
            );
            format!("{:?}  {numbers}", w.rank)
        }
        ItemDef::Armour(a) => [
            words.text(armour_class_key(a.weight_class)).to_owned(),
            bonus_text(words, &a.bonus),
            words.text_with("battle.info.armour_weight", &[("weight", &a.weight)]),
        ]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("  "),
        ItemDef::Accessory(a) => bonus_text(words, &a.bonus),
        ItemDef::Consumable(c) => effect_text(words, c.effect),
        ItemDef::Seal(_) => String::new(),
    }
}

/// Text key of an armour weight class's name (`Leather`).
fn armour_class_key(class: ArmourWeight) -> &'static str {
    match class {
        ArmourWeight::Cloth => "battle.info.armour_class.cloth",
        ArmourWeight::Leather => "battle.info.armour_class.leather",
        ArmourWeight::Chain => "battle.info.armour_class.chain",
        ArmourWeight::Plate => "battle.info.armour_class.plate",
    }
}

/// One line of a tab: what choosing it does, on what and for how much.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopRow<T> {
    /// What Confirm does, as the trader makes it.
    pub trade: T,
    /// The item.
    pub item: ItemId,
    /// How many of it there are (copies sold as one line).
    pub count: usize,
    /// Its price, sell price or repair cost.
    pub gold: Gold,
    /// A weapon's durability left and its full durability.
    pub durability: Option<(u32, u32)>,
    /// Whether it can be chosen now.
    pub enabled: bool,
}

impl<T> ShopRow<T> {
    /// A line of `trade` on one `item` for `gold`, enabled until checked.
    pub fn new(trade: T, item: &ItemId, gold: Gold) -> Self {
        Self {
            trade,
            item: item.clone(),
            count: 1,
            gold,
            durability: None,
            enabled: true,
        }
    }
}

/// The Buy lines of a shop with `stock`: each item at its price, a weapon
/// with the uses a new one has.
pub fn buy_rows<T>(
    stock: &[ItemId],
    items: &ItemTable,
    trade: impl Fn(ItemId) -> T,
) -> Vec<ShopRow<T>> {
    stock
        .iter()
        .filter_map(|id| {
            let def = items.get(id)?;
            Some(ShopRow {
                durability: new_uses(def),
                ..ShopRow::new(trade(id.clone()), id, def.price())
            })
        })
        .collect()
}

/// The Sell lines of the party's `stock` at a shop of `kind`: its weapons,
/// each copy a line with its durability, then its other items with how
/// many there are. Seals are never listed: no shop buys them.
pub fn stock_sales<T>(
    stock: &Stock,
    items: &ItemTable,
    kind: ShopKind,
    trade: impl Fn(StockItem) -> T,
) -> Vec<ShopRow<T>> {
    let weapons = stock.weapons.iter().enumerate().filter_map(|(i, copy)| {
        let def = items.weapon(&copy.def)?;
        let gold = sell_price(kind, items.get(&copy.def)?);
        Some(ShopRow {
            durability: Some((copy.durability_left, def.durability)),
            ..ShopRow::new(trade(StockItem::Weapon(i)), &copy.def, gold)
        })
    });
    let others = stock.items.iter().filter_map(|(id, count)| {
        let def = items.get(id).filter(|d| !matches!(d, ItemDef::Seal(_)))?;
        Some(ShopRow {
            count: usize::try_from(*count).unwrap_or(usize::MAX),
            ..ShopRow::new(
                trade(StockItem::Item(id.clone())),
                id,
                sell_price(kind, def),
            )
        })
    });
    weapons.chain(others).collect()
}

/// The Repair line of `copy`, made by `trade`, if it lost durability.
pub fn repair_row<T>(items: &ItemTable, copy: &WeaponInstance, trade: T) -> Option<ShopRow<T>> {
    let def = items.weapon(&copy.def)?;
    (copy.durability_left < def.durability).then(|| ShopRow {
        durability: Some((copy.durability_left, def.durability)),
        ..ShopRow::new(trade, &copy.def, trpg_core::repair_cost(def, copy))
    })
}

/// What a shop's lines read: the shop and the party as they are now. A
/// view needs only this; a [`Trader`] makes the trades too.
pub trait ShopLines {
    /// What a line does.
    type Trade: Clone;

    /// The shop's kind: its tabs, its name, what it takes.
    fn kind(&self) -> ShopKind;

    /// The item table the lines' items are in.
    fn items(&self) -> &ItemTable;

    /// The party's gold, after what was traded.
    fn gold(&self) -> Gold;

    /// The lines of `tab`, each enabled if it can be made now.
    fn rows(&self, tab: Tab) -> Vec<ShopRow<Self::Trade>>;

    /// Whose weapon a Repair line of `trade` mends, in `words`, if the
    /// shop names it (the battle's shop mends only the unit's own).
    fn holder(&self, words: Words<'_>, trade: &Self::Trade) -> Option<String> {
        let _ = (words, trade);
        None
    }
}

/// Where a shop's trades go: the battle's visit, the Preparations or the
/// campaign. The [`ShopPicker`] reads its lines and hands it each trade.
pub trait Trader: ShopLines {
    /// Makes `count` of `row`'s trade (only a Sell line makes more than
    /// one). Returns whether it was made.
    fn make(&mut self, row: &ShopRow<Self::Trade>, count: usize) -> bool;
}

// engine-friction: engine#3205, moves (game 1215 deletes it)
/// A sale being asked about: which Sell line, and how many to sell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SellConfirm {
    /// The Sell line.
    pub line: usize,
    /// How many to sell, from 1 to the line's count.
    pub count: usize,
}

/// What a step of the shop asks of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopStep {
    /// The shop stays open.
    Stay,
    /// Cancel in the lists: leave the shop (its sound is played).
    Leave,
}

/// What the screen around the shop puts in its view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopHeader {
    /// The unit or the town beside the shop's name, already in the
    /// player's words; empty for none.
    pub name: String,
    /// Text key of what an empty list says.
    pub empty: &'static str,
    /// Whether the shop is a screen of its own, with its help line and
    /// debug hint; `false` inside another screen (Preparations), whose
    /// own help line says the keys.
    pub standalone: bool,
}

/// What the player is doing in a shop. See the module docs.
#[derive(Debug, Clone)]
pub struct ShopPicker {
    tabs: &'static [Tab],
    tab: usize,
    cursor: ListCursor,
    /// How many lines the shop's list shows.
    shown: usize,
    /// The sale being asked about, if any.
    selling: Option<SellConfirm>,
    /// The sale of a special weapon being asked about: its Sell line and
    /// the question.
    special: Option<(usize, Ask<bool>)>,
}

impl ShopPicker {
    /// A shop of `kind` on its first tab, its list showing `shown` lines.
    pub fn new(kind: ShopKind, shown: usize) -> Self {
        Self {
            tabs: Tab::of(kind),
            tab: 0,
            cursor: ListCursor::new(0),
            shown,
            selling: None,
            special: None,
        }
    }

    /// The tab shown.
    pub fn tab(&self) -> Tab {
        self.tabs[self.tab]
    }

    /// The highlighted line.
    pub fn focus(&self) -> usize {
        self.cursor.focus()
    }

    /// The first line the list shows.
    pub fn first_shown(&self) -> usize {
        self.cursor.first_shown()
    }

    /// The sale being asked about, if any.
    pub fn selling(&self) -> Option<SellConfirm> {
        self.selling
    }

    /// The Sell line of the special weapon whose sale is asked about, if
    /// any.
    pub fn selling_special(&self) -> Option<usize> {
        self.special.as_ref().map(|(line, _)| *line)
    }

    /// Text key of the help line while a question is open, if one is.
    pub fn asking_help(&self) -> Option<&'static str> {
        match (self.selling, &self.special) {
            (Some(_), _) => Some(HELP_SELL),
            (None, Some(_)) => Some(HELP_SPECIAL),
            (None, None) => None,
        }
    }

    /// The help line's key of a shop that is a screen of its own.
    fn help_key(&self) -> &'static str {
        self.asking_help().unwrap_or(match self.tabs.len() {
            1 => HELP_ONE_TAB,
            _ => HELP,
        })
    }

    /// Keeps the highlight on a line of a list of `len`.
    fn resize(&mut self, len: usize) {
        self.cursor.set_len(len);
        self.cursor.window(self.shown);
    }

    /// Handles one action on `trader`'s lines, with its menu sound on
    /// `audio`. While a sale is asked about, up and down set how many to
    /// sell instead; while a special weapon's is, the question takes them.
    pub fn step<T: Trader>(
        &mut self,
        trader: &mut T,
        action: Action,
        audio: &mut AudioQueue,
    ) -> ShopStep {
        let rows = trader.rows(self.tab());
        self.resize(rows.len());
        if let Some(sale) = self.selling {
            self.step_sell(trader, &rows, sale, action, audio);
            return ShopStep::Stay;
        }
        if self.special.is_some() {
            self.step_special(trader, &rows, action, audio);
            return ShopStep::Stay;
        }
        match action {
            Action::Cancel => {
                audio.menu(MenuSound::Cancel);
                return ShopStep::Leave;
            }
            Action::CursorDown | Action::CursorUp => {
                if self
                    .cursor
                    .step(action == Action::CursorDown, true, |_| true)
                {
                    audio.menu(MenuSound::Move);
                }
                self.cursor.window(self.shown);
            }
            Action::CursorLeft | Action::CursorRight if self.tabs.len() > 1 => {
                let forward = action == Action::CursorRight;
                self.tab = wrap_step(self.tab, self.tabs.len(), forward);
                self.cursor = ListCursor::new(trader.rows(self.tab()).len());
                self.cursor.window(self.shown);
                audio.menu(MenuSound::Move);
            }
            Action::Confirm => self.choose(trader, &rows, audio),
            _ => {}
        }
        ShopStep::Stay
    }

    /// Confirm on the highlighted line, if it can be chosen: a Sell line
    /// asks how many first (a special weapon, whether at all); any other
    /// is made at once.
    fn choose<T: Trader>(
        &mut self,
        trader: &mut T,
        rows: &[ShopRow<T::Trade>],
        audio: &mut AudioQueue,
    ) {
        let line = self.cursor.focus();
        let Some(row) = rows.get(line).filter(|r| r.enabled) else {
            audio.menu(MenuSound::Denied);
            return;
        };
        if self.tab() == Tab::Sell {
            let weapon = trader.items().weapon(&row.item);
            if weapon.is_some_and(WeaponDef::is_special) {
                let ask = Ask::new(
                    SELL_SPECIAL,
                    [(false, "battle.shop.no"), (true, "battle.shop.yes")],
                );
                self.special = Some((line, ask.cancelled_by(false)));
            } else {
                self.selling = Some(SellConfirm { line, count: 1 });
            }
            audio.menu(MenuSound::Select);
            return;
        }
        let done = trader.make(row, 1);
        self.after(trader, done, audio);
    }

    /// The sound of a trade made or refused; the highlight stays on a line
    /// (one sold or repaired may be gone).
    fn after<T: ShopLines>(&mut self, trader: &T, done: bool, audio: &mut AudioQueue) {
        audio.menu(if done {
            MenuSound::Select
        } else {
            MenuSound::Denied
        });
        self.resize(trader.rows(self.tab()).len());
    }

    /// The confirmation of `sale`: up and down change how many (1 to the
    /// line's count, no wrapping), Confirm sells them, Cancel goes back
    /// to the list.
    fn step_sell<T: Trader>(
        &mut self,
        trader: &mut T,
        rows: &[ShopRow<T::Trade>],
        sale: SellConfirm,
        action: Action,
        audio: &mut AudioQueue,
    ) {
        let Some(row) = rows.get(sale.line) else {
            self.selling = None;
            audio.menu(MenuSound::Cancel);
            return;
        };
        let count = match action {
            Action::CursorUp => sale.count + 1,
            Action::CursorDown => sale.count.saturating_sub(1),
            Action::Confirm => {
                self.selling = None;
                let done = trader.make(row, sale.count);
                self.after(trader, done, audio);
                return;
            }
            Action::Cancel => {
                self.selling = None;
                audio.menu(MenuSound::Cancel);
                return;
            }
            _ => return,
        };
        if (1..=row.count).contains(&count) {
            self.selling = Some(SellConfirm { count, ..sale });
            audio.menu(MenuSound::Move);
        }
    }

    /// The question before selling a special weapon: the cursor's keys
    /// move between No and Yes (the question's own move sound), Yes sells
    /// it, No and Cancel go back to the list.
    fn step_special<T: Trader>(
        &mut self,
        trader: &mut T,
        rows: &[ShopRow<T::Trade>],
        action: Action,
        audio: &mut AudioQueue,
    ) {
        let Some((line, ask)) = self.special.as_mut() else {
            return;
        };
        let line = *line;
        let Some(answer) = ask.handle(action, audio) else {
            return;
        };
        self.special = None;
        match rows.get(line).filter(|_| answer) {
            Some(row) => {
                let done = trader.make(row, 1);
                self.after(trader, done, audio);
            }
            None => audio.menu(MenuSound::Cancel),
        }
    }

    /// The shop as `trader` has it (ADR-0054), in the player's language
    /// and with their keys, under `header`.
    pub fn view<T: ShopLines>(&self, ctx: &Ctx, trader: &T, header: ShopHeader) -> ShopScreenView {
        let words = ctx.words();
        let rows = trader.rows(self.tab());
        let gold = gold_text(trader.gold());
        ShopScreenView {
            shop: ctx.text(kind_key(trader.kind())).to_owned(),
            gold: ctx.text_with("battle.shop.gold", &[("gold", &gold)]),
            // check-text: not a data name (the caller's, in the player's words)
            unit: header.name,
            tabs: self
                .tabs
                .iter()
                .map(|t| ctx.text(t.key()).to_owned())
                .collect(),
            tab: self.tab,
            lines: rows.iter().map(|r| self.line(words, trader, r)).collect(),
            focus: self.cursor.focus(),
            first: self.cursor.first_shown(),
            empty: ctx.text(header.empty).to_owned(),
            selling: self.sell_view(ctx, trader, &rows),
            special: self.special_view(ctx, trader, &rows),
            help: if header.standalone {
                ctx.text_styled(self.help_key(), &[])
            } else {
                StyledText::new()
            },
            debug_hint: header
                .standalone
                .then(|| crate::screens::debug_hint(ctx))
                .flatten(),
        }
    }

    /// The line `row` shows, in `words`: `Iron Sword  460  Mt 5 …`, a
    /// specialty store's refusal, or a repair as `12/20 → 20/20`, with
    /// whose weapon it is if the trader names it.
    fn line<T: ShopLines>(
        &self,
        words: Words<'_>,
        trader: &T,
        row: &ShopRow<T::Trade>,
    ) -> ShopLineView {
        let items = trader.items();
        let kind = trader.kind();
        let mut name = words.item(&row.item, items).to_owned();
        if row.count > 1 {
            name = format!("{name} ×{}", row.count);
        }
        let def = items.get(&row.item);
        let icon = def.map(crate::frames::icons::IconKind::of);
        // A specialty store's refusal: no price, and why in place of what
        // the item is.
        let refused = self.tab() == Tab::Sell && def.is_some_and(|d| !kind.takes(d));
        if let Some(key) = wont_take_key(kind).filter(|_| refused) {
            return ShopLineView {
                name,
                gold: String::new(),
                detail: words.text(key).to_owned(),
                enabled: false,
                icon,
            };
        }
        let stats = def.map_or_default(|def| stat_line(words, def));
        let detail = match (self.tab(), row.durability) {
            (Tab::Repair, Some((left, max))) => {
                let mended = format!("{left}/{max} → {max}/{max}");
                match trader.holder(words, &row.trade) {
                    Some(whose) => format!("{mended}  {whose}"),
                    None => mended,
                }
            }
            (_, Some((left, max))) => format!("{left}/{max}  {stats}"),
            (_, None) => stats,
        };
        ShopLineView {
            name,
            gold: gold_text(row.gold),
            detail,
            enabled: row.enabled,
            icon,
        }
    }

    /// The confirmation of the sale being asked about.
    fn sell_view<T: ShopLines>(
        &self,
        ctx: &Ctx,
        trader: &T,
        rows: &[ShopRow<T::Trade>],
    ) -> Option<SellConfirmView> {
        let sale = self.selling?;
        let row = rows.get(sale.line)?;
        let item = ctx.words().item(&row.item, trader.items());
        let total = row
            .gold
            .saturating_mul(Gold::try_from(sale.count).unwrap_or(Gold::MAX));
        Some(SellConfirmView {
            question: ctx.text_with("battle.shop.sell_question", &[("item", &item)]),
            count: sale.count,
            max: row.count,
            gold: ctx.text_with("battle.shop.sell_for", &[("gold", &gold_text(total))]),
        })
    }

    /// The question before selling the special weapon asked about.
    fn special_view<T: ShopLines>(
        &self,
        ctx: &Ctx,
        trader: &T,
        rows: &[ShopRow<T::Trade>],
    ) -> Option<AskView<bool>> {
        let (line, ask) = self.special.as_ref()?;
        let row = rows.get(*line)?;
        let item = ctx.words().item(&row.item, trader.items());
        let gold = gold_text(row.gold);
        let args: [(&str, &dyn ToArg); 2] = [("item", &item), ("gold", &gold)];
        Some(ask.view_with_keys(ctx, ctx.help_keys(), &args))
    }
}

#[cfg(test)]
mod tests;
