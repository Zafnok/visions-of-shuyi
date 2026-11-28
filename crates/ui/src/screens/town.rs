//! A town's shop (ticket 1007, `docs/design/world-structure.md` *Towns*):
//! the on-map shop screen of 0409, its tabs, lines and look, opened from
//! the world map, trading with the party's stock and gold
//! ([`Campaign::trade`]).
//!
//! - **Buy** puts the item in the stock.
//! - **Sell** sells from the stock (its weapons, each copy a line, then
//!   its other items, counted): up and down set how many before Confirm,
//!   and a special weapon asks first, as on a map (0329). A specialty
//!   store's refusal shows why in place of the item's numbers (0320).
//! - **Repair** (a Blacksmith) mends the stock's weapons and those the
//!   army holds, the holder's name beside each.
//!
//! Each deal is made at once (there is no battle to send it to, as on
//! Preparations). Cancel leaves, popping with the campaign as the shop
//! left it, for the world map to take back. The lists, the questions and
//! the view are the shared shop flow's ([`crate::screens::shop`], 1216).
//!
//! [`TownScreen::view`] says what it shows; the on-map shop's skin paints
//! it (ADR-0054).

use crate::prelude::*;

use core::ops::{Deref, DerefMut};

use trpg_core::{Campaign, Gold, ItemTable, Shop, ShopKind, TownTrade, WEAPON_SLOTS};

use super::battle::glyph::shop as glyph;
use super::battle::view::ShopScreenView;
use super::shop::{
    ShopHeader, ShopLines, ShopPicker, ShopRow, ShopStep, Tab, Trader, buy_rows, repair_row,
    stock_sales,
};
use crate::glyph_buffer::GlyphBuffer;
use crate::screen::{Ctx, FrameInput, Screen, Shuyi, Transition};
use crate::words::Words;

/// One line of a tab: the deal, its item and how much.
pub type Deal = ShopRow<TownTrade>;

/// How many lines the shop's list shows.
const ROWS: usize = glyph::LIST_ROWS.cast_unsigned() as usize;

/// A town's shop screen. See the module docs.
#[derive(Debug, Clone)]
pub struct TownScreen {
    campaign: Campaign,
    shop: Shop,
    /// The town's name.
    town: String,
    picker: ShopPicker,
}

/// The town's side of the shop, for one step or one view: the campaign
/// (`&mut` to trade), the shop and the game's items.
struct TownTrader<'a, C> {
    campaign: C,
    shop: &'a Shop,
    items: &'a ItemTable,
}

impl<C: Deref<Target = Campaign>> ShopLines for TownTrader<'_, C> {
    type Trade = TownTrade;

    fn kind(&self) -> ShopKind {
        self.shop.kind
    }

    fn items(&self) -> &ItemTable {
        self.items
    }

    fn gold(&self) -> Gold {
        self.campaign.gold
    }

    fn rows(&self, tab: Tab) -> Vec<Deal> {
        let (items, kind) = (self.items, self.shop.kind);
        let mut deals = match tab {
            Tab::Buy => buy_rows(&self.shop.stock, items, TownTrade::Buy),
            Tab::Sell => stock_sales(&self.campaign.stock, items, kind, TownTrade::Sell),
            Tab::Repair => self.repairs(),
        };
        for d in &mut deals {
            let mut test = self.campaign.clone();
            d.enabled = test.trade(self.shop, items, &d.trade).is_ok();
        }
        deals
    }

    fn holder(&self, words: Words<'_>, trade: &TownTrade) -> Option<String> {
        let whose = match trade {
            TownTrade::RepairHeld { unit, .. } => self.campaign.roster.get(*unit),
            TownTrade::RepairStock(_) => None,
            _ => return None,
        };
        Some(
            whose
                .map_or_else(|| words.text("prep.stock"), |u| words.unit(u))
                .to_owned(),
        )
    }
}

impl<C: DerefMut<Target = Campaign>> Trader for TownTrader<'_, C> {
    fn make(&mut self, row: &Deal, count: usize) -> bool {
        let (shop, items) = (self.shop, self.items);
        (0..count).all(|_| self.campaign.trade(shop, items, &row.trade).is_ok())
    }
}

impl<C: Deref<Target = Campaign>> TownTrader<'_, C> {
    /// Every weapon that lost durability: the stock's, then each unit's of
    /// the army, in slot order.
    fn repairs(&self) -> Vec<Deal> {
        let items = self.items;
        let stock = self.campaign.stock.weapons.iter().enumerate();
        let stock =
            stock.filter_map(|(i, copy)| repair_row(items, copy, TownTrade::RepairStock(i)));
        let held = self
            .campaign
            .roster
            .iter()
            .enumerate()
            .flat_map(|(unit, u)| {
                (0..WEAPON_SLOTS).filter_map(move |slot| {
                    let trade = TownTrade::RepairHeld { unit, slot };
                    repair_row(items, u.loadout.weapon(slot)?, trade)
                })
            });
        stock.chain(held).collect()
    }
}

impl TownScreen {
    /// Name reported by [`Screen::name`].
    pub const NAME: &'static str = "town_shop";

    /// `shop` of town `town` for `campaign`, on its first tab.
    pub fn new(campaign: Campaign, shop: Shop, town: String) -> Self {
        let picker = ShopPicker::new(shop.kind, ROWS);
        Self {
            campaign,
            shop,
            town,
            picker,
        }
    }

    /// The shop, with the stock it has now.
    pub fn shop(&self) -> &Shop {
        &self.shop
    }

    /// The campaign as the shop has it.
    pub fn campaign(&self) -> &Campaign {
        &self.campaign
    }

    /// The tab shown.
    pub fn tab(&self) -> Tab {
        self.picker.tab()
    }

    /// The trader that reads the lines, with `ctx`'s items.
    fn lines<'a>(&'a self, ctx: &'a Ctx) -> TownTrader<'a, &'a Campaign> {
        TownTrader {
            campaign: &self.campaign,
            shop: &self.shop,
            items: &ctx.game.content.items,
        }
    }

    /// The lines of the tab shown, each enabled if the deal can be made.
    pub fn deals(&self, ctx: &Ctx) -> Vec<Deal> {
        self.lines(ctx).rows(self.tab())
    }

    /// The whole screen (ADR-0054), in the player's language and with
    /// their keys.
    pub fn view(&self, ctx: &Ctx) -> ShopScreenView {
        let header = ShopHeader {
            name: self.town.clone(),
            empty: "battle.shop.empty",
            standalone: true,
        };
        self.picker.view(ctx, &self.lines(ctx), header)
    }
}

/// The shop's skins (ADR-0083): the PC's, and the Playdate's (1066).
const SKINS: crate::screens::Skins<ShopScreenView> = crate::screens::Skins {
    glyph: glyph::paint,
    playdate: crate::screens::battle::playdate::shop::paint,
};

impl Screen<Shuyi> for TownScreen {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<crate::input::Action>> {
        Some(crate::screens::actions::TOWN.to_vec())
    }

    /// Steps the shop for each action, with its menu sound; Cancel pops
    /// with the campaign.
    fn update(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        let mut trader = TownTrader {
            campaign: &mut self.campaign,
            shop: &self.shop,
            items: &ctx.game.content.items,
        };
        for &action in &input.actions {
            if self.picker.step(&mut trader, action, &mut ctx.audio) == ShopStep::Leave {
                return Transition::pop_with(Campaign::clone(trader.campaign));
            }
        }
        Transition::None
    }

    fn draw(&self, ctx: &Ctx, buf: &mut GlyphBuffer) {
        SKINS.paint(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
