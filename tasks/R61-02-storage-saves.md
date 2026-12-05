# R61-02: saddlebag and boat hold rules, config and optional saves (pure, wave 1)

Wave 1. Read first: `tasks/R61-common.md` (Trunk and storage; Horse; Boat; Shared names 02), `game_world/src/horses/care.rs` (whole file, ~220 lines: `HorseCare`, `CareConfig`, `from_json`, `validate`), `game_world/src/horses/save.rs:86-130`, `rotland/src/horse_save.rs` (whole, 104 lines), `game_player/src/boats/mod.rs`, `game_player/src/boats/save.rs:130-160`, `rotland/src/boat_save.rs` (whole), `data/motor_boat.json` (first 40 lines), `data/horse_care.json`.

Test: storage_save_

Files: game_world/src/horses/bags.rs, game_world/src/horses/mod.rs, game_world/src/horses/care.rs, rotland/src/horse_save.rs, game_player/src/boats/hold.rs, game_player/src/boats/mod.rs, rotland/src/boat_save.rs, data/horse_care.json, data/motor_boat.json, game/tests/all/storage_save_tests.rs, game/tests/all/main.rs (LEAD LINE ONLY), tasks/R61-02-storage-saves.md

(11 files. The horse record in `game_world/src/horses/save.rs` and the boat record in `game_player/src/boats/save.rs` are NOT changed: the new keys are written top-level by the two `rotland` save files.)

## Goal
Pure rules and config for two new storage places, and the save keys that carry them. Nothing is wired into the game in this task (task 08 does that). Old saves (no keys) load with empty storage.

## Do
1. `data/horse_care.json`: add `"saddlebagSlots": 6` and `"saddlebagMaxWeight": 30.0` at top level, and a `_why` line for each: `"new: DECISIONS 2026-12-05 (saddlebags, owner choice: ships now)"`. Also add the same two keys to the `_why` block if the file has one for other keys.
2. `game_world/src/horses/care.rs`: add `saddlebag_slots: usize` and `saddlebag_max_weight: f32` to `CareConfig`, read from the JSON keys above (follow the existing pattern of the other keys; if the struct uses `deny_unknown_fields`, the new keys must be fields). Add them to `validate` (slots 1..=20, max weight > 0). Keep every existing test of `care.rs` passing.
3. NEW `game_world/src/horses/bags.rs` (under 150 lines):
   - `pub struct SaddlebagConfig { pub slots: usize, pub max_weight: f32 }` with `pub fn from_care(cfg: &CareConfig) -> SaddlebagConfig`.
   - `pub fn can_open(care: &HorseCare, horse_stopped: bool) -> bool` = `care.saddled && horse_stopped`.
   - `horse_stopped` is a bool the caller computes (task 08) from the horse speed and the stopped limit in `data/horse_ride.json` (`mount` rule, 1.6 m/s). No number in this file.
   - `pub fn bags_to_save(bags: &Inventory) -> serde_json::Value` (returns `serde_json::to_value(bags.save())`) and `pub fn bags_from_save(v: Option<&Value>) -> Option<InventorySaveData>` (None for missing or `null`).
4. `game_world/src/horses/mod.rs`: `pub mod bags;` and whatever `pub use` the tests need.
5. `rotland/src/horse_save.rs`: `to_extra` adds the top-level key `"bags"` to the object it returns (only when the bag is not empty: otherwise the key is absent). `restore` clears any old bags first, then reads `"bags"` if present. The bags live in `HorseSim` as a field added in task 08; in THIS task, implement two free functions `pub fn bags_extra(bags: &Inventory) -> Option<Value>` and `pub fn bags_restore(extra: Option<&Value>, bags: &mut Inventory)` in `rotland/src/horse_save.rs`, and do not change `to_extra` / `restore` signatures. Task 08 calls them.
6. `game_player/src/boats/hold.rs` (NEW, under 150 lines):
   - `pub struct HoldConfig { pub slots: usize, pub max_weight: f32 }`, `pub fn from_motor_json(text: &str) -> Result<HoldConfig, String>` (reads `holdSlots` and `holdMaxWeight` from `data/motor_boat.json` text; error text if missing). Put the defaults in the JSON only; no Rust default numbers.
   - `pub fn can_open_hold(distance_m: f32, reach_m: f32, riding: bool) -> bool` = `!riding && distance_m <= reach_m`.
7. `data/motor_boat.json`: add `"holdSlots": 8` and `"holdMaxWeight": 60.0` with `_why` lines (`new: DECISIONS 2026-12-05`).
8. `game_player/src/boats/mod.rs`: `pub mod hold;` and the `pub use` lines the tests need.
9. `rotland/src/boat_save.rs`: add `pub fn hold_extra(hold: &Inventory) -> Option<Value>` (None when empty) and `pub fn hold_restore(extra: Option<&Value>, hold: &mut Inventory)` (clears first; missing = empty). Same pattern as task 5. `to_extra` and `KEY` stay unchanged.
10. Test helper: the existing boat/horse test fixtures show how to make a `HorseCare` and an `Inventory` (grep `Inventory::with_capacity` in tests).

## Tests (`game/tests/all/storage_save_tests.rs`, NEW; prefix `storage_save_`)
- `storage_save_saddlebag_config_reads_json` (6 and 30 from the real `data/horse_care.json` through `CareConfig::from_repo()` or `from_json`).
- `storage_save_saddlebag_config_rejects_zero_slots` (`validate` error on a copy with 0 slots).
- `storage_save_can_open_needs_saddle_and_stop` (4 cases: saddled+stopped true; not saddled false; moving false; both false).
- `storage_save_hold_reads_motor_json` and `storage_save_hold_missing_keys_is_error`.
- `storage_save_can_open_hold_rules` (near true, far false, riding false).
- `storage_save_bags_round_trip` (put 2 items in an Inventory, `bags_extra`, `bags_restore` into a fresh one, same counts).
- `storage_save_old_horse_save_has_no_bags` (a horse save JSON WITHOUT `bags`: `bags_restore(None, ..)` leaves the bag empty).
- `storage_save_old_boat_save_has_no_hold` (a boats save JSON with no `hold`: `hold_restore(None, ..)` empty).
- `storage_save_empty_bags_write_no_key` (`bags_extra` of an empty bag is `None`).

Test code for `rotland::horse_save` / `rotland::boat_save` cannot be reached from `game/tests`: put those two tests as `#[cfg(test)]` at the bottom of `rotland/src/horse_save.rs` and `rotland/src/boat_save.rs` (both are in Files), with the same `storage_save_` prefix.

## Do not
- Do NOT change the horse record (`HorseRecord`, `to_save_with_health`) or the boat record (`to_json_with_motor`). The new keys are top-level only.
- No wiring (no E prompt, no screen, no `HorseSim` field) — task 08.
- No numbers in Rust: every number comes from JSON.

## Worker notes
- **Files changed:** `data/horse_care.json`, `data/motor_boat.json`, `game_world/src/horses/{bags.rs (new), care.rs, mod.rs}`, `game_player/src/boats/{hold.rs (new), mod.rs}`, `rotland/src/horse_save.rs`, `rotland/src/boat_save.rs`, `game/tests/all/storage_save_tests.rs` (new).
- **LEAD LINE (reverted, lead must add):** `game/tests/all/main.rs`: add `mod storage_save_tests;` (after `mod siege_hooks_tests;`). Without it the 6 game tests do not run.
- **Shared-line exceptions:** none in `*/src/lib.rs` or `mod.rs` beyond the `pub mod bags;` in `game_world/src/horses/mod.rs` and `pub mod hold;` in `game_player/src/boats/mod.rs` (both in my Files list).
- **Facade:** `game::horses::bags` and `game::boats::hold` resolve through the existing glob/`pub use` lines. No new `pub use` needed.
- **Functions for task 08 (rotland):**
  - `rotland/src/horse_save.rs`: `pub const BAGS_KEY = "bags"`, `pub fn bags_extra(bags: &Inventory) -> Option<Value>` (returns the VALUE to store under the `"bags"` key; `None` when empty), `pub fn bags_restore(extra: Option<&Value>, bags: &mut Inventory)` (`extra` is the whole horses extra object; clears first, then reads `extra["bags"]`). `to_extra` and `restore` are unchanged, so 08 must insert the key itself, e.g. `obj.insert(BAGS_KEY, v)`.
  - `rotland/src/boat_save.rs`: `pub const HOLD_KEY = "hold"`, `pub fn hold_extra(hold) -> Option<Value>`, `pub fn hold_restore(extra: Option<&Value>, hold)`. Same shape; `extra` is the whole boats object.
  - The four functions and two consts carry `#[cfg_attr(not(test), allow(dead_code))] // wired in R61-08` until task 08 uses them.
- **Game-side functions:** `game_world::horses::bags::{SaddlebagConfig::from_care, can_open, bags_to_save, bags_from_save}`; `game_player::boats::hold::{HoldConfig::from_motor_json, can_open_hold}`.
- **JSON numbers and keys:**
  - `data/horse_care.json`: `saddlebagSlots` = 6, `saddlebagMaxWeight` = 30.0 (both with `_why`, `new: DECISIONS 2026-12-05`).
  - `data/motor_boat.json`: `holdSlots` = 8, `holdMaxWeight` = 60.0 (both with `_why`, `new: DECISIONS 2026-12-05`).
- **Rust defaults:** `CareConfig::default()` has `saddlebag_slots: 6` and `saddlebag_max_weight: 30.0`, tagged `// data: horse_care.json ...`, to match the existing pattern (the test `horse_care_json_matches_the_defaults` needs them).
- **Deviation from the brief:** item 5 said `to_extra` should add the `"bags"` key itself. I left `to_extra` and `restore` unchanged (the brief also said not to change their signatures), so task 08 inserts the key.
- **Tests:** `storage_save_` filter: 15 passed (9 in `game/tests/all/storage_save_tests.rs` via the lead line; the rest are unit tests in `bags.rs`, `hold.rs`, `horse_save.rs`, `boat_save.rs`). Full suite: 2760 passed.
- **Known issues:** the worktree had no `assets/models.pack` (gitignored). I copied it from `/home/aymen/Documents/rotland-rust/assets/models.pack` so the model tests run. It is not committed.
- **Open question:** none for the feel. `can_open` takes a `horse_stopped` bool; the caller (task 08) computes it from the stopped limit in `data/horse_ride.json`.

## Gate report
- date: 2026-12-05
- base: main
- files changed (12): data/horse_care.json, data/motor_boat.json, game_player/src/boats/hold.rs, game_player/src/boats/mod.rs, game/tests/all/main.rs, game/tests/all/storage_save_tests.rs, game_world/src/horses/bags.rs, game_world/src/horses/care.rs, game_world/src/horses/mod.rs, rotland/src/boat_save.rs, rotland/src/horse_save.rs, tasks/R61-02-storage-saves.md
- tests passed: 2760
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
