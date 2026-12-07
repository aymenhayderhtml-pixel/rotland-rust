//! Gunsmith transactions: buy, sell, repair and fit/remove attachments.

mod buy;
mod common;
mod repair;
mod sell;
mod upgrade;

pub use buy::{buy, buy_check};
pub use common::{BuyResult, GunsmithError, SellResult, check_shop_offer};
pub use repair::{repair, repair_all, repair_all_cost, repair_cost, repair_slot};
pub use sell::{sell, sell_slot, sell_value};
pub use upgrade::{
    fit, fit_at_shop, fit_cost, fit_cost_for, fit_slot, fit_slot_at_shop, remove_mod, remove_mod_slot,
};
