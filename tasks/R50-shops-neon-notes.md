## Neon notes (not checked)

What is simpler now:
- `game_camp::gunsmith::ShopStock` is now a type alias for `game_camp::economy::TraderStock`, deleting a full duplicate implementation of stock tracking, daily restocking, and Godot save round-tripping while keeping identical serialization and public API.
- `TraderStock::take`, `fill_all`, and `from_save` mutate existing map entries in place instead of cloning `String` keys on every call.
- `Bank::move_to_bank` and `Bank::move_to_bag` share `transfer_slot`; `economy::rules::sell` delegates to `sell_with_unloader` via a zero-cost `NoUnloader`; `gunsmith/actions.rs` shares `require_scrap`, `repairable_weapon`, and `pub fn check_shop_offer`, and `buy_check` skips cloning `Inventory` on the common path when the item already fits before scrap removal.
- `rotland/src/gunsmith_play.rs` (was 413 lines) is split into `gunsmith_play.rs` (session, view-model, actions) and `gunsmith_play/world.rs` (bench and town shopkeepers). `build_view` reuses `game::buy_check` and `game::gunsmith::check_shop_offer` instead of re-implementing shop/tier checks, avoids per-option `sim_mods` Vec allocations, and builds mod summaries in one `String`.
- `rotland_ui/src/shop_ui/mod.rs` centralizes shared camp/gunsmith colors, row/card frames, color swatches, empty-state text, hex parsing, zero-allocation slot row-key matching, and the camp amount stepper.
- `draw_bank.rs` collapses its two mirrored bag/vault columns and two cash button strips into data-driven helpers; `draw_shop.rs` and `guild/shop_ui.rs` eliminate per-frame row-key `String` and `Vec` allocations; `gunsmith_ui/draw_upgrade.rs` eliminates `#[allow(clippy::too_many_arguments)]` via a `StatBar` table and stops allocating slot labels every frame; all edited files are under 300 lines.

What could not be seen:
- `rotland_ui/src/camp_ui/draw.rs` and other `camp_ui` submodules (`state.rs`, `view.rs`, `draw_bounties.rs`, `draw_crafting.rs`, `upgrades/*`): kept `rotland_ui/src/camp_ui/mod.rs` untouched (including its `#![allow(unused_imports)]`) and kept `super::draw::parse_hex_color` calls in `camp_ui` so unseen submodules cannot break under `-D warnings` or change fallback swatch color.
- `rotland/src/camp.rs`, `rotland/src/camp/actions.rs`, `rotland/src/app/frame_ui/camp.rs`, and `rotland/src/guild_play.rs`: kept all `CampAction`, `GuildCampAction`, and `CampUiState` interactions identical.

What could be risky:
- `ShopStock` as a type alias (`pub type ShopStock = TraderStock`) means `ShopStock` has the exact same fields, derives, serde representation, and inherent methods as before, plus `TraderStock`'s extra `EconomyConfigData` methods (`new`, `from_repo`, `tick_with_config`, `from_save_value`). Because `ShopStock` was serialized with identical field names (`qty`, `order`, `last_restock_day`, `base_stock`) and `to_save`/`from_save` JSON keys (`qty`, `restockDay`), saves are byte-for-byte compatible; only code using a trait impl distinct between `ShopStock` and `TraderStock` could observe the alias (none exists in this crate or external callers).
- `buy_check` fast-path (`if !bag.can_add_with(item_id, pack, items)`) assumes removing scrap from a bag can only free weight/slots and never reduce capacity, which is true for `Inventory`; if `can_add_with` already returns `true`, the bag will still accept the item after scrap is removed.

## Neon improvements (not checked)

1. BUG — `rotland_ui/src/gunsmith_ui/draw_upgrade.rs` (`draw_mod_option_row`) & `rotland/src/gunsmith_play.rs` (`build_upgrade_slots`):
   Problem: For an attachment already carried in the player's bag (`owned_in_bag == true`), `draw_mod_option_row` sets `cost = 0` and displays `"In bag (Free)"`, enabling the `Fit` button even when the player has 0–4 scrap. However, `game_camp/src/gunsmith/actions.rs` (`fit_inner`) actually charges `cfg.fit_labour` (5 scrap in `data/gunsmith.json`), so clicking `Fit` either charges 5 scrap unexpectedly or fails with `"Need 5 scrap (have ...)"`.
   Exact fix: In `rotland/src/gunsmith_play.rs` (`build_upgrade_slots`), set `price_scrap` to `if owned_in_bag { cfg.fit_labour } else { game::fit_cost(&att.id, cfg, atts) }`. In `rotland_ui/src/gunsmith_ui/draw_upgrade.rs` (`draw_mod_option_row`), set `let cost = opt.price_scrap;` (instead of forcing `0` when `opt.owned_in_bag`) and render `"In bag (Free)"` only when `opt.owned_in_bag && cost == 0`, otherwise render `"In bag"` alongside `draw_scrap_badge(ui, None, cost, 13.0, c)`.

2. BUG — `game_camp/src/economy/bank.rs` (`move_to_bank`, `move_to_bag`, `transfer_slot`):
   Problem: Moving an item stack between the bag and the bank calls `src.remove_from_slot(slot, n)` followed by `dst.add(&item_id, n)`, discarding `stack.wear` and `stack.mods`. Storing a worn or modded weapon in the bank silently repairs it to 100% and deletes all fitted attachments.
   Exact fix: When transferring a non-stackable item (`max_stack == 1` or `n == stack.count` with `wear.is_some()` or `!mods.is_empty()`), preserve `wear` and `mods` by moving the `ItemStack` directly into a free slot in `dst` (or add an `Inventory::add_stack(&mut self, stack: ItemStack) -> u32` method in `game_core` and call it from `transfer_slot`).

3. BUG — `rotland_ui/src/camp_ui/draw_shop.rs` (`draw_buy_column`) & `rotland_ui/src/camp_ui/guild/shop_ui.rs` (`draw_shop_column`):
   Problem: Both screens enable `"Buy 5"` using `can_buy && qty >= 5` where `can_buy` only checks affordability for 1 unit, not 5 units. Clicking `"Buy 5"` when the player can afford 1–4 units either fails in `GuildShop::buy` with `InsufficientFunds` or silently buys fewer than 5 at the trader.
   Exact fix: In `draw_shop.rs`, gate `"Buy 5"` on `can_buy && qty >= 5 && view.player_dollars() >= price.saturating_mul(5)`. In `guild/shop_ui.rs`, gate `"Buy 5"` on `can_buy && item.stock >= 5 && player_dollars >= (item.price.saturating_mul(5)) as i32`.

4. BUG — `rotland_ui/src/camp_ui/draw_shop.rs` & `rotland_ui/src/camp_ui/draw_bank.rs`:
   Problem: When a row is expanded with `state.count() > 1` and the player buys/sells/deposits/withdraws items via the quick buttons (`Buy 1`, `Sell 1`, `Deposit 1`, `Withdraw 1`), `state.count()` is never clamped to the new remaining stock/stack count, so the stepper button can display e.g. `"Store 5"` or `"Buy 5"` when only 1 remains.
   Exact fix: Call `state.clamp_sell(stack.count)` before `draw_camp_stepper` in `draw_bank.rs` and `draw_shop.rs` (sell column), and call `state.clamp_buy(qty, view.player_dollars(), price, qty)` (or clamp to `qty` and `max_affordable`) before `draw_camp_stepper` in `draw_shop.rs` (buy column).

5. BUG — `rotland_ui/src/gunsmith_ui/draw_buy.rs`, `draw_sell.rs`, `draw_repair.rs`, `draw_upgrade.rs`:
   Problem: Card and row scrap badges pass `None` for `icons` to `draw_scrap_badge`, rendering a plain grey fallback square next to prices instead of the `scrap_metal` PNG icon shown in the header and Repair All bar.
   Exact fix: Pass `icons.as_deref_mut()` through `draw_buy_card`, `draw_selected_bar`, `draw_sell_row`, `draw_repair_row`, and `draw_mod_option_row` into `draw_scrap_badge` (borrowing `mut icons: Option<&mut IconCache>`).

6. BUG — `rotland_ui/src/camp_ui/guild/mod.rs` (`draw_guild`):
   Problem: `draw_guild` calls `state.set_status(guild_action_status(act))` immediately on button click using raw IDs (e.g. `"Bought 1 canned_beans"`) before the caller executes the action, which can show a misleading success message with raw item IDs if the action fails (e.g. bag full).
   Exact fix: Let the caller (`rotland/src/camp/actions.rs` / `frame_ui/camp.rs`) set `state.set_status(...)` from the actual execution result using display names from `ItemRegistry`, and remove the optimistic `state.set_status` call from `draw_guild`.

7. IDEA — `rotland/src/gunsmith_play.rs` (`GunsmithSession` & `build_view`):
   Problem: `build_view` runs every frame while the gunsmith UI is open, cloning strings and recomputing effective weapon stats for every compatible attachment across every weapon in the bag. On slow integrated-graphics laptops this creates avoidable per-frame allocations.
   Exact fix: Cache `view: GunsmithView` inside `GunsmithSession` alongside a dirty flag, build it once when opening the session and rebuild only after `apply_action` mutates inventory/stock or when `play.inventory` / morning restock changes.

8. IDEA — `game_camp/src/gunsmith/actions.rs` (`fit_inner`) & `rotland_ui/src/gunsmith_ui/draw_upgrade.rs`:
   Problem: Replacing an attachment in an occupied slot requires clicking `Remove` first and then clicking `Fit`, because `fit_inner` rejects with `SlotOccupied`.
   Exact fix: Add an optional swap path (e.g. `swap_mod_slot`) that checks bag capacity for the currently fitted mod, removes it into the bag, and fits the new attachment in one atomic step, and label the button `"Swap"` in `draw_mod_option_row` when another mod occupies that slot.
