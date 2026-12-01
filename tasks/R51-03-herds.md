# R51-03: wild horse herd placement (plains) & herd behaviour

Wave 1. Read first: `tasks/R51-common.md`, `world/src/generator.rs`, `world/src/loot.rs`, `world/src/roads/mod.rs`, `game_world/src/animals/{ai,ai_states,manager_update,spawner}.rs`.

Test: horse_herd

Files: data/horse_herds.json, world/src/horse_spots.rs, world/src/horse_spots/config.rs, world/src/horse_spots/trips.rs, world/src/horse_spots/util.rs, world/tests/horse_spots_tests.rs, game_world/src/horse_herds/mod.rs, game_world/src/horse_herds/herd.rs, game_world/src/horse_herds/ai.rs, game_world/src/horse_herds/motion.rs, game_world/src/horse_herds/separation.rs, game/tests/all/horse_herd_tests.rs, game/tests/all/horse_herd_tests/sync_and_flight.rs, game/tests/all/horse_herd_tests/motion_rules.rs, game/tests/all/horse_herd_tests/spacing.rs, tasks/R51-03-herds.md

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
- Finished the unfinished rework from the handover patch on top of `t3/061d61b8`. Read every changed function against LEAD FIXES 5, 6 and 14. Changed: herd separation, horse splitting, tests. Checked: sync, one flight direction, throttle, `turn_towards`, `hit_wild`, `set_calm_hold`, `take`.
- What was missing or wrong in the unfinished patch:
  - `world/src/horse_spots.rs` was 371 lines (over ~300). Split into `horse_spots/config.rs` (HerdPlaceConfig), `horse_spots/trips.rs` (trip stats), `horse_spots/util.rs` (hash and geometry). Logic unchanged; per-seed numbers re-checked after the split.
  - Spacing: `separate_living_horses` pushed horses apart with no speed budget, so a push could add to a frame's move beyond `gallopSpeedMps x dt`. My first fix (push with a per-frame budget) failed the new spacing tests (2.16 m apart in flight, 2.058 m at frame 17), so I replaced it: `cancel_crowding_moves` (new `separation.rs`) cancels this frame's move for any horse pair that would end closer than `minSpacingM`. Nothing is pushed, so the speed limit and the blocked check hold by construction. Trade-off: converging horses stall for a few frames (yaw still turns); a wanderer's target is re-picked.
  - Tests: the unfinished patch's test file had no speed-limit-with-spacing test (added `horse_herd_b5b`), and its file was 409 lines, now split into `game/tests/all/horse_herd_tests/{sync_and_flight,motion_rules,spacing}.rs`.
- Trip proof (`flock /tmp/rotland-heavy.lock cargo test horse_spots -- --nocapture`, run after the split; same numbers in the first run):
  - seed 42: herds=92, tested=100, hits=85, rate=0.850
  - seed 7: herds=95, tested=100, hits=76, rate=0.760
  - seed 13: herds=105, tested=100, hits=86, rate=0.860
  - seed 99: herds=92, tested=100, hits=77, rate=0.770
  - seed 2026: herds=101, tested=100, hits=88, rate=0.880
  - All five seeds pass `tested == 100` and `hits/tested >= 0.70`. No threshold lowered, no trip made easier. Test time: 3 world tests in 0.29 s (first run 1.04 s).
- Mutation checks (each rule broken on its own via the quick gate, restored after; each test failed):
  - Test 1 (b1): `sync_spots` ignores herds near the player -> `horse_herd_b1` fails: `left 0, right 3` (herd removed while next to the player).
  - Test 2 (b2): each horse flees from its own spot instead of one herd direction -> `horse_herd_b2` fails: `herd 201 horses 0,1 spread 101.4 m > 25 m`.
  - Test 3 (b3): throttle ignores rear/flee/hurt -> `horse_herd_b3` fails: `frame 4: jumped 2.250 m > 0.472 m`.
  - Test 4 (b4): `turn_towards` snaps instantly -> `horse_herd_b4` fails: `expected 3.1 across +PI, got -3.0000002` (also seen in the combined run).
  - Test 5 (b5, b5b): `cancel_crowding_moves` is a no-op -> `horse_herd_b5` fails: `calm step 19: overlap 2.451 < 2.5`; `horse_herd_b5b` fails: `frame 17: 2.058`.
  - All five broken together (one run): b1, b2, b3, b4 and b5 failed. b5b passed in that run because the per-horse direction break spreads horses apart; with only the cancel removed it fails (above).
- Test list (game, filter `horse_herd`): 14 passed. Covered: config load, graze/wander, crouch/walk never scare, sprint/noise scare, rear only close, throttle + one-frame noise, blocked strip, calm hold + take + killed skip, boxed-in, b1 sync, b2 one direction (centre + edge), b3 120 m speed cap, b4 turn, b5 spacing (calm + flight + blocked wall, start check), b5b tight flight speed + spacing.
- Data `data/horse_herds.json`: keys with `_why`: cellSizeM, spawnChance, herdMin, herdMax, coreMarginM, sightRangeM, roadPadM, memberMinDistM, memberMaxDistM, maxSlopeDeg, lakeShorePadM, indoorsPadM, settlementClearPadM, trailHalfWidthM, highwayHalfWidthM, cityRoadHalfWidthM, cellEdgePadM, coatCount, wanderRadiusM 18.0, grazeMinSec 4.0, grazeMaxSec 9.0, bodySeconds 15.0, hurtSeconds 0.5, despawnPadM 35.0, turnRateDegPerSec 180.0, minSpacingM 2.5.
- Values NOT in the JSON, still hard-coded defaults in `HerdStepConfig::default()`, for 06a to fill from `HorseConfig` (and `HorseHerds::new(cfg)` takes that config): `walk_speed_mps` 1.6, `trot_speed_mps` 4.0, `gallop_speed_mps` 9.0, `sprint_threshold_mps` 4.8, `scare_sprint_range_m` 16.0, `loud_noise_min_radius_m` 12.0, `rear_range_m` 7.0, `rear_seconds` 0.9, `flee_seconds` 6.0, `active_radius_m` 180.0, `throttle_radius_m` 90.0, `throttle_step_sec` 0.25, `max_health` 100.0.
- Shared lines (added for testing, reverted before commit; add them when integrating):
  - `world/src/lib.rs`: `pub mod horse_spots;` and `pub use horse_spots::{HerdPlaceConfig, HerdSpot, TripStats, herd_spots_near, plains_trip_sight_rate, plains_trip_stats};` (rustfmt split over 4 lines).
  - `game_world/src/lib.rs`: `pub mod horse_herds;` (after `guns_fire`) and `pub use horse_herds::*;` (after `pub use guns_fire::*;`).
  - `game/src/lib.rs`: add `horse_herds` to the `pub use game_world::{...}` list: `pub use game_world::{animals, crows, dogs, grenade, guns_fire, horse_herds, horses, melee, melee_guard, projectiles, radio, safe_house};`
  - `game/tests/all/main.rs`: `mod horse_herd_tests;`
- Final signatures (for 06a and 06b):
  - `world::HerdPlaceConfig::{from_repo() -> Result<Self,String>, load_from_file(path)}`, `Default`; `world::HerdSpot { herd_uid: u64, center: Vec3, member_offsets: Vec<(u64, Vec3, u8)> }`.
  - `world::herd_spots_near(world: &WorldGenerator, center_xz: Vec2, radius_m: f32, cfg: &HerdPlaceConfig) -> Vec<HerdSpot>`; `world::plains_trip_sight_rate(...) -> f32`; `world::plains_trip_stats(...) -> TripStats { tested, hits, herds }`.
  - `game_world::horse_herds::HerdStepConfig::{from_repo() -> Result<Self,String>, load_from_file(path)}`, `Default`, camelCase serde.
  - `game_world::horse_herds::turn_towards(yaw: f32, wanted: f32, max_delta: f32) -> f32`.
  - `HorseHerds::{new(config: HerdStepConfig), set_first_id(id: u64), sync_spots(&mut self, spots: &[HerdSpot], skip: &HashSet<u64>, player_pos: Vec3), step_herds(&mut self, dt: f32, player_pos: Vec3, player_crouch: bool, player_sprint: bool, player_speed: f32, noises: &[(Vec3, f32)], ground: &dyn Fn(f32, f32) -> f32, blocked: &dyn Fn(f32, f32) -> bool) -> Vec<u64>, set_calm_hold(&mut self, id: u64, hold: bool), spook_herd(&mut self, herd_uid: u64, from: Vec3), take(&mut self, id: u64) -> Option<WildHorse>, hit_wild(&mut self, id: u64, damage: f32, from: Vec3) -> bool (true = died now), horses(&self) -> impl Iterator<Item = &WildHorse>}`. `HorseHerds` has a public `config` field and `Default`.
  - `WildHorse { pub id, pub wild_uid, pub herd_uid, pub coat_idx: u8, pub position: Vec3, pub yaw: f32, pub health: Health, pub clip: String, pub state: WildHorseState, pub speed: f32, pub home: Vec3, pub calm_hold: bool }` + `is_dead()`. `WildHorseState { Calm, Graze, Wander, Rear, Flee, Dead }`.
- Known gaps and open questions:
  - Not run in the game (no screenshot, no FPS). Tests cover the rules only.
  - Scope check: `tools/gate_checks.py` reads `Files:` from main's copy of this task file. The 7 new files (`world/src/horse_spots/{config,trips,util}.rs`, `game_world/src/horse_herds/separation.rs`, `game/tests/all/horse_herd_tests/{sync_and_flight,motion_rules,spacing}.rs`) and the 4 shared files therefore show as "outside Files:" until the lead merges this task file. Expected, not a code problem.
  - `horse_herd_b5`/`b5b` cover the spacing rule with hand-made spots; real spots are checked by `horse_spots_multi_seed_valid_and_deterministic` (member spacing >= 2.5 m).
  - `#[allow(clippy::too_many_arguments)]` on `step_herds`: the signature is fixed by LEAD FIXES 5 (self + 8 arguments).

## Gate report
- date: 2026-12-01
- base: main
- files changed (20): data/horse_herds.json, game/src/lib.rs, game/tests/all/horse_herd_tests/motion_rules.rs, game/tests/all/horse_herd_tests.rs, game/tests/all/horse_herd_tests/spacing.rs, game/tests/all/horse_herd_tests/sync_and_flight.rs, game/tests/all/main.rs, game_world/src/horse_herds/ai.rs, game_world/src/horse_herds/herd.rs, game_world/src/horse_herds/mod.rs, game_world/src/horse_herds/motion.rs, game_world/src/horse_herds/separation.rs, game_world/src/lib.rs, tasks/R51-03-herds.md, world/src/horse_spots/config.rs, world/src/horse_spots.rs, world/src/horse_spots/trips.rs, world/src/horse_spots/util.rs, world/src/lib.rs, world/tests/horse_spots_tests.rs
- tests passed: 2048
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
