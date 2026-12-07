# V201-A Notes (v2.0.1 Clean-up)

## Items Removed
### Dead pub items (Audit Section 1) and test lines that only tested them
- `EconomyConfig` type alias (`game_camp/src/economy/config.rs`, `game_camp/src/economy/mod.rs`) — unused anywhere.
- `PlacementError` type alias (`game_camp/src/building/plan.rs`) — removed alias and `_alias_check` line in `game/tests/all/building_tests.rs`.
- `seconds_to_break` (`game_camp/src/building/breach/crowd.rs`, `mod.rs`) — removed function and `seconds_to_break_matches_the_simulation_shape` in `game/tests/all/breach_tests.rs`.
- `SiegeSystem::under_attack`, `SiegeSystem::tracked_attackers` (`game_camp/src/building/siege.rs`) — removed methods and their assertion lines in `game/tests/all/siege_tests.rs` (`alert_fraction` and timer reset checks remain).
- `GuildManager::pay_recruit_wages` (`game_camp/src/guild/manager.rs`) — removed redundant wrapper and its test lines in `game/tests/all/guild_tests.rs`.
- `CampUpgradeState::has_walls` (`game_camp/src/camp_upgrades/types.rs`) — removed method and 2 assertion lines in `game/tests/all/camp_upgrades_tests.rs`.
- `WALLET_SAVE_ID` (`game_camp/src/economy/wallet.rs`, `mod.rs`) — unused (`save::Systems.wallet` is a typed struct field).
- `STATS_SAVE_ID`, `STATS_LOAD_ORDER` (`game_core/src/profile_stats/mod.rs`) — unused (`save::Systems.stats` is a typed struct field); removed 2 assertion lines in `game/tests/all/profile_stats_tests.rs`.
- `hud_elements_overlap`, `damage_screen_point` (`game_core/src/hud_math.rs`) — removed functions and their assertion lines in `game/tests/all/hud_math_tests.rs`.
- `SPECIAL_KINDS` (`game_zombie/src/spawner.rs`) — removed constant and `SPECIAL_KINDS.contains` assertion in `game/tests/all/biome_zombies_tests.rs`.
- `InfluenceMaps::weakest_camp_sector` (`game_zombie/src/influence/maps.rs`) — removed method and `breaches_pick_the_weak_sector` unit test.
- `ladder_prompt` (`game_player/src/ladders/end.rs`, `mod.rs`) — removed function and `ladder_prompt` assertions in `game/tests/all/ladders_tests.rs`.
- `CarCamera::toggle_hood` (`game_player/src/vehicles/camera.rs`) — removed method and `toggle_hood` lines in unit test.
- `describe_gauge` (`game_player/src/vehicles/gauge.rs` deleted, `mod.rs`) — removed file/export and `test_gauge_describe_formatting` in `game/tests/all/vehicles_tests.rs`.
- `ClockChanges::new_day`, `Clock::with_minutes_per_game_hour`, `Clock::is_day` (`world/src/time.rs`) — removed methods and updated unit tests in `world/src/time.rs`.
- `loot_rolls_bonus_for_tier`, `roll_crate_item_count` (`world/src/loot.rs`) — removed functions and `tier_3_crates_roll_more_items_than_tier_1_with_same_seed` in `world/tests/biome_scatter_tests.rs`.
- `KIND_CLEAR`, `KIND_FOG` (`engine/src/render/weather.rs`) — removed `pub const` declarations and moved test-only constants into `#[cfg(test)] mod tests`.
- `SkinInstance::hit_flash` (`engine/src/render/skinned.rs`) — removed `pub` visibility, kept `#[cfg(test)] fn hit_flash` for `with_hit_flash` unit tests.
- `format_item_name` (`rotland_ui/src/hub_ui/item_text.rs`) — removed function and `test_format_item_name`.
- `Hud::notify_at` (`rotland_ui/src/hud/manager.rs`) — removed method and its 2 calls in `test_hud_lifecycle_and_events`.

### Top-10 Item 10
- `plan_hand_in` (`game_camp/src/guild/task_hooks.rs`) — removed function (`plan_hand_in_for` stays) and its tests/block in `game/tests/all/guild_task_hook_tests.rs`.
- `draw_bounty_tracker` (`rotland_ui/src/camp_ui/draw_bounties.rs`, `mod.rs`) — removed function, its private `draw_outline_text` helper, and unused egui imports.

## Items Kept and Why
- **Owner-deferred KEEP list (per instructions):** `combat_xp_for_kill`, `add_sprint_distance`, `AgilityTracker`, everything in `game_core/src/skills/`, `sell_to_trader`, `sell_price_now`, `run_day_sim` (used by simulator tests), `LivingWorld::threat_level`.
- **Save-ID constants wired into real save code (same string literals, no save format change):**
  - `BANK_SAVE_ID` (`"bank"`) -> used in `rotland/src/camp/persist.rs` (`save_into`, `load_from`).
  - `TRADER_SAVE_ID` (`"trader"`) -> used in `rotland/src/camp/persist.rs` (`save_into`, `load_from`).
  - `DOG_SAVE_ID` (`"dog"`) -> used in `rotland/src/app/save_load.rs` and `rotland/src/app/start_world/restore.rs`.
  - `CAR_SYSTEM_ID` (`"cars"`) -> used in `rotland/src/app/save_load.rs` and `rotland/src/app/start_world/restore.rs`.
- **Test-infrastructure / data-validation helpers used by live tests of real systems/data:**
  - `validate_items` (`game_core/src/loot/table.rs`) — validates `data/loot_tables.json` against `data/items.json` across 5 integration test files (`biome_keys_tests.rs`, `climb_loot.rs`, `loot_tests.rs`, `places_loot.rs`, `towns_gameplay_tests.rs`).
  - `validate_weapons` (`game_core/src/items/registry.rs`) — validates `data/items.json` against `data/weapons.json` across 3 integration test files (`items_tests.rs`, `new_weapons.rs`, `weapons_new_tests.rs`).
  - `CampGuards::update_clear` (`game_camp/src/camp_guards/guards.rs`) — convenience wrapper used by 6 core guard behaviour tests in `game/tests/all/camp_guards_tests.rs`.
  - `WeatherState::set_weather` (`world/src/weather/mod.rs`) — test-setup helper (`fade_t` is private) used by 3 integration tests in `world/tests/weather_tests.rs`.
  - Test-only-by-design helpers (`apply_trunk_action`, `forget_for_test`, `*_for_test` in `brain_extras.rs`) — intentionally test-only.

## Duplicates Merged (and Remaining Duplicates)
### Merged into `game_core/src/dir.rs` (exact copies)
- Added `pub fn yaw_facing(dir: Vec2) -> f32` (`(-dir.x).atan2(-dir.y)`) in `game_core/src/dir.rs` (re-exported via `game::yaw_facing`) with unit test `test_yaw_facing_cardinal`.
- Replaced `yaw_facing` / `yaw_for_direction` copies with `game::yaw_facing` in:
  - `rotland/src/boat_world/motor_spots.rs`
  - `rotland/src/boat_river.rs` (and callers `rotland/src/boat_river_tests.rs`, `rotland/src/app/test_flags/river_flags.rs`, `rotland/src/dev_panel/boat_spots.rs`)
  - `rotland/src/horse_tame_play/run/helpers.rs` (re-exported via `rotland/src/horse_tame_play/run.rs`)
  - `rotland/src/app/metro_flags/geometry.rs` (re-exported via `rotland/src/app/metro_flags.rs`)
- Replaced inline `Vec3::new(-sy, 0.0, -cy)` / `Vec3::new(cy, 0.0, -sy)` with `game_core::dir::yaw_forward` / `yaw_right` in:
  - `game_player/src/hit_react.rs` (both sites)
  - `game_player/src/vault.rs`
  - `game_player/src/player.rs`
  - `game_world/src/melee_guard.rs`

### Not merged (listed per instructions)
- `world/src/lake/island_spots.rs:48` (`yaw_facing`): `world` is a dependency of `game_core`, so calling `game_core` would create a crate dependency cycle.
- `game_zombie/src/wandering_herds/state.rs:71` (`yaw_from_dir`): adds a zero-length guard (`dir.length_squared() < 1e-8`), so not an exact copy.
- `game/tests/all/motor_boat_tests.rs:60` and `game/tests/all/boats_tests.rs:80` (`yaw_facing`): untouched per rule against editing `game/tests/all/` outside dead-item test removal.
- Other non-yaw duplicates in Audit Section 3 left untouched: `flat_world()` test fixtures (20 copies), `smoothstep` / `smoothstep_01` (2 copies), and `from_repo` loaders (88 copies).

## DECISIONS.md Rows Added
- `2026-11-22`: Build-mode placement ghost UI colours/offsets and camp-upgrade card/detail/progress layout spacing (49 tags).
- `2026-11-23`: 0.2 push constants across humanoid animation/IK/aim/blend, companion tuning/movement, siege/fishing/swimming/boat motion, special zombie constants, and view/test helpers (435 tags).
- `2026-11-24`: Hit-react, vault, first-person weapon sway, and procedural animation tuning (covers non-melee `2026-11-24` tags alongside the existing Melee v2 row).

## Verification
- Test count: `3252 passed`
- GATE line: `GATE: PASS`
