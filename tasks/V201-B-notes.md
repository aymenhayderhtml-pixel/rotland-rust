# V201-B Notes: Shared Test Helper & Split Big Test Files

## Summary
- **Test count before:** 3261
- **Test count after:** 3261
- **Gate result:** `GATE: PASS` (`clippy: PASS`, `test: PASS (3261 passed)`, `numbers: PASS (0 checked)`, `unused: PASS`)

---

## 1. Shared `flat_world()` Helper (`game/tests/all/test_util.rs`, 12 lines)
Created `game/tests/all/test_util.rs` exporting `pub fn flat_world() -> PhysicsWorld` (single origin chunk `(0, 0)`), registered as `mod test_util;` in `game/tests/all/main.rs`.

### Copies merged (9 byte-identical `(0, 0)` chunk copies in `game/tests/all/`)
1. `game/tests/all/gun_tests.rs`
2. `game/tests/all/horse_zombie_hits_tests.rs`
3. `game/tests/all/melee_tests.rs`
4. `game/tests/all/siege_hooks_tests.rs`
5. `game/tests/all/stalker_wiring_tests.rs`
6. `game/tests/all/vault_tests.rs`
7. `game/tests/all/zombie_brain_tests.rs`
8. `game/tests/all/zombie_extras_tests.rs`
9. `game/tests/all/zombie_tests.rs`

### Copies left as-is (differ in chunk coverage or outside `game/tests/all/`)
- `game/tests/all/` with `-3..=3` chunk grid (6 files):
  - `game/tests/all/animals_tests.rs`
  - `game/tests/all/dogs_tests.rs`
  - `game/tests/all/pen_rules_tests.rs`
  - `game/tests/all/spawner_city_tests.rs`
  - `game/tests/all/spawner_tests.rs`
  - `game/tests/all/vehicles_tests.rs` (`pub(crate) fn flat_world()` shared with the split vehicle test files)
- `game/tests/all/` with `-1..=1` chunk grid (1 file):
  - `game/tests/all/flowfield_tests.rs`
- `game/tests/all/` with `-2..=2` chunk grid (1 file):
  - `game/tests/all/towns_gameplay_tests.rs`
- Also left untouched in `game/tests/all/`: `player_tests.rs` (`setup_flat_world()`, different helper name).
- Outside `game/tests/all/` (left untouched per scope):
  - `game_player/src/vehicles/camera.rs`
  - `rotland/src/shooting/tests_helpers.rs`
  - `rotland/src/combat.rs`

---

## 2. Split of the 10 Largest Test Files (all resulting files < 400 lines)

1. **`game/tests/all/building_tests.rs`** (900 -> 3 files)
   - `game/tests/all/building_tests.rs`: 318 lines (config & placement errors + shared `test_ground_flat`, `test_unblocked`)
   - `game/tests/all/building_snap_collapse_tests.rs`: 264 lines (edge snap, door toggle, support collapse, refund)
   - `game/tests/all/building_state_damage_tests.rs`: 326 lines (save round-trip, rotation transforms, damage/repair, queries, raycast)

2. **`game/tests/all/special_zombie_tests.rs`** (895 -> 4 files)
   - `game/tests/all/special_zombie_tests.rs`: 306 lines (shared `DT`, `FLOAT_EPS`, `load_cfg` + brute tests)
   - `game/tests/all/special_screamer_tests.rs`: 161 lines (screamer windup, interrupt, call/retreat, cooldown)
   - `game/tests/all/special_crawler_tests.rs`: 178 lines (crawler lurk, lunge, recover, lunge damage)
   - `game/tests/all/special_zombie_general_tests.rs`: 263 lines (cross-kind same-pos, dt stability, non-lethal hit, IDs, JSON numbers)

3. **`save/tests/saves.rs`** (838 -> hub + 3 submodules in `save/tests/saves/`, single test program)
   - `save/tests/saves.rs`: 38 lines (hub with `#[path = "saves/..."]` modules, `TempDirGuard`, `PRE_R46A_SAVE`)
   - `save/tests/saves/roundtrip.rs`: 381 lines (save file, dropped items, weapons, settlements, camp upgrades, base parts)
   - `save/tests/saves/slots.rs`: 221 lines (slot info, protected path guard, Godot import, defaults, slot bounds)
   - `save/tests/saves/compat.rs`: 211 lines (Godot fixture, old save compatibility, pre-R46a & subway crates)

4. **`game/tests/all/horse_taming_tests.rs`** (814 -> 3 files)
   - `game/tests/all/horse_taming_tests.rs`: 236 lines (config, coats/modes, trust/feeding + `bag_with`)
   - `game/tests/all/horse_taming_scare_tests.rs`: 264 lines (scares, rear/recover, shot+noise, win-back)
   - `game/tests/all/horse_taming_follow_save_tests.rs`: 323 lines (follow/stay, teleport, save round-trip, orbit & gait stability)

5. **`game/tests/all/vehicles_tests.rs`** (808 -> 3 files)
   - `game/tests/all/vehicles_tests.rs`: 288 lines (config, flat physics settle/throttle/steer/brake/run-over + `-3..=3` `flat_world`)
   - `game/tests/all/vehicles_hill_crash_tests.rs`: 270 lines (wheel draw state, hill climb/hold, handbrake drift, wall crash, flip recovery)
   - `game/tests/all/vehicles_interact_save_tests.rs`: 259 lines (enter/exit, save round-trip, refuel, gauge, spawn rules, repair, doors/trunk)

6. **`game/tests/all/camp_nights_tests.rs`** (761 -> 3 files)
   - `game/tests/all/camp_nights_tests.rs`: 303 lines (config, calendar, ring math, away sim, repair, save/load, event messages + `base_input`)
   - `game/tests/all/camp_nights_siege_breach_tests.rs`: 273 lines (near attacks, breach, pending yard return, HUD/test mode, morning drop/cap)
   - `game/tests/all/camp_nights_probe_tests.rs`: 196 lines (probe sim helper & 6 night-probe tests)

7. **`game/tests/all/guild_task_hook_tests.rs`** (758 -> 3 files)
   - `game/tests/all/guild_task_hook_tests.rs`: 336 lines (hand-in planning, application, radius, targeted `plan_hand_in_for` + shared helpers)
   - `game/tests/all/guild_task_explore_tracker_tests.rs`: 251 lines (explore radius/case, throttle, abandon, ready events, tracker rows)
   - `game/tests/all/guild_task_data_tests.rs`: 185 lines (data roll integration test & hook config loading)

8. **`world/src/lake/tests.rs`** (680 -> hub + 3 submodules in `world/src/lake/tests/`)
   - `world/src/lake/tests.rs`: 12 lines (hub with `mod` lines and `load_test_cfg`)
   - `world/src/lake/tests/layout.rs`: 299 lines (config, determinism, opposite city, distance, depth, zones, docks, village lots, fishing spots)
   - `world/src/lake/tests/world_placement.rs`: 239 lines (carving, region, worldgen integration, sand paint, trees, dock props, deck y)
   - `world/src/lake/tests/mesh_and_props.rs`: 150 lines (water mesh manifold/bounds/triangles, buoy & boat prop rules)

9. **`game/tests/all/zombie_extras_tests.rs`** (645 -> 2 files)
   - `game/tests/all/zombie_extras_tests.rs`: 376 lines (shared rig/brain/sense helpers + scream, eat, bang, safe zone, unreachable)
   - `game/tests/all/zombie_extras_crawl_steer_tests.rs`: 269 lines (crawler leg hits, wall steering, stuck escape, herd alert radius)

10. **`game/tests/all/siege_tests.rs`** (588 -> 2 files)
    - `game/tests/all/siege_tests.rs`: 272 lines (shared helpers + hit interval, brute vs walker, doors, breaking & collapse)
    - `game/tests/all/siege_tactics_balance_tests.rs`: 322 lines (range, non-chasing, wall behind, max attackers, timer cleanup, alert fade, JSON balance)
