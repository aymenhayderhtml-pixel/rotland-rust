## Neon notes (not checked)

Why this version applies
- The six previously rejected FINDs were regions whose exact leading whitespace / line-wrapping
  in the real files could not be reproduced from the de-indented paste. Those six files are now
  provided complete (FILE) with the fixes included, so no FIND matching is needed for them. The
  other edits are the same FIND/WITH blocks that already matched. Behavior is unchanged.

How it works
- Bank: transfer_slot clones the source stack (button press only), asks Inventory::add_stack to
  place it, then removes only what moved. add_stack keeps wear/mods: plain stacks reuse
  add_with_registry; instance stacks merge only with an identical wear+mods instance, else take
  empty slots, all under the weight budget. A full target returns leftover = wanted, so the source
  is untouched. Also removes the old O(n) can_add retry loop.
- Inventory::max_add / max_add_with expose the room can_add_with already computed; can_add_with
  delegates to it. Camp shop, bank and guild pickers clamp to min(stock/have, affordable, room)
  every frame they draw.
- fit_cost_for is the single price rule (labour if owned, buy-and-fit otherwise); fit_inner and the
  Upgrade view model both use it, so badge, Fit gate and charge agree.
- Guild screen no longer pre-writes success; the frame's Camp::apply result is the status.
  apply_guild reports n - leftover as the amount gained and uses ShopBuyError's Display.

Checked, not bugs (left alone)
- Gunsmith Buy x5 already checks 5x price and stock; gunsmith buy/sell pickers already clamp.
- Trader rules::buy and GuildShop::buy already charge for the full count; only the buttons lied.

New numbers (all tagged // new: DECISIONS 2026-11-29)
- Buy-5 buttons compare cash against 5x unit price (the existing 5-unit quantity).
- Stepper confirm gates use count > 0 (logical bound, not tuning).
- Test fixtures only: wear 0.4/0.5/0.7, counts 1/2/3/5, 1/2/4/24 slots, 40/120/1 kg caps, 200 scrap,
  tier 3, probe range 0..=30, price 3_000_000_000, funds 100. No balance changed.

Could not see / assumptions
- game_core/src/items/save.rs (SavedSlot): bank wear/mods persistence uses the same
  Inventory::save/load_save path as the bag. If SavedSlot does not carry wear/mods, the round-trip
  test will fail and I need that file. The old-save test strips "wear"/"mods" keys from the saved
  JSON, so it does not depend on the exact SavedSlot schema.
- game::gunsmith::fit_cost_for is reached the same way as the existing game::gunsmith::buy /
  check_shop_offer calls (same actions.rs module).

No headless test possible (say-so per rules)
- rotland_ui and rotland are not dependencies of the game test crate, and their own test files are
  locked/not editable. So the Buy-5 gates, picker clamps in draw code, scrap icon threading,
  "In bag" badge, premature-status removal and the apply_guild message fixes cannot be asserted from
  game/tests/all. The rule sides are pinned by fit_price_shown_matches_scrap_charged,
  max_add_matches_can_add_and_respects_slots_and_weight and the locked gunsmith/economy tests.

Test in game
- Store a worn, modded gun, save, quit, load, take it back: condition and mods intact.
- Fill the bank/bag, try to store/take: nothing moves, nothing duplicates.
- Gunsmith Upgrade with a bag-owned mod: badge shows fitLabour (5), Fit disabled below it.
- Trader/guild with cash for 1..4 units: Buy 5 greyed; with cash for 5: works.
- Pick amount 10, quick-buy/sell/store/take until fewer remain: picker shrinks to what is left.
- Gunsmith cards/rows show the scrap PNG like the header.
- Guild buy/claim: status appears only after the action, with display names and real counts.

Risks
- Deposit/Withdraw actions carry an item id, not a slot (IMPROVEMENTS 1): with two different
  instances of the same id, the first matching slot is moved. Data is preserved.
- add_stack merges identical-instance stackables (same wear+mods); guns (max_stack 1) never merge.

## Neon fixes (not checked)

1. game_camp/src/economy/bank.rs: transfer_slot moved id+count only, repairing worn guns and
   deleting mods; also retried can_add in a loop. Now add-first via Inventory::add_stack, remove
   only what moved. Tests: bank_moves_keep_wear_and_mods_both_ways,
   bank_partial_move_splits_without_losing_data, bank_full_target_keeps_the_gun_in_the_bag,
   bank_weight_full_target_keeps_item, bank_keeps_different_instances_apart,
   bank_save_round_trip_keeps_wear_and_mods_and_old_saves_load.
2. game_core/src/items/inventory.rs: added add_stack (instance-aware) and max_add/max_add_with;
   can_add_with delegates to max_add_with (duplicated capacity math removed).
   Test: max_add_matches_can_add_and_respects_slots_and_weight (plus bank tests above).
3. Attachment price (gunsmith/actions.rs fit_cost_for, gunsmith_play.rs price_scrap,
   draw_upgrade.rs badge + Fit gate): screen showed "In bag (Free)" while fit_inner charged
   fit_labour. Charge unchanged; screen now shows and gates on the real price.
   Test: fit_price_shown_matches_scrap_charged. Drawing part: no headless test possible.
4. Buy 5 (draw_shop.rs, guild/shop_ui.rs): button only checked one unit's price. Now requires cash
   for five and stock >= 5. UI-only: no headless test possible from game/tests.
5. Amount picker (draw_shop.rs, draw_bank.rs, guild/shop_ui.rs, shop_ui/mod.rs): count could exceed
   stock/cash/room after quick actions. Pickers clamp each frame; confirm disabled at 0; guild total
   uses saturating_mul. Rule side tested by max_add test; drawing not headless-testable.
6. Scrap icons (draw_buy.rs, draw_repair.rs, draw_sell.rs, draw_upgrade.rs): badges passed None
   instead of the IconCache the header uses. Now threaded everywhere. Drawing-only: no test possible.
7. Guild messages (guild/mod.rs, camp/actions.rs): removed premature success status with raw ids
   (and the now-unused guild_action_status); BuyItem error uses Display; BuyItem and ClaimTask report
   n - bag.add leftover instead of the leftover itself. rotland wiring: no headless test possible
   from game/tests; verified by reading frame_ui/camp.rs which sets the real status.
8. game_camp/src/guild/shop.rs: total_cost as i32 could wrap negative above i32::MAX and pay the
   player. Guarded. Test: guild_shop_refuses_cost_above_i32_range.

## Neon improvements (not checked)

1. BUG rotland_ui/src/camp_ui/action.rs + rotland/src/camp/actions.rs: Deposit/Withdraw carry an
   item id, so apply() picks the first matching slot; with two distinct instances of one id the wrong
   instance can move. Exact fix: add `slot: usize` to CampAction::Deposit/Withdraw and use it in
   apply() (action.rs is not editable here).
2. BUG rotland/src/camp/actions.rs apply_guild BuyItem (and ClaimTask item reward): funds/stock are
   deducted even when the bag cannot fit the items, so they vanish. Exact fix: before buy_shop_item,
   refuse with "No room in the bag" when !bag.can_add(&item_id, count) (and add reward items only if
   they fit, or drop them visibly). Left out: changes purchase behavior.
3. BUG game_camp/src/economy/rules.rs sell/sell_with_unloader removes by id from the last stacks, so
   selling a plain gun can destroy a worn/modded instance of the same id. Exact fix: sell from a
   chosen slot (like gunsmith sell_slot) or prefer plain stacks. File not editable here.
4. IDEA rotland_ui/src/gunsmith_ui/draw_repair.rs: header counts worn weapons at cond < 0.999 but the
   rule treats >= 0.9999 as undamaged, so a 0.9995 gun counts as worn with cost 0. Exact fix: fold
   over repair_cost_scrap > 0 instead of the condition threshold.
5. IDEA rotland/src/app/frame_ui/camp.rs: pickup detection parses the "Bought N ..." status string.
   Exact fix: return a structured result (item, count) from buy paths instead of string parsing.
