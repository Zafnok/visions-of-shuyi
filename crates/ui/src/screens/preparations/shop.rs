//! The Preparations screen's `Shop` tab (ticket 0443,
//! `docs/design/weapons-and-items.md`, *The Preparations shop*): the
//! battle's basic shop, with Buy, Sell and Repair as the on-map shop
//! screen has them (0409) and its lines, header and painter
//! ([`crate::screens::battle::shop`]). Buy puts the item in the stock,
//! Sell takes one from the stock (what is packed or worn is put back
//! first), Repair fills any weapon of the stock or of the army's loadouts;
//! all with the setup's gold, through [`trpg_core::Preparations`]. Unlike
//! the on-map shop, each choice is made at once: Preparations has no
//! battle to send it to. Selling a special weapon asks first, as on a map
//! (0329): no shop sells it back. The lists, the questions and the view
//! are the shared shop flow's ([`crate::screens::shop`], 1216).

use crate::prelude::*;

use trpg_core::{
    Gold, ItemId, ItemTable, Preparations, ShopKind, StockItem, WEAPON_SLOTS, WeaponAt,
};

use super::{Focus, PreparationsScreen, glyph};
use crate::audio::MenuSound;
use crate::input::Action;
use crate::screen::Ctx;
use crate::screens::battle::glyph::shop as shop_glyph;
use crate::screens::battle::view::ShopScreenView;
use crate::screens::shop::{
    ShopHeader, ShopLines, ShopPicker, ShopRow, ShopStep, Tab as ShopTab, Trader, buy_rows,
    repair_row, stock_sales,
};
use crate::words::Words;

/// Text key of the help line in the shop's lists.
pub const HELP: &str = "prep.help.shop";
/// Text key of what the tab says when the battle has no shop.
pub const NO_SHOP: &str = "prep.shop.none";

/// What a line of the Shop tab does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trade {
    /// Buys one of this item into the stock.
    Buy(ItemId),
    /// Sells this from the stock.
    Sell(StockItem),
    /// Repairs this weapon.
    Repair(WeaponAt),
}

/// One line of the Shop tab: what it does and for how much.
pub type Deal = ShopRow<Trade>;

/// The battle's basic shop, trading with the setup's stock and gold.
impl ShopLines for Preparations {
    type Trade = Trade;

    fn kind(&self) -> ShopKind {
        ShopKind::Basic
    }

    fn items(&self) -> &ItemTable {
        &self.setup.items
    }

    fn gold(&self) -> Gold {
        self.setup.gold
    }

    /// The lines of `tab`, for the army as it is now; none without a
    /// shop. A Buy or Repair line is enabled if the party can pay for it.
    fn rows(&self, tab: ShopTab) -> Vec<Deal> {
        let Some(shop) = &self.shop else {
            return Vec::new();
        };
        let (items, stock) = (&self.setup.items, &self.setup.stock);
        let mut deals = match tab {
            ShopTab::Buy => buy_rows(&shop.stock, items, Trade::Buy),
            ShopTab::Sell => return stock_sales(stock, items, ShopKind::Basic, Trade::Sell),
            ShopTab::Repair => repairs(self),
        };
        for deal in &mut deals {
            deal.enabled = deal.gold <= self.setup.gold;
        }
        deals
    }

    fn holder(&self, words: Words<'_>, trade: &Trade) -> Option<String> {
        let whose = match trade {
            Trade::Repair(WeaponAt::Held(who, _)) => self.unit(*who),
            Trade::Repair(WeaponAt::Stock(_)) => None,
            _ => return None,
        };
        Some(
            whose
                .map_or_else(|| words.text("prep.stock"), |u| words.unit(u))
                .to_owned(),
        )
    }
}

impl Trader for Preparations {
    /// Buys or repairs at once (the core refuses what the party can't pay
    /// for); a Sell line sells `count` (a weapon copy is one line).
    fn make(&mut self, row: &Deal, count: usize) -> bool {
        match &row.trade {
            Trade::Buy(item) => self.buy(item).is_ok(),
            Trade::Repair(at) => self.repair(*at).is_ok(),
            Trade::Sell(item) => (0..count)
                .try_for_each(|_| self.sell(item).map(drop))
                .is_ok(),
        }
    }
}

/// Every weapon of `prep` that lost durability: the stock's, then each
/// unit's of the army, in slot order.
fn repairs(prep: &Preparations) -> Vec<Deal> {
    let items = &prep.setup.items;
    let stock = (0..prep.setup.stock.weapons.len()).map(WeaponAt::Stock);
    let held = prep
        .units()
        .into_iter()
        .flat_map(|(who, _)| (0..WEAPON_SLOTS).map(move |slot| WeaponAt::Held(who, slot)));
    stock
        .chain(held)
        .filter_map(|at| repair_row(items, prep.weapon(at)?, Trade::Repair(at)))
        .collect()
}

impl PreparationsScreen {
    /// How many lines the shop's list shows.
    pub(super) const DEAL_ROWS: usize =
        shop_glyph::list_rows(glyph::SHOP_BOX).cast_unsigned() as usize;

    /// The shop's lists, on their first tab.
    pub(super) fn shop_picker() -> ShopPicker {
        ShopPicker::new(ShopKind::Basic, Self::DEAL_ROWS)
    }

    /// The shop tab shown.
    pub fn shop_tab(&self) -> ShopTab {
        self.shop.tab()
    }

    /// The highlighted line of the shop.
    pub fn deal_focus(&self) -> usize {
        self.shop.focus()
    }

    /// The sale being asked about, if any.
    pub fn selling(&self) -> Option<crate::screens::shop::SellConfirm> {
        self.shop.selling()
    }

    /// The Sell line of the special weapon whose sale is asked about, if
    /// any.
    pub fn selling_special(&self) -> Option<usize> {
        self.shop.selling_special()
    }

    /// The lines of the shop tab shown, for the army as it is now; none
    /// without a shop.
    pub fn deals(&self) -> Vec<Deal> {
        self.prep.rows(self.shop_tab())
    }

    /// Opens the shop's lists from the tabs, if the battle has a shop.
    pub(super) fn open_shop(&mut self, ctx: &mut Ctx) {
        if self.prep.shop.is_some() {
            self.focus = Focus::Shop;
            ctx.audio.menu(MenuSound::Select);
        } else {
            ctx.audio.menu(MenuSound::Denied);
        }
    }

    /// One action in the shop's lists ([`ShopPicker::step`]); Cancel goes
    /// back to the screen's tabs.
    pub(super) fn handle_shop(&mut self, action: Action, ctx: &mut Ctx) {
        if self.shop.step(&mut self.prep, action, &mut ctx.audio) == ShopStep::Leave {
            self.focus = Focus::Tabs;
        }
    }

    /// The help line's key while the shop's lists are open.
    pub(super) fn shop_help(&self) -> &'static str {
        self.shop.asking_help().unwrap_or(HELP)
    }

    /// The Shop tab, as the on-map shop's view (its help row unused: the
    /// screen's help line says the keys).
    pub(super) fn shop_view(&self, ctx: &Ctx) -> ShopScreenView {
        let header = ShopHeader {
            name: String::new(),
            empty: if self.prep.shop.is_some() {
                "battle.shop.empty"
            } else {
                NO_SHOP
            },
            standalone: false,
        };
        self.shop.view(ctx, &self.prep, header)
    }
}
