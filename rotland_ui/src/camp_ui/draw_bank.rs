//! egui 0.37 rendering for the Banker screen.
use engine::egui::{self, Color32, RichText, ScrollArea};
use crate::hub_ui::item_text::format_bank_row;
use crate::shop_ui;
use super::action::CampAction;
use super::state::CampUiState;
use super::view::CampView;
struct BankColumnSpec {
    header: &'static str,
    scroll_id: &'static str,
    empty_text: &'static str,
    unavail_text: &'static str,
    full_text: &'static str,
    key_prefix: &'static str,
    all_btn: &'static str,
    one_btn: &'static str,
    stepper_verb: &'static str,
    is_deposit: bool,
}
const BAG_COLUMN: BankColumnSpec = BankColumnSpec {
    header: "Your bag (store)",
    scroll_id: "bank_bag_scroll",
    empty_text: "Backpack is empty.",
    unavail_text: "Backpack unavailable.",
    full_text: "Bank full",
    key_prefix: "bank_store_",
    all_btn: "Deposit all",
    one_btn: "Deposit 1",
    stepper_verb: "Store",
    is_deposit: true,
};
const VAULT_COLUMN: BankColumnSpec = BankColumnSpec {
    header: "In the bank (take out)",
    scroll_id: "bank_vault_scroll",
    empty_text: "Bank vault is empty.",
    unavail_text: "Bank vault unavailable.",
    full_text: "Bag full",
    key_prefix: "bank_take_",
    all_btn: "Withdraw all",
    one_btn: "Withdraw 1",
    stepper_verb: "Take",
    is_deposit: false,
};
/// Draws the Bank screen: Bag (store) on the left, Bank (take out) on the right, plus cash actions.
pub fn draw_bank(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> {
    let mut action = None;
    ui.label(
        RichText::new(format!("Bank balance: ${}", view.bank_dollars()))
            .size(16.0)
            .color(shop_ui::CASH_GOLD)
            .strong(),
    );
    ui.add_space(4.0);
    ui.columns(2, |columns| {
        if let Some(act) = draw_bank_column(&mut columns[0], state, view, &BAG_COLUMN) {
            action = Some(act);
        }
        if let Some(act) = draw_bank_column(&mut columns[1], state, view, &VAULT_COLUMN) {
            action = Some(act);
        }
    });
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if let Some(act) = draw_cash_buttons(ui, view.player_dollars(), "Deposit", |amount| {
            CampAction::DepositDollars { amount }
        }) {
            action = Some(act);
        }
        ui.separator();
        if let Some(act) = draw_cash_buttons(ui, view.bank_dollars(), "Withdraw", |amount| {
            CampAction::WithdrawDollars { amount }
        }) {
            action = Some(act);
        }
    });
    action
}
fn draw_bank_column(
    ui: &mut egui::Ui,
    state: &mut CampUiState,
    view: &CampView,
    spec: &BankColumnSpec,
) -> Option<CampAction> {
    let mut action = None;
    shop_ui::draw_column_header(ui, spec.header);
    let make_action = |item: String, count: u32| {
        if spec.is_deposit {
            CampAction::Deposit { item, count }
        } else {
            CampAction::Withdraw { item, count }
        }
    };
    ScrollArea::vertical()
        .id_salt(spec.scroll_id)
        .max_height(340.0)
        .show(ui, |ui| {
            let source = if spec.is_deposit {
                view.inventory
            } else {
                view.bank.map(|b| b.items())
            };
            let Some(inv) = source else {
                ui.label(spec.unavail_text);
                return;
            };
            let mut empty = true;
            for (slot_idx, stack_opt) in inv.slots().iter().enumerate() {
                let Some(stack) = stack_opt else { continue };
                empty = false;
                let item_id = &stack.item_id;
                let def = view.item_def(item_id);
                let name = def.map(|d| d.name.as_str()).unwrap_or(item_id);
                let icon_color =
                    super::draw::parse_hex_color(def.map(|d| d.color.as_str()).unwrap_or("#777777"));
                let dst_full = if spec.is_deposit {
                    view.bank.is_some_and(|b| !b.items().can_add(item_id, 1))
                } else {
                    view.inventory.is_some_and(|bag| !bag.can_add(item_id, 1))
                };
                let is_selected =
                    shop_ui::matches_slot_key(state.selected_row(), spec.key_prefix, slot_idx, item_id);
                shop_ui::camp_row_frame(is_selected, shop_ui::CAMP_ROW_BG).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        shop_ui::draw_color_swatch(ui, 24.0, icon_color);
                        let info_text = format_bank_row(name, stack.count, dst_full, spec.full_text);
                        let label = RichText::new(info_text).size(14.0).color(if dst_full {
                            shop_ui::CAMP_DISABLED_TEXT
                        } else {
                            Color32::WHITE
                        });
                        if ui.button(label).clicked() {
                            state.select_row(format!("{}{slot_idx}_{item_id}", spec.key_prefix));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(!dst_full, egui::Button::new(spec.all_btn))
                                .clicked()
                            {
                                action = Some(make_action(item_id.clone(), stack.count));
                            }
                            if ui
                                .add_enabled(!dst_full, egui::Button::new(spec.one_btn))
                                .clicked()
                            {
                                action = Some(make_action(item_id.clone(), 1));
                            }
                        });
                    });
                    if is_selected && !dst_full {
                        let space = if spec.is_deposit {
                            view.bank.map(|b| b.items().max_add(item_id)).unwrap_or(0)
                        } else {
                            view.inventory.map(|bag| bag.max_add(item_id)).unwrap_or(0)
                        };
                        if spec.is_deposit {
                            state.clamp_deposit(stack.count, space);
                        } else {
                            state.clamp_withdraw(stack.count, space);
                        }
                        if shop_ui::draw_camp_stepper(ui, state, stack.count, spec.stepper_verb) {
                            action = Some(make_action(item_id.clone(), state.count().min(stack.count)));
                        }
                    }
                });
                ui.add_space(4.0);
            }
            if empty {
                ui.label(RichText::new(spec.empty_text).color(Color32::GRAY));
            }
        });
    action
}
fn draw_cash_buttons(
    ui: &mut egui::Ui,
    balance: i32,
    verb: &str,
    make_action: impl Fn(i32) -> CampAction,
) -> Option<CampAction> {
    let mut action = None;
    for amount in [10, 100] {
        if ui
            .add_enabled(balance >= amount, egui::Button::new(format!("{verb} ${amount}")))
            .clicked()
        {
            action = Some(make_action(amount));
        }
    }
    if ui
        .add_enabled(balance > 0, egui::Button::new(format!("{verb} all")))
        .clicked()
    {
        action = Some(make_action(i32::MAX));
    }
    action
}
