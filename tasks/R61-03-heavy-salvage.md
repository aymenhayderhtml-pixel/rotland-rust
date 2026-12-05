# R61-03: heavy items and the heavy carry rule (pure, wave 1)

Wave 1. Read first: `tasks/R61-common.md` (Speed; Item weight; Shared names 03), `game_core/src/items/def.rs:78-120` (`ItemDef`), `data/items.json` (the `car_parts`, `fuel_can` rows only), `game_core/src/items/inventory.rs:55-90` (slots, count, total weight), `game_player/src/lib.rs` (the `pub mod` list, to see the style).

Test: heavy_

Files: game_core/src/items/def.rs, data/items.json, data/carry.json, game_player/src/heavy_carry.rs, game_player/src/lib.rs (LEAD LINE ONLY), game/tests/all/heavy_tests.rs, game/tests/all/main.rs (LEAD LINE ONLY), tasks/R61-03-heavy-salvage.md

## Goal
A `heavy` flag on a few big items and a pure rule: carrying at least one heavy item gives a walking speed multiplier from data (never zero). Nothing is applied to the player in this task (task 09 does that).

## Do
1. `game_core/src/items/def.rs`: add `#[serde(default)] pub heavy: bool` to `ItemDef` with a doc comment ("Heavy salvage: carrying one slows walking (R61, data/carry.json)"). The existing `ItemDef` derives keep working. Check whether `ItemDef` is built by hand in any test (grep `ItemDef {`); if so the new field needs `heavy: false` there, and those files are then ALSO in your Files list (list them in Worker notes before editing; do not edit files outside the list without saying so).
2. `data/items.json`: add `"heavy": true` to `car_parts` and `fuel_can`. Nothing else changes in those rows. Add no other item (the lead decides more later).
3. `data/carry.json` (NEW): 
   ```json
   {
     "_why": {
       "heavySpeedMul": "Walking speed while carrying at least one heavy item. Multiplies after water and crawl. New: DECISIONS 2026-12-05 (lead default; owner to tune). Never 0."
     },
     "heavySpeedMul": 0.8
   }
   ```
4. NEW `game_player/src/heavy_carry.rs` (under 120 lines):
   - `pub struct HeavyCarryConfig { pub speed_mul: f32 }` with `pub fn from_json(text: &str) -> Result<HeavyCarryConfig, String>` (reads `heavySpeedMul`), and `pub fn validate(&self) -> Result<(), String>` that rejects values outside `0.3..=1.0` (the 0.3 floor is a rule: walking never stops; it is a number in Rust, so tag it `// new: DECISIONS 2026-12-05 (walking never stops)`).
   - `pub fn carries_heavy(inv: &Inventory, items: &ItemRegistry) -> bool`: true when any slot's item def has `heavy == true`. Use the registry lookup the inventory already uses (grep `fn def` / `registry` in `inventory.rs`).
   - `pub fn heavy_speed_mul(carries: bool, cfg: &HeavyCarryConfig) -> f32`: `cfg.speed_mul` when `carries`, else `1.0`.
5. `game_player/src/lib.rs`: LEAD LINE `pub mod heavy_carry;` (write it in Worker notes; add only for the gate, then revert).

## Tests (`game/tests/all/heavy_tests.rs`, NEW; prefix `heavy_`)
- `heavy_json_has_the_speed_key` (the real `data/carry.json` loads; value 0.8).
- `heavy_validate_rejects_zero_and_above_one` (0.0, 0.2, 1.01 are errors; 0.3 and 1.0 pass).
- `heavy_items_json_flags_only_the_big_salvage` (`car_parts` and `fuel_can` have `heavy`; `scrap_metal`, `wood`, `rifle` do not: use the real registry).
- `heavy_carries_heavy_needs_one_heavy_item` (empty bag false; a bag with `wood` false; with `fuel_can` true).
- `heavy_speed_mul_is_one_when_not_carrying` and `heavy_speed_mul_is_config_when_carrying`.
- `heavy_old_inventory_save_without_flag_still_loads` (an item save JSON for a plain item loads; the flag is only in the item def, so this is a check that nothing else changed).

Use the item fixtures the other `game/tests` use (grep `ItemRegistry::` in `game/tests/all/`).

## Do not
- No change to the player's speed (task 09). No UI text (the HUD may say the bag is heavy later; not in R61). No save key.
- No logging in `game_player`.

## Worker notes
- Files changed: `game_core/src/items/def.rs` (new field `heavy` and `heavy: false` in `Default`), `data/items.json` (`"heavy": true` on `car_parts` and `fuel_can` only), `data/carry.json` (new), `game_player/src/heavy_carry.rs` (new), `game/tests/all/heavy_tests.rs` (new), this task file.
- Hand-built `ItemDef` literals: only `rotland_ui/src/hub_ui/item_text.rs:187` (`..Default::default()`), so nothing else needed `heavy: false`.
- Test access: `game` already depends on `game_player`, so the tests use `game_player::heavy_carry::...` directly. No facade (`game/src/lib.rs`) line is needed.
- LEAD LINES (added only for the gate, then reverted; the lead must add them):
  - `game_player/src/lib.rs`: `pub mod heavy_carry;` (placed after `pub mod hit_feel;`)
  - `game/tests/all/main.rs`: `mod heavy_tests;` (placed after `mod motor_save_tests;`)
- JSON numbers: `data/carry.json` `heavySpeedMul` 0.8 (plus `_why` text). `data/items.json`: `car_parts` `heavy` true, `fuel_can` `heavy` true (no other value changed). Rust number: `MIN_SPEED_MUL` 0.3 tagged `// new: DECISIONS 2026-12-05 (walking never stops)`.
- Gate: quick PASS (`heavy_` 7 tests). Full gate: clippy PASS, tests PASS (2752). The gate's scope check fails only on the two LEAD LINE files above, because they are in the scope list without backticks; they are reverted now, so the scope check will pass after the lead adds them back.
- Environment note: `assets/models.pack` (gitignored) was missing in this worktree, which made 6 `horse_ride`/`horse_view` tests fail with "No such file". I copied it from `/home/aymen/Documents/rotland-rust/assets/models.pack` (not committed). The fix is for the lead's worktree setup, not this task.
- Open question: none. `carries_heavy` is not yet used by the player (task 09).

## Gate report
- date: 2026-12-05
- base: main
- files changed (8): data/carry.json, data/items.json, game_core/src/items/def.rs, game_player/src/heavy_carry.rs, game_player/src/lib.rs, game/tests/all/heavy_tests.rs, game/tests/all/main.rs, tasks/R61-03-heavy-salvage.md
- tests passed: 2752
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
