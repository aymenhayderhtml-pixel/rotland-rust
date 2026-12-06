# R94-03: 30-day seeded day simulator (pure logic + test)

Wave 2 (after R94-01 is merged; runs with R94-02). Common facts: `tasks/R94-common.md`.
Test: r94_

## Plan
A pure, fast, seeded model of towns and a player trading for 30 in-game days. It uses the price functions from R94-01 (`price_multiplier`, `adjusted_price`, `stock_after_sale`) and mirrors the rules of the real trader (full refill once a day, sales add stock up to a cap). No game state, no files other than its own data file. Its test checks the invariants the owner cares about: money, stock, prices, starvation, no crash.

## Facts (checked)
- Price functions: `game_camp/src/economy/supply_demand.rs` (R94-01). Re-exported from `game_camp/src/economy/mod.rs`.
- Real trader rules to mirror: `game_camp/src/economy/trader.rs` `fill_all` (line ~120, refill to base) and `tick` (line 106, once per day after restock hour). `rules.rs` `buy` (line 99) and `sell` (line 136).
- Money: `Wallet` (`wallet.rs`) and `Bank` (`bank.rs`). The sim tracks its own ledger.
- Goods for the sim: ids from `data/economy.json` stock, for example `canned_beans` (food), `water_bottle`, `apple`, `bandage`. Base prices come from `data/items.json` `value` (buy) and `sellValue` or `value` (sell). The test reads them with `game::items` (ItemRegistry), not the sim module.
- Starting money: `startDollars` 20 in economy.json.
- No `rand` crate is used by the sim: write a tiny seeded generator (splitmix64, about 10 lines, in the sim file).

## Work
1. NEW `data/day_sim.json` (all sim numbers; no numbers in Rust):
   - `"days": 30`, `"seed": 94`, `"playerActionsPerDay": 6`, `"maxUnitsPerAction": 3`, `"foodId": "canned_beans"`, `"startTillDollars": 300`.
   - `"towns"`: 3 entries `{ "name", "population", "foodProduction" (units a day) }`: e.g. Dusthollow 40 / 6, Blackwater 25 / 4, Halden 60 / 9. Tag the file header in Worker notes: these are Claude defaults (`// new: DECISIONS 2026-12-06` in the test comment).
   - `"starvingTown"`: `{ "name": "Ghosttown", "population": 30, "foodProduction": 0 }`, used by the starvation test only.
   - `"consumePerPerson"` : 0.1 food units a person a day (floored when stock is short).
2. NEW `game_camp/src/economy/day_sim.rs` (under ~250 lines). Pure. Contents:
   - `pub struct DaySimConfig` (serde camelCase, `Deserialize`), fields matching `data/day_sim.json`, plus `pub fn from_json(text: &str) -> Result<Self, String>`.
   - `pub struct SimGood { pub id: String, pub base_stock: u32, pub buy_base: i32, pub sell_base: i32 }`.
   - `pub struct SimTown { pub name: String, pub population: u32, pub food_production: u32, pub stock: BTreeMap<String, u32>, pub till: i64 }`.
   - `pub struct DaySimReport { pub days: u32, pub player_money_start: i64, pub player_money_end: i64, pub total_money_start: i64, pub total_money_end: i64, pub negative_stock: bool, pub bad_price: bool, pub min_price_seen: i32, pub max_price_seen: i32, pub price_out_of_bounds: bool, pub starved_days: u32, pub trades: u32, pub food_eaten: u32 }`.
   - `pub fn run_day_sim(seed: u64, cfg: &DaySimConfig, goods: &[SimGood], towns: Vec<SimTown>, supply: &SupplyDemand, start_money: i64) -> DaySimReport`:
     - Each day: (a) refill every town's stock to base (restock); (b) food: town produces `food_production`, consumes `floor(population * consumePerPerson)` (food stock can hit 0: count the day as starved, never go negative, never panic); (c) player makes `playerActionsPerDay` random trades: random town, random good, buy or sell, 1..=maxUnitsPerAction units.
     - Buy: price = `adjusted_price(buy_base, price_multiplier(stock, base, supply))`. Take `min(units, stock, affordable)`. Player pays, town till gets the same amount, stock decreases.
     - Sell: town must have `till >= price`. Price = `adjusted_price(sell_base, mult)` (0 stays 0 = never bought). Player gets it, till goes down, stock goes up through `stock_after_sale`. The player must have the item in its bag (sim keeps a `BTreeMap<String, u32>` bag).
     - Track min and max price seen, `bad_price` (price < 0 or price 0 for a good with buy_base > 0), `price_out_of_bounds` (price outside `[max(1, floor(base*min)), ceil(base*max)]`), `negative_stock` (never true with u32, but check the stock before each write anyway).
     - Money ledger: `total = player_money + sum(till)`. Must equal `total_money_start` at the end.
   - Use no floats for money (i64 dollars). Floats only inside the multiplier.
   - Keep the rng in the same file: `struct Rng(u64)` with `next_u64` (splitmix64) and `below(n)`.
3. EDIT `game_camp/src/economy/mod.rs`: `pub mod day_sim;` (add one line; R94-01 also edits this file in wave 1, so rebase/merge first).
4. NEW `game/tests/all/day_simulator_tests.rs` (the one test program for this round's sim). Load `data/day_sim.json`, the economy stock, and items via the game crate's public API (`game::items::ItemRegistry`, `EconomyConfigData::from_repo()`, `SupplyDemand::default()`).

## Tests (in `game/tests/all/day_simulator_tests.rs`; add `mod day_simulator_tests;` to `game/tests/all/main.rs` only to run the gate, then revert it and write the line under Worker notes)
- `r94_sim_30_days_finishes_and_money_is_conserved`: seed 94, 30 days: `days == 30`, `total_money_end == total_money_start`, and `player_money_end` is not equal to start (some trade happened: `trades > 0`).
- `r94_sim_no_negative_stock_and_no_bad_prices`: `negative_stock == false`, `bad_price == false`, `price_out_of_bounds == false`, min price >= 1 for every good with base > 0.
- `r94_sim_prices_stay_inside_min_and_max`: run 10 seeds (1..=10); all have `price_out_of_bounds == false` and `max_price_seen <= ceil(base * maxMult)` for the best-selling good (or use the loop check inside the sim).
- `r94_sim_is_deterministic_for_one_seed`: same seed twice gives identical reports (all fields equal).
- `r94_sim_starving_town_does_not_panic`: `Ghosttown` (food production 0, population 30): run 30 days; no panic; `starved_days >= 25` (30 days minus any day it had food); money still conserved; no negative stock.
- `r94_sim_runs_fast`: 20 seeds of 30 days finish; the whole test is under 5 seconds (check with `std::time::Instant`, assert `< 5 s`).
- `r94_sim_json_loads`: `DaySimConfig::from_json` on `data/day_sim.json` gives `days == 30`, 3 towns, starvingTown exists.

## Files
- NEW `data/day_sim.json`
- NEW `game_camp/src/economy/day_sim.rs`
- EDIT `game_camp/src/economy/mod.rs` (one line)
- NEW `game/tests/all/day_simulator_tests.rs`
- Shared, revert after gate: `game/tests/all/main.rs`
- Read only: `game_camp/src/economy/supply_demand.rs`, `trader.rs`, `rules.rs`, `data/economy.json`, `data/items.json`

## Worker notes
- Shared line for main.rs (added only to run the gate, then reverted): `mod day_simulator_tests;`
- Shared edits in `game_camp/src/economy/mod.rs` (kept): `pub mod day_sim;` after `mod supply_demand;`, and `pub use day_sim::{run_day_sim, DaySimConfig, DaySimReport, SimGood, SimTown, TownConfig};` after the supply line. The re-export line is needed so the test can use the names through `game::economy`.
- Numbers: the file values are the table in the R94-common numbers list. No extra numbers were added. Test numbers (seeds 1..=10, 20 runs, under 5 s, 25 starved days) come from this task file.
- Decision, please check: food is NOT refilled each morning. Other goods are. Food comes only from `foodProduction`, then towns eat `population x 0.1`. If food were refilled daily, Ghosttown (food production 0) could never starve, and the starvation test would fail. Owner may want a different rule later.
- Starved day = a day when at least one simulated town could not feed everyone.
- Bounds used: `[max(1, floor(base x minMult)), max(1, ceil(base x maxMult))]`, with base = buy or sell base price.
- `serde_json` and `paths` work in the `game` tests (no change needed).
- Open questions: none for this task.

## Gate report
- date: 2026-12-06
- base: main
- files changed (13): data/day_sim.json, data/economy.json, game_camp/src/economy/config.rs, game_camp/src/economy/day_sim.rs, game_camp/src/economy/mod.rs, game_camp/src/economy/supply_demand.rs, game_camp/src/economy/trader.rs, game/tests/all/day_simulator_tests.rs, game/tests/all/main.rs, game/tests/all/supply_demand_tests.rs, game/tests/all/supply_economy_tests.rs, tasks/R94-01-supply-demand-logic.md, tasks/R94-02-economy-data-town-stock.md
- tests passed: 3241
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
