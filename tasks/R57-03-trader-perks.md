# R57-03: trader stock slots, stock tier, doctor and mechanic numbers

Wave 1. Read first: `tasks/R57-common.md` (facts: traders rows, design 3-5, data keys, shared names), `data/camp_upgrades.json` `traders`, `game_camp/src/camp_upgrades/config.rs:163-192` (`effects`), `game_camp/src/camp_upgrades/types.rs:173-190` (`CampEffects`), `game_camp/src/economy/trader.rs:15-103` (`Trader`, `tick`, `fill_all`), `rotland/src/camp.rs:95-105` (restock tick), `rotland/src/camp/upgrades.rs:74-184` (`upgrades_view`, traders text at `:110-117`), `rotland/src/app/frame_ui/camp.rs:52-88` (doctor and mechanic actions), `rotland_ui/src/camp_ui/upgrades/chrome.rs:91-120` (button labels), `rotland_ui/src/camp_ui/draw_shop.rs:22-45` (buy list), `rotland_ui/src/camp_ui/view.rs:60-175` (`CampView`, `CampUpgradesView`), `rotland/src/app/frame_ui/camp.rs:20-40` (view construction).

Test: trader_perks

Files: data/camp_upgrades.json, game_camp/src/camp_upgrades/config.rs, game_camp/src/camp_upgrades/types.rs, game_camp/src/camp_upgrades/logic.rs, game_camp/src/economy/trader.rs, rotland/src/camp.rs, rotland/src/camp/upgrades.rs, rotland/src/app/frame_ui/camp.rs, rotland_ui/src/camp_ui/view.rs, rotland_ui/src/camp_ui/draw_shop.rs, rotland_ui/src/camp_ui/upgrades/chrome.rs, rotland_ui/src/camp_ui/upgrades/tests.rs, rotland_ui/src/camp_ui/guild/tests.rs, game/tests/all/camp_upgrades_tests.rs, game/tests/all/economy_tests.rs, tasks/R57-03-trader-perks.md

## Goal
- Stock slots: the trader lists the number of kinds the upgrade text says (12 at level 0, plus the bonuses).
- Stock tier: the restock quantity follows the tier.
- Doctor and mechanic: same behaviour, numbers from data.
Nothing else changes (no second trader NPC, no new items).

## Do
1. `data/camp_upgrades.json` root keys (NEW, keep the others): `"traderBaseSlots": 12`, `"traderStockMultipliers": [1.0, 2.0]`, `"doctorHealCash": 30`, `"mechanicRepairCash": 50`, `"mechanicRepairAmount": 300`.
2. `config.rs`: matching fields with serde defaults (12, `[1.0, 2.0]`, 30, 50, 300) so an old copy of the file still loads. Validate: `traderStockMultipliers` must have at least as many entries as the max trader stock tier + 1, and every value > 0.
3. `config.rs` `effects()`: the trader slot count is CUMULATIVE: `trader_slots = traderBaseSlots + sum(traders[1..=lvl].trader_slots_bonus)` (use the traders list, capped at the current level). `trader_restock_mult = traderStockMultipliers[min(stock_tier, len-1)]`. Keep the existing per-level fields.
4. `types.rs` `CampEffects`: add `pub trader_slots: u32`, `pub trader_restock_mult: f32`, `pub doctor_heal_cash: i32`, `pub mechanic_repair_cash: i32`, `pub mechanic_repair_amount: f32`. Fix every literal `CampEffects { .. }` (grep).
5. `economy/trader.rs`: `Trader` gets `restock_mult: f32` (default 1.0, not saved) and `pub fn set_restock_mult(&mut self, mult: f32)`. The restock (the code that sets `qty` from `base_stock`, `:99-102`) multiplies each entry's `qty` by `restock_mult` and rounds to the nearest whole number, minimum 0. `from_save` keeps its current behaviour.
6. `rotland/src/camp.rs` (around `:101`): before `tick_with_config`, call `self.trader.set_restock_mult(self.effects().trader_restock_mult)`.
7. `rotland/src/camp/upgrades.rs`: traders text `:116` becomes "+N stock slots" using the level's own bonus (as now) plus, for level 0 summary `:85`, "Single trader stock" becomes "12 stock kinds" (format from `trader_slots` of the level-0 effects; use `traderBaseSlots`). `CampUpgradesView` gets `trader_slots: u32` (total at the current level), `trader_restock_mult: f32`, `doctor_heal_cash: i32`, `mechanic_repair_cash: i32`, `mechanic_repair_amount: f32`.
8. `rotland_ui/src/camp_ui/view.rs`: `CampView` gets `pub trader_visible: usize` (default 0 in the Default/test constructors). `CampUpgradesView` gets the 5 new fields (see 7) with zero defaults. In `rotland/src/app/frame_ui/camp.rs` (view construction near `:20-40`) set `trader_visible = effects.trader_slots as usize`.
9. `draw_shop.rs:37`: iterate `stock.order().iter().take(view.trader_visible)`. If `trader_visible == 0` treat it as "show all" ONLY when `trader_stock` is None (keep the no-stock label). Sell column unchanged.
10. `chrome.rs:96,110`: button labels built from the view: `format!("Doctor: Heal (${})", upgrades.doctor_heal_cash)` and `format!("Mechanic: Repair (${})", upgrades.mechanic_repair_cash)`.
11. `frame_ui/camp.rs:52-88`: `cost` for doctor = `eff.doctor_heal_cash` (remove the `// data:` literal), mechanic cost = `eff.mechanic_repair_cash`, repair = `eff.mechanic_repair_amount` (f32). Keep every status text the same except the numbers come from data. Read `eff` from `play_state.camp.effects()`.
12. Tests (edit the existing files; no new files):
   - `camp_upgrades_tests.rs`: trader slots per level 0..4 equal 12, 16, 20, 26, 34 with the real data (the test asserts the real JSON values; the list cap is applied by the UI, not here). Stock multiplier: tier 0 gives 1.0, tier 1 gives 2.0. Doctor from level 2, mechanic from level 3 (existing), doctor cash 30, mechanic cash 50, repair amount 300. An old JSON with the new keys missing still loads with the defaults.
   - `economy_tests.rs`: restock with multiplier 2.0 doubles every entry (rounding), 1.0 unchanged, a save/load round trip keeps the values from the save and the multiplier is set again by the camp tick (test the setter).
   - `rotland_ui/src/camp_ui/upgrades/tests.rs`: label text shows the data cash (`$30`, `$50`); the trader visible count caps the rows (a fake stock of 24 kinds with `trader_visible` 12 shows 12 rows, pure helper if you add one, e.g. `visible_trader_ids(order, visible) -> &[String]`, keep it in `draw_shop.rs`).
   - Keep every existing test green.

## Do not
- No second trader NPC, no new item, no new shop, no change to prices, sell rates or the bank.
- Do not touch `world/`, `tools/`, `rotland/src/app/state.rs`, `rotland/src/main.rs`, any `mod.rs`.
- No sounds. No change to the upgrade costs or build hours in `data/camp_upgrades.json` (only the new keys).
- Each new number in Rust: `// data: camp_upgrades.json <key>` (or none where it is read from config).
- Files under ~300 lines. `draw_shop.rs` and `view.rs` must stay under 300 lines; if a file would pass 300 lines, put the new helper in a new file under `rotland_ui/src/camp_ui/` and add it to Files (list it in Worker notes first).

## Worker notes
- Changed: `data/camp_upgrades.json` (5 new root keys), `game_camp/src/camp_upgrades/config.rs` (fields with serde defaults, `effects()` cumulative `trader_slots` and `trader_restock_mult`, validation of the multipliers; now 304 lines), `types.rs` (5 new `CampEffects` fields), `game_camp/src/economy/trader.rs` (`restock_mult`, `set_restock_mult`, `restocked_qty`; `impl Eq` written by hand because f32 cannot derive it), `rotland/src/camp.rs` (sets the multiplier before the restock tick), `rotland/src/camp/upgrades.rs` (level 0 trader summary "12 stock kinds", new view fields), `rotland_ui/src/camp_ui/view.rs`, `draw_shop.rs`, `upgrades/chrome.rs`, `rotland/src/app/frame_ui/camp.rs`, the two existing game test files, `rotland_ui/src/camp_ui/upgrades/tests.rs`.
- Outside Files: none edited. `game_camp/src/camp_upgrades/config.rs` ended at 304 lines (about 300, not split).
- Shared lines for the lead: NONE. No `mod` line was needed (all tests went into existing test files).
- New names: `CampEffects.{trader_slots: u32, trader_restock_mult: f32, doctor_heal_cash: i32, mechanic_repair_cash: i32, mechanic_repair_amount: f32}`; `CampUpgradesView` gets the same five (`trader_slots`, `trader_restock_mult`, `doctor_heal_cash`, `mechanic_repair_cash`, `mechanic_repair_amount`); `CampView.trader_visible: usize`; `TraderStock::set_restock_mult(&mut self, f32)`; `draw_shop::visible_trader_ids(order, visible) -> &[String]`; `chrome::doctor_label(i32)`, `chrome::mechanic_label(i32)`.
- Design note: `trader_visible == 0` means "list all" (not only when the stock is None). The rooftop shop (its own stock list, `roof_shop` in `frame_ui/camp.rs`) passes 0, so the camp slot cap does not cut it. Tell the lead if the rooftop shop should be capped too.
- Doctor and mechanic status texts now use the data cash too (`(-$cost)`, `($cost needed)`); repair amount comes from `mechanicRepairAmount`.
- Restock: quantities round to nearest with a minimum of 0; the multiplier is not saved, and the camp sets it on every tick, so a loaded save uses the current tier.
- Open questions: none for the code. The trader's stock list is still 24 kinds in `data/economy.json`; the cap only hides the rest.
- How to see it: level 0 lists 12 kinds of the 24 in the stock list; at level 4 (`--camp-levels=max`) the 34 slots exceed the 24 kinds, so all 24 show. The Doctor and Mechanic buttons read "$30" and "$50".

## Gate report
- date: 2026-12-04
- base: main
- files changed (14): data/camp_upgrades.json, game_camp/src/camp_upgrades/config.rs, game_camp/src/camp_upgrades/types.rs, game_camp/src/economy/trader.rs, game/tests/all/camp_upgrades_tests.rs, game/tests/all/economy_tests.rs, rotland/src/app/frame_ui/camp.rs, rotland/src/camp.rs, rotland/src/camp/upgrades.rs, rotland_ui/src/camp_ui/draw_shop.rs, rotland_ui/src/camp_ui/upgrades/chrome.rs, rotland_ui/src/camp_ui/upgrades/tests.rs, rotland_ui/src/camp_ui/view.rs, tasks/R57-03-trader-perks.md
- tests passed: 2490
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
