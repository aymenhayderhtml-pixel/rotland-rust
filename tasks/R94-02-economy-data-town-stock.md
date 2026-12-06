# R94-02: economy.json supply section + trader stock state (old saves still load)

Wave 2 (after R94-01 is merged; runs with R94-03). Common facts and numbers: `tasks/R94-common.md`.
Test: r94_

## Plan
Put the supply-and-demand numbers in `data/economy.json`, load them into `EconomyConfigData`, and give `TraderStock` the state it needs (base counts, the config copy, a setter). No price changes yet: buy and sell prices stay exactly as today (R94-04 wires them). Old saves must load unchanged.

## Facts (checked)
- `data/economy.json` has no supply section today (33 lines).
- `EconomyConfigData` is at `game_camp/src/economy/config.rs` line 47, serde `default` + camelCase. It has `validate` (line 100).
- `TraderStock` at `game_camp/src/economy/trader.rs` line 12. `base_stock: Vec<StockEntry>` already holds the base counts. `restock_mult` (lines 17-19) is the pattern to copy for the new config field: `#[serde(skip, default = ...)]`, set by the camp each tick, not saved.
- `to_save` (line 133) writes `qty` and `restockDay` only. `from_save` (line 146) reads them. Do not change the saved keys.
- `TraderStock::new(&EconomyConfigData)` at line 36 is the constructor used by `rotland/src/camp.rs` line 90.

## Work
1. `data/economy.json`: add one key `"supplyDemand"` (next to `bankSlots`, before `stock`) with exactly: `"enabled": true, "minMult": 0.5, "maxMult": 2.0, "sensitivity": 1.0, "sellCapFactor": 1.5`. Keep the `stock` list unchanged.
2. `game_camp/src/economy/config.rs`: add `pub supply_demand: SupplyDemand` to `EconomyConfigData` (serde camelCase key `supplyDemand`, `#[serde(default)]` through the struct default). Add it to `Default` as `SupplyDemand::default()`. In `validate`, also require `self.supply_demand.validate()`. Import `SupplyDemand` from `crate::economy::supply_demand` (created by R94-01; its API: `SupplyDemand`, `validate(&self) -> bool`).
   - Keep `config.rs` under ~200 lines. If it would grow past that, put the struct import here and nothing else.
3. `game_camp/src/economy/trader.rs`:
   - Add `#[serde(skip, default)] supply: SupplyDemand` (default `SupplyDemand::default()`), like `restock_mult`.
   - Add `pub fn set_supply_demand(&mut self, cfg: &SupplyDemand)` (copies it) and `pub fn supply_demand(&self) -> &SupplyDemand`.
   - Add `pub fn base_qty(&self, id: &str) -> u32`: the base count from `base_stock` (0 if unknown id).
   - `TraderStock::new` and `from_entries` set `supply` to the default. `from_save` does not touch it.
   - Keep the `Eq` impl valid (SupplyDemand has f32; if `derive(Eq)` on TraderStock fails, use the same manual `impl Eq` trick as the existing comment at line 27, or compare with a non-float field; report which one you used).
4. Do NOT touch `rules.rs`, `draw_shop.rs`, `camp.rs` or `camp/actions.rs` (R94-04).
5. Data integrity: `game/tests/all/data_integrity.rs` and `data_link_tests.rs` may check economy keys. If one fails because of the new key, fix the test expectation only and write it under Worker notes.

## Tests (`game/tests/all/supply_economy_tests.rs`, new; add `mod supply_economy_tests;` to `game/tests/all/main.rs` only to run the gate, then revert and write the line under Worker notes)
- `r94_economy_json_has_supply_section`: `EconomyConfigData::from_repo()` loads; `supply_demand` equals the numbers in Work item 1; `validate` is ok.
- `r94_old_economy_json_without_supply_still_loads`: parse the JSON text of economy.json with the `supplyDemand` key removed (remove it in the test string, do not write a file) and check it loads with `SupplyDemand::default()`.
- `r94_old_trader_save_still_loads`: a save made with the old format (`{"qty": {...}, "restockDay": 3}` with ids from economy.json) loads through `TraderStock::from_save_value` and gives the same `qty(id)` values as the input; `base_qty` equals the economy.json base counts; `supply_demand()` equals the default.
- `r94_trader_set_supply_demand_is_not_saved`: set a changed config, `to_save()` has no `supply` key, round-trip keeps the default.
- `r94_base_qty_matches_config_stock`: for every `StockEntry` in the config, `base_qty(id) == entry.qty`; unknown id gives 0.

## Files
- EDIT `data/economy.json`
- EDIT `game_camp/src/economy/config.rs`
- EDIT `game_camp/src/economy/trader.rs`
- NEW `game/tests/all/supply_economy_tests.rs`
- Shared, revert after gate: `game/tests/all/main.rs`
- Read only: `game_camp/src/economy/supply_demand.rs` (R94-01), `game_camp/src/economy/mod.rs`

## Worker notes
- Shared line for main.rs (added only to run the gate, then reverted): `mod supply_economy_tests;`
- Eq choice: no change needed. `TraderStock` keeps its manual `impl Eq`; the new `supply` field is only a settings copy, so the derive still compiles.
- Data integrity tests: no change needed. The new `supplyDemand` key passed `data_integrity.rs` and `data_link_tests.rs`.
- `config.rs` got the field, the default, and the `validate` check. `trader.rs` got the `supply` field (skipped in saves), `set_supply_demand`, `supply_demand`, `base_qty`.
- Open questions: none.

## Gate report
- date: 2026-12-06
- base: main
- files changed (9): data/economy.json, game_camp/src/economy/config.rs, game_camp/src/economy/mod.rs, game_camp/src/economy/supply_demand.rs, game_camp/src/economy/trader.rs, game/tests/all/main.rs, game/tests/all/supply_demand_tests.rs, game/tests/all/supply_economy_tests.rs, tasks/R94-01-supply-demand-logic.md
- tests passed: 3239
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
