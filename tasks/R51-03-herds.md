# R51-03: wild horse herd placement (plains) & herd behaviour

Wave 1. Read first: `tasks/R51-common.md`, `world/src/generator.rs`, `world/src/loot.rs`, `world/src/roads/mod.rs`, `game_world/src/animals/{ai,ai_states,manager_update,spawner}.rs`.

Test: horse_herd

Files: data/horse_herds.json, world/src/horse_spots.rs, world/tests/horse_spots_tests.rs, game_world/src/horse_herds/mod.rs, game_world/src/horse_herds/herd.rs, game_world/src/horse_herds/ai.rs, game_world/src/horse_herds/motion.rs, game/tests/all/horse_herd_tests.rs, tasks/R51-03-herds.md

## Goal
Place deterministic wild horse herds (3-5 horses) in the plains, clear of water, buildings, towns, settlements, and roads; prove they are common on plains trips across multiple seeds; and implement cheap herd behaviour (graze, wander, flee together, throttle/skip when far, wild hurt/die).

## Do
1. `world/src/horse_spots.rs`:
   - `HerdPlaceConfig` (values in `R51-common.md`, loaded from `data/horse_herds.json`, LEAD FIXES 6), `HerdSpot { pub herd_uid: u64, pub center: Vec3, pub member_offsets: Vec<(u64, Vec3, u8)> }`.
   - `herd_spots_near(gen: &WorldGenerator, center_xz: Vec2, radius_m: f32, cfg: &HerdPlaceConfig) -> Vec<HerdSpot>`: scans grid cells (`cell_size_m` 260 m) inside `core_margin_m` (2400 m) overlapping `center_xz ± radius_m`. Deterministic hash from `(gen.seed(), cx, cz)` picks candidate spot + 3..=5 member offsets (`~3-6 m` apart) + coat index `0..4`.
   - Reject any center OR member spot where: `gen.biome(x,z) != BiomeId::Plains`; in lake (`shore_distance <= 2.0`) or river (`water_at.is_some()`); in settlement clear zone (`SettlementGround::in_clear_zone(..., 15.0, cfg.clear_radius)`); in `city`, `metro`, or `towns`; `gen.indoors(x,z)` (also check ±4 m); within `road_pad_m` + half-width of `roads().distance_to_road` or `city.road`; or slope > 25 deg.
   - `plains_trip_sight_rate(gen: &WorldGenerator, trips: usize, trip_len_m: f32, cfg: &HerdPlaceConfig) -> f32`: deterministic helper sampling straight `trip_len_m` (e.g. 600 m) segments across core plains and returning fraction passing within `cfg.sight_range_m` (110 m) of a herd.
2. `world/tests/horse_spots_tests.rs`:
   - Multi-seed check (seeds `42, 7, 13, 99, 2026`): every spot & member is `BiomeId::Plains`, dry (`water_at` None, lake `shore_distance > 0`), `!indoors`, off roads/towns/city/settlements, grounded at `gen.height(x,z)`, herd sizes in `3..=5`, deterministic (calling twice yields identical spots).
   - Commonness check: over 5 seeds (`42, 7, 13, 99, 2026`), `plains_trip_sight_rate` >= 0.70 (print per-seed rates; fail if 0 trips tested).
3. `game_world/src/horse_herds/` (`mod.rs`, `herd.rs`, `ai.rs`, `motion.rs`):
   - `HerdStepConfig` (`Default`, wired from `HorseConfig` in R51-06a), `WildHorseState { Calm, Graze, Wander, Rear, Flee, Dead }`.
   - `HorseHerds`: spawns/despawns herds from `&[HerdSpot]` excluding `tamed_wild_ids: &HashSet<u64>`, tracks `herd_uid` so an alert/flee/shot on one member triggers the whole herd (`Rear` first if threat within `rear_range_m`, then `Flee` at `gallop_speed_mps` away from threat).
   - Throttling: herds beyond `active_radius_m` (180 m) are skipped/despawned; herds between `throttle_radius_m` (90 m) and `active_radius_m` update on a `throttle_step_sec` (0.25 s) accumulator instead of every frame.
   - `hit_wild(&mut self, id: u64, damage: f32, from: Vec3) -> bool`: lowers health, triggers herd flee (`hurt` clip), sets `Dead` (`die` clip, body timer) at 0 HP; returns no loot/drops.

## Shared lines (revert before commit; list in Worker notes)
- `world/src/lib.rs`: `pub mod horse_spots;` and `pub use horse_spots::{HerdPlaceConfig, HerdSpot, herd_spots_near, plains_trip_sight_rate};`
- `game_world/src/lib.rs`: `pub mod horse_herds;` and `pub use horse_herds::*;`
- `game/src/lib.rs`: `pub use game_world::horse_herds;`
- `game/tests/all/main.rs`: `mod horse_herd_tests;`

## Required checks
- `game/tests/all/horse_herd_tests.rs`: herd graze/wander, herd-wide flee on sprint/gunshot/hit, rear only when close, far-herd throttle skips intermediate frames, `tamed_wild_ids` skipped on spawn, wild shot -> hurt -> die.
- `tools/gate.sh --task tasks/R51-03-herds.md` in FOREGROUND -> `GATE: PASS`.

## Do NOT touch
`data/horse.json`, `game_world/src/horses/`, `rotland/`, `tools/blender/`, `assets/`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Follow `R51-common.md` LEAD FIXES 2, 3, 5 and 6. The function list in fix 5 is exact, because 06a and 06b build on it.
- The 0.70 trip rate must hold for EVERY seed, not just on average. Trips start in plains and stay in plains for at least 80% of their length. Print trips, hits and herd count per seed. If a seed fails, report it and suggest new placement numbers; don't lower the bar or make trips easier.
- Extra tests: a herd fleeing towards a blocked strip never enters it; a one-frame noise scares a throttled herd (90-180 m away, noise radius big enough); a crouching or walking player 2 m away doesn't scare the herd; `set_calm_hold` keeps a horse still for 10 s and a scare ends it; `take` removes the horse and `sync_spots` with its uid in `skip` doesn't bring it back; a killed horse doesn't come back after leaving and returning.

## Worker notes
- Files added/changed:
  - `data/horse_herds.json`: placement config with `_why` per key (`cellSizeM: 260.0`, `spawnChance: 0.85`, `herdMin: 3`, `herdMax: 5`, `coreMarginM: 2400.0`, `sightRangeM: 110.0`, `roadPadM: 10.0`, plus slope, shore, indoors, settlement, and road half-width constants).
  - `world/src/horse_spots.rs`: `HerdPlaceConfig` (`from_repo`, `load_from_file`, `Default`), `HerdSpot`, `herd_spots_near`, `plains_trip_sight_rate`.
  - `world/tests/horse_spots_tests.rs`: multi-seed (`42, 7, 13, 99, 2026`) validation (plains, dry, `!indoors` ±4 m, clear of settlements/city/metro/towns/roads/city.road, grounded, slope <= 25 deg, size 3..=5, deterministic) and `plains_trip_sight_rate >= 0.70` per seed.
  - `game_world/src/horse_herds/{mod.rs,ai.rs,motion.rs,herd.rs}`: `HerdStepConfig`, `WildHorseState`, `WildHorse`, `HorseHerds` implementing LEAD FIXES 2, 3, 5 (`sync_spots`, `step_herds`, `set_calm_hold`, `spook_herd`, `take`, `hit_wild`, `horses`, `set_first_id`).
  - `game/tests/all/horse_herd_tests.rs`: 7 tests covering graze/wander, crouch/walk close calm, sprint/noise scare + close-only rear, 90-180 m throttle + 1-frame noise wakeup, blocked-strip steering + boxed-in stop, `set_calm_hold`, `take` + `skip`, `hit_wild` hurt/die + no respawn after leaving/returning.
- Exact shared lines (reverted before commit; add when integrating):
  - `world/src/lib.rs`:
    `pub mod horse_spots;`
    `pub use horse_spots::{HerdPlaceConfig, HerdSpot, herd_spots_near, plains_trip_sight_rate};`
  - `game_world/src/lib.rs`:
    `pub mod horse_herds;`
    `pub use horse_herds::*;`
  - `game/src/lib.rs` (add `horse_herds` to `pub use game_world::{...}`):
    `pub use game_world::{animals, crows, dogs, grenade, guns_fire, horse_herds, melee, melee_guard, projectiles, radio, safe_house};`
  - `game/tests/all/main.rs`:
    `mod horse_herd_tests;`
- Wiring notes for R51-06a / R51-06b:
  - `HorseHerds::new(HerdStepConfig { ... })` or `herds.config` maps 1:1 to `HorseConfig` fields (`walk_speed_mps`, `trot_speed_mps`, `gallop_speed_mps`, `sprint_threshold_mps`, `scare_sprint_range_m`, `loud_noise_min_radius_m`, `rear_range_m`, `rear_seconds`, `flee_seconds`, `active_radius_m`, `throttle_radius_m`, `throttle_step_sec`, `max_health`).
  - `HorseHerds::hit_wild` returns `true` when the horse dies on that hit (`died_now`), matching `Animals::hit`.
  - Parameter `gen` in `herd_spots_near` / `plains_trip_sight_rate` is named `world` in Rust 2024 (`gen` is a reserved keyword); public signature types and order match `R51-common.md`.
- Gate & unproven notes:
  - Full gate with shared lines added passed `clippy: PASS`, `test: PASS (2025 passed)` (including `3` `horse_spots` + `7` `horse_herd` tests), `numbers: PASS (20 checked)`, `unused: PASS`, total wall time `1m11.1s`. `scope` failed solely on the 4 shared files above because `gate_checks.py` checks against `Files:` at `main`; shared files were reverted before commit.
  - Per-seed trip rates/counts and exact `world` test-binary runtime were not directly visible because `tools/gate.sh` hides passing test stdout and per-binary timing, and direct `cargo` runs are disallowed.

## Gate report
- date: 2026-12-01
- base: main
- files changed (12): data/horse_herds.json, game/src/lib.rs, game/tests/all/horse_herd_tests.rs, game/tests/all/main.rs, game_world/src/horse_herds/ai.rs, game_world/src/horse_herds/herd.rs, game_world/src/horse_herds/mod.rs, game_world/src/horse_herds/motion.rs, game_world/src/lib.rs, world/src/horse_spots.rs, world/src/lib.rs, world/tests/horse_spots_tests.rs
- tests passed: 2025
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
