# R94-04: Wire the price model into buy and sell (WAVE 3)

WAVE 3 (lead asked for WAVE 2; it runs third because R94-02 must merge first, it edits trader.rs). Runs only after R94-01 and R94-02 are merged. Can run in parallel with R94-03 (disjoint files). Common facts: `tasks/R94-common.md`.
Test: r94_

## Plan
Connect the pure price model (R94-01) to the real trader in the game loop. Buy and sell prices move with stock. The trade menus show the changed price in their existing text. No new screens, no new buttons, no new sounds.

## Facts (checked; line numbers before R94-02 edits, re-grep before editing)
- `game_camp/src/economy/rules.rs`: `buy_price` line 52, `sell_price` line 59, `buy_blocker` line 69 (uses `buy_price` at line 83), `buy` line 99 (price at line 111), `sell_with_unloader` line 149 (price at line 166). Public signatures of `buy`, `sell`, `buy_blocker` take `buy_rate`/`sell_rate` and must stay the same (callers: `rotland/src/camp/actions.rs` lines 11 and 15, `rotland/src/safe_house_play.rs` line 242, `rotland_ui/src/camp_ui/draw_shop.rs` line 45).
- `rotland_ui/src/camp_ui/draw_shop.rs`: buy price text line 41 (`buy_price(d, view.buy_rate())`), sell price text line 145 (`sell_price(d, view.sell_rate())`). `view.rs` line 158 has `trader_stock: Option<&TraderStock>`.
- `rotland/src/camp.rs`: `self.trader` line 33, `self.economy` (the `EconomyConfigData`) line 68, `tick` line 116 sets `restock_mult` before `self.trader.tick_with_config`. Same place sets the supply config.
- After R94-02: `TraderStock` has `set_supply_demand`, `supply_demand()`, `base_qty(id)` (trader.rs).
- Rule to implement (Claude default): trader buy price = `adjusted_price(buy_price(def, rate), price_multiplier(qty, base_qty, cfg))`; trader sell price (what the trader pays) = `adjusted_price(sell_price(def, rate), mult)`, 0 stays 0. A sale adds the units to trader stock with `stock_after_sale`. The daily refill is unchanged.

## Work
1. `game_camp/src/economy/trader.rs`: add `pub fn price_multiplier_for(&self, id: &str) -> f32` (uses `supply.` config and `qty`, `base_qty`) and `pub fn receive(&mut self, id: &str, units: u32)` (sets `qty` to `stock_after_sale(qty, base_qty, units, cfg)`; adds the id to `order` if unknown, like `from_save`). Keep the file under ~300 lines; if it would pass 300, put these two methods in a new file `game_camp/src/economy/trader_prices.rs` (impl block on `TraderStock`) and add `mod trader_prices;` to `mod.rs`.
2. `game_camp/src/economy/rules.rs`:
   - `pub fn buy_price_now(stock: &TraderStock, def: &ItemDef, buy_rate: f32) -> i32`: `adjusted_price(buy_price(def, buy_rate), stock.price_multiplier_for(&def.id))`. Use it in `buy_blocker` (line 83) and `buy` (line 111).
   - `pub fn sell_price_now(stock: &TraderStock, def: &ItemDef, sell_rate: f32) -> i32`: the same for the trader's sell price (`sell_price` as base); use it in `sell_with_unloader` (line 166). (If `ItemDef` has no `id` field, pass the id string too; say so in Worker notes.)
   - `buy` and `sell` keep their signatures. After a sale call `stock.receive(id, n)` once per sale (not per unit).
   - Export the two new `*_now` functions from `mod.rs` (one line).
3. `rotland/src/camp.rs`: in `tick`, call `self.trader.set_supply_demand(&self.economy.supply_demand)` before `tick_with_config` (same pattern as `restock_mult`).
4. `rotland_ui/src/camp_ui/draw_shop.rs`: line 41 uses the buy price now (needs the trader stock: use `view.trader_stock`; if None, fall back to the plain `buy_price`). Line 145 uses the sell price now the same way. Only the number changes. No new text, no new row, no new screen.
5. Do not change `game_camp/src/gunsmith/*` (its own shop) or `rooftop_stock.rs`. The rooftop trader (`safe_house_play.rs`) gets the default supply config (enabled) automatically; note it in Worker notes (open question 3).

## Tests (`game/tests/all/supply_wiring_tests.rs`, new; add `mod supply_wiring_tests;` to `game/tests/all/main.rs` only to run the gate, then revert it and write the line under Worker notes)
- `r94_buying_out_stock_raises_price`: `canned_beans` from economy.json: buy price at full stock equals plain `buy_price`; after buying all units the price is at least 1.5x the base price (empty shelf = 2.0x by default, floored).
- `r94_price_shown_equals_price_charged`: the price from the `*_now` helper before a buy equals the wallet drop for buying 1 unit.
- `r94_selling_adds_stock_up_to_cap`: sell 3 `canned_beans` to the trader from a full shelf; qty is capped at `floor(base * 1.5)`; the sell price paid is no more than the base sell price.
- `r94_sell_price_falls_when_overstocked`: after the shelf is over the cap-ratio, the trader's sell price is `< sell_price` base and `>= 1` (unless base sell is 0).
- `r94_buy_then_sell_money_conserved`: buy 2 units, then sell 2 of the same good, in one day. The wallet change must equal (sum of sell prices) minus (sum of buy prices), and the wallet must never go negative.
- `r94_old_save_prices_start_at_base`: a `TraderStock` loaded from an old save (R94-02 test data) gives base prices at full stock.
- `r94_supply_disabled_means_old_prices`: with `enabled: false` (set through `set_supply_demand`), buy and sell prices equal the old `buy_price` / `sell_price` after buying out the shelf.

## Files
- EDIT `game_camp/src/economy/trader.rs` (or NEW `game_camp/src/economy/trader_prices.rs` if over 300 lines)
- EDIT `game_camp/src/economy/rules.rs`
- EDIT `game_camp/src/economy/mod.rs` (one or two lines)
- EDIT `rotland/src/camp.rs` (one line in `tick`)
- EDIT `rotland_ui/src/camp_ui/draw_shop.rs` (the two price calls only)
- NEW `game/tests/all/supply_wiring_tests.rs`
- Shared, revert after gate: `game/tests/all/main.rs`
- Read only: `game_camp/src/economy/supply_demand.rs`, `rotland/src/camp/actions.rs`, `rotland_ui/src/camp_ui/view.rs`

## Worker notes
- Shared line for main.rs (added only to run the gate, then reverted): `mod supply_wiring_tests;`
- Shared edit in `game_camp/src/economy/mod.rs` (kept): the `rules` re-export now also lists `buy_price_now`, `sell_price_now`, `sell_to_trader`. No other mod.rs change.
- Signatures: `buy_price_now(stock: &TraderStock, def: &ItemDef, buy_rate: f32) -> i32` and `sell_price_now(stock, def, sell_rate)`. The key is `def.id` (no extra id argument).
- `buy`, `buy_blocker` now use the shelf price. `buy` charges one price for the whole press, read before the units come off the shelf (same as before).
- `rotland/src/camp.rs`: one line in `tick`, `self.trader.set_supply_demand(&self.economy.supply_demand);`.
- `draw_shop.rs`: buy price text uses `buy_price_now(stock, ...)`. The `let-else` already returns when there is no stock, so no fallback code was needed.
- `receive`: items the shop does not list are never kept. It does not touch `order` (listed items are already in it).

**Open question for the lead (needs your OK, file not in my list):** `sell()` has no stock argument, so selling cannot move prices yet. I added `game::sell_to_trader(wallet, bag, stock, id, amount, sell_rate, registry)` in `rules.rs`. To turn it on, change one line in `rotland/src/camp/actions.rs` line 15 from `game::sell(&mut self.wallet, bag, &item, count, self.economy.sell_rate, items)` to `game::sell_to_trader(&mut self.wallet, bag, &mut self.trader, &item, count, self.economy.sell_rate, items)`. I did not edit that file. Until then, selling is unchanged and the sell price text in the shop is also unchanged, so the number shown matches the money paid.

- Rooftop trader: its buy path now uses the shelf price (default model on). Its sell path is unchanged. Gunsmith unchanged.
- Open questions: the one-line `actions.rs` change above; the spec's `sell` signature cannot be kept if selling should move prices.

## Gate report
- date: 2026-12-06
- base: main
- files changed (18): data/day_sim.json, data/economy.json, game_camp/src/economy/config.rs, game_camp/src/economy/day_sim.rs, game_camp/src/economy/mod.rs, game_camp/src/economy/rules.rs, game_camp/src/economy/supply_demand.rs, game_camp/src/economy/trader.rs, game/tests/all/day_simulator_tests.rs, game/tests/all/main.rs, game/tests/all/supply_demand_tests.rs, game/tests/all/supply_economy_tests.rs, game/tests/all/supply_wiring_tests.rs, rotland/src/camp.rs, rotland_ui/src/camp_ui/draw_shop.rs, tasks/R94-01-supply-demand-logic.md, tasks/R94-02-economy-data-town-stock.md, tasks/R94-03-day-simulator.md
- tests passed: 3241
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
