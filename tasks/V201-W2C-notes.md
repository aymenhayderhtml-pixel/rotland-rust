# Wave 2-C Notes (B009, B014, B019)

## Entries
- **B009 (fixed):** Verified `crash_report/Cargo.toml` has no internal dependencies and `save/Cargo.toml` had no internal dependencies, so adding `crash_report = { path = "../crash_report" }` to `save/Cargo.toml` introduces no dependency cycle. Made `crash_report::folder::civil_from_days` `pub` and replaced the duplicated Howard Hinnant civil-date calculation in `save/src/file.rs::format_utc_timestamp` with `crash_report::folder::civil_from_days(days)`.
- **B014 (fixed):** Extracted the identical 6-digit `parse_hex_color` helper from `rotland_ui/src/camp_ui/draw.rs` and `rotland_ui/src/hub_ui/draw.rs` into `rotland_ui/src/color.rs`, declared `pub mod color;` in `rotland_ui/src/lib.rs`, and replaced both copies with `pub use crate::color::parse_hex_color;`. Left `hud/config.rs` (8-digit alpha + white fallback) and `shop_ui/mod.rs` (caller-supplied fallback) untouched as distinct variants.
- **B019 (fixed for `game/tests/all`):** Added `flat_world_range(radius: i32)` to `game/tests/all/test_util.rs` and delegated `flat_world()` to `flat_world_range(0)`. Replaced the byte-identical origin-chunk copies in `v201_wiring_tests.rs` (`flat_world`) and `player_tests.rs` (`setup_flat_world`) with `crate::test_util::flat_world`, and replaced the chunk-range copies in `spawner_tests.rs`, `dogs_tests.rs`, `animals_tests.rs`, `spawner_city_tests.rs`, `pen_rules_tests.rs`, `vehicles_tests.rs` (+ `vehicles_interact_save_tests.rs`, `vehicles_hill_crash_tests.rs`), `towns_gameplay_tests.rs`, and `flowfield_tests.rs` with `crate::test_util::flat_world_range(...)` (`3`, `2`, `1`). Copies outside `game/tests/all` (`rotland/src/combat.rs`, `rotland/src/shooting/tests_helpers.rs`, `game_player/src/vehicles/camera.rs`) were left untouched per task file scope.

## Tests
- Added `crash_report::folder::tests::civil_from_days_matches_known_dates` (`1970-01-01`, `1969-12-31`, `2000-02-29`, `2026-12-07`, `2100-03-01`).
- Added `save::file::tests::format_utc_timestamp_matches_known_dates` (`1970-01-01T00:00:00Z`, `2000-02-29T00:00:00Z`, `2026-12-07T01:01:01Z`).
- Added `rotland_ui::color::tests::parse_hex_color_reads_six_digits_and_defaults` (`#8a5a2b`, `8A5A2B`, invalid inputs -> `120, 120, 120`).
- No tests changed, renamed, added, or deleted in `game/tests/all`.

## Test count
- Before: 3267 passed
- After: 3270 passed (+3 unit tests in `crash_report`, `save`, `rotland_ui`; `game/tests/all` count unchanged)

## Gate
- `tools/gate.sh`: `GATE: PASS` (`clippy: PASS`, `test: PASS (3270 passed)`, `scope: SKIP (no task Files: line)`, `numbers: PASS (0 checked)`, `unused: PASS`)
