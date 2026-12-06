# R94-01: Supply and demand price model (pure logic)

Wave 1 (alone; the other tasks need its code). Common facts and numbers: `tasks/R94-common.md`.
Test: r94_

## Plan
A pure price model in a NEW file `game_camp/src/economy/supply_demand.rs`. No game state, no file reads, no trader. Input: stock counts, base counts, config numbers. Output: a price multiplier and new stock counts. Tests in a NEW file `game/tests/all/supply_demand_tests.rs`.

## Work
1. Create `game_camp/src/economy/supply_demand.rs` (under ~150 lines):
   - `#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)] #[serde(default, rename_all = "camelCase")] pub struct SupplyDemand { pub enabled: bool, pub min_mult: f32, pub max_mult: f32, pub sensitivity: f32, pub sell_cap_factor: f32 }`.
   - `Default`: enabled true, min_mult 0.5, max_mult 2.0, sensitivity 1.0, sell_cap_factor 1.5. Tag each number `// new: DECISIONS 2026-12-06 (Claude default, owner may change)`. Data file values come in R94-02 and must match.
   - `pub fn validate(&self) -> bool`: min_mult > 0, max_mult >= min_mult, sensitivity >= 0, sell_cap_factor >= 1.0, all finite.
   - `pub fn price_multiplier(stock: u32, base: u32, cfg: &SupplyDemand) -> f32`:
     - if `!cfg.enabled` or `base == 0`: 1.0.
     - `r = stock as f32 / base as f32`; `mult = 1.0 + cfg.sensitivity * (1.0 - r)`; clamp to `[min_mult, max_mult]`.
     - Result is always finite and inside the clamp.
   - `pub fn adjusted_price(base_price: i32, mult: f32) -> i32`: 0 stays 0; otherwise `floor(base_price * mult)`, at least 1. Never negative. Non-finite mult is treated as 1.0.
   - `pub fn stock_after_sale(stock: u32, base: u32, sold: u32, cfg: &SupplyDemand) -> u32`: `stock + sold`, capped at `floor(base * cfg.sell_cap_factor)`. If `base == 0` or `!enabled`, return `stock` unchanged. Never overflows (use saturating add).
2. Add to `game_camp/src/economy/mod.rs`: `mod supply_demand;` and `pub use supply_demand::{SupplyDemand, price_multiplier, adjusted_price, stock_after_sale};`. This is the one shared-file edit you are allowed (see common, shared-line rule). Keep the rest of mod.rs unchanged.
3. Do not touch `rules.rs`, `trader.rs`, `config.rs` or any UI (R94-02 and R94-04 own them).

## Tests (`game/tests/all/supply_demand_tests.rs`, new; add `mod supply_demand_tests;` to `game/tests/all/main.rs` only to run the gate, then revert it and write the line under Worker notes)
- `r94_multiplier_full_stock_is_one`: stock == base gives 1.0.
- `r94_multiplier_empty_shelf_is_max_sensitivity`: stock 0, base 10, sensitivity 1.0 gives 2.0 (clamped to max 2.0).
- `r94_multiplier_overstock_clamps_to_min`: stock 30, base 10 gives 0.5 (min).
- `r94_multiplier_half_stock`: stock 5, base 10 gives 1.5.
- `r94_multiplier_zero_base_or_disabled_is_one`: base 0 gives 1.0; `enabled: false` gives 1.0 for any stock.
- `r94_multiplier_always_inside_clamp`: loop stock 0..=200 for base 1, 7, 40 and sensitivities 0.0, 0.5, 3.0; every result in `[min, max]` and finite.
- `r94_adjusted_price_floors_and_keeps_zero`: `adjusted_price(10, 1.25) == 12`, `adjusted_price(1, 0.5) == 1`, `adjusted_price(0, 2.0) == 0`, `adjusted_price(5, f32::NAN) == 5`.
- `r94_stock_after_sale_caps_at_factor`: base 10, cap 1.5 -> stock 14 + sold 5 gives 15; stock 0 + sold 3 gives 3; base 0 gives unchanged stock.
- `r94_validate_rejects_bad_numbers`: min 0, max < min, negative sensitivity, cap < 1.0, NaN each return false; `Default` returns true.
- `r94_serde_defaults_fill_missing_keys`: `serde_json::from_str::<SupplyDemand>("{}")` equals `Default`; a partial `{"minMult": 0.25}` keeps the other defaults.

## Files
- NEW `game_camp/src/economy/supply_demand.rs`
- EDIT `game_camp/src/economy/mod.rs` (two lines only)
- NEW `game/tests/all/supply_demand_tests.rs`
- Shared, revert after gate: `game/tests/all/main.rs`

## Worker notes
- Shared line for main.rs (added only to run the gate, then reverted): `mod supply_demand_tests;`
- Shared edit in `game_camp/src/economy/mod.rs` (kept): `mod supply_demand;` after `mod rooftop_stock;`, and `pub use supply_demand::{adjusted_price, price_multiplier, stock_after_sale, SupplyDemand};` after the rooftop line.
- Numbers: all five defaults carry `// new: DECISIONS 2026-12-06` tags. None without a tag.
- The full gate failed once only because `assets/models.pack` (git-ignored) was missing in the new worktree. I copied it from the main checkout. Not committed.
- Open question: none for this task.

## Gate report
- date: 2026-12-06
- base: main
- files changed (5): game_camp/src/economy/mod.rs, game_camp/src/economy/supply_demand.rs, game/tests/all/main.rs, game/tests/all/supply_demand_tests.rs, tasks/R94-01-supply-demand-logic.md
- tests passed: 3244
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
