# R56-03: parked cars at gas stations and houses (existing data rules)

Wave 1. Read first: `tasks/R56-common.md` (section 3 and design default 3), `game_player/src/vehicles/spawn_rules.rs`, `game_player/src/vehicles/manager.rs:44-120`, `game_player/src/vehicles/config.rs:70-100`, `data/vehicles.json`, `rotland/src/app/frame_cars.rs:1-60`, `rotland/src/app/frame_sim.rs:40-60`, `rotland/src/app/start_world.rs:285-306`, `rotland/src/car_solid.rs:60-100`, `world/src/generator_contents.rs:40-60`, `world/src/poi.rs:40-80`, Godot `scripts/Vehicles/CarManager.cs:76-90,167-186`.

Test: poi_cars

Files: data/vehicles.json, game_player/src/vehicles/config.rs, rotland/src/car_solid.rs, game_player/src/vehicles/poi_cars.rs, game_player/src/vehicles/mod.rs, game_player/src/vehicles/manager.rs, rotland/src/app/frame_cars.rs, rotland/src/app/frame_sim.rs, game/tests/all/poi_cars_tests.rs, tasks/R56-03-poi-cars.md

## Goal
When a chunk with a gas station or house loads, the existing rule (`spawnChance` 0.35, `spawnBuildings`) may create one parked car beside it, on a clear spot, with colour and fuel from the existing helpers. The car is solid through the existing parked-car colliders.

## Do
1. `poi_cars.rs` (NEW, pure, under 200 lines):
   - `pub fn candidate_parking_spots(poi_xz: Vec2, poi_yaw: f32, half_width: f32, half_depth: f32, gap: f32) -> [Vec2; 4]`: east first (`half_width + gap` along local +x, same formula as `spawn_rules.rs:54-58`), then west (negated), north and south (using `half_depth + gap`, local z). All rotated by `poi_yaw` the same way as `poi_parking_xz`.
   - `pub fn spot_is_clear(footprint_checks: ...)`: a pure function that takes the answers as plain bools/floats, e.g. `pub struct SpotSamples { pub water_in_footprint: bool, pub in_poi_lot: bool, pub tree_in_footprint: bool, pub ground_spread_m: f32 }` and returns `bool` (clear = no water, no lot, no tree, spread <= `maxGroundSpreadM`). Put `maxGroundSpreadM` in `data/vehicles.json` (new key, value 0.6; `// data: vehicles.json maxGroundSpreadM`).
   - `pub fn first_clear_spot(spots: &[Vec2], check: impl Fn(Vec2) -> SpotSamples, ...) -> Option<Vec2>`.
   - Footprint: car half width 0.8, half length 1.9 (`carHalfWidth`, `carHalfLength`), padded by 0.5 m.
2. `manager.rs`: `pub fn ensure_poi_car(&mut self, poi_id: &str, building_id: &str, spot: Vec2, ground_y: f32, poi_yaw: f32, seed: i32) -> bool`:
   - Id `spawn_rules::poi_car_id(poi_id)`; return false when `has_record` already, or `!wants_car(seed, poi_id, building_id, &self.config)`.
   - Colour via `colour_for`, fuel via `fuel_for`, yaw `poi_yaw + FRAC_PI_2` (Godot `CarManager.cs:23`, add as `// godot: CarManager.cs:23`), `at = (spot.x, ground_y + 1.0, spot.y)` (drop 1 m, `CarManager.cs:21`), then `spawn_car` (it stores the record).
   - Do NOT spawn inside `respawn_chunk` (it only revives records).
3. `frame_cars.rs` / `frame_sim.rs`: when a streamer chunk becomes loaded (the loop at `frame_cars.rs:40-44`), for each POI in `world_gen.chunk_contents(coord).0` whose `building_id` is in `cfg.spawn_buildings`, compute `candidate_parking_spots(...)` with `def.lot[0]/2`, `def.lot[1]/2` from `poi_config` (`world/src/poi.rs`), build `SpotSamples` (water: `world.rivers` `water_at` and lake check; lot: `world/src/poi.rs:173` `is_in_any_lot` with `config.lot_margin`; tree: the cheapest reliable check you find in `world/src/scatter.rs` or props from `chunk_contents`; ground spread: height at the 4 footprint corners via `world.height`), call `ensure_poi_car`. Only once per POI: the record id prevents repeats.
   - The helper must pass the world generator and `Cars` into `frame_cars` (add the argument in `frame_sim.rs` where `car_ramming` is called).
4. `game_player/src/vehicles/mod.rs`: `pub mod poi_cars;`.
5. Tests (`game/tests/all/poi_cars_tests.rs`, NEW; lead adds `mod poi_cars_tests;` to `game/tests/all/main.rs`):
   - `candidate_parking_spots` for a house (lot 9x7, yaw 0): east spot is at `(4.5 + 3.5, 0)` from centre; yaw PI/2 rotates it (use the same rotation as `poi_parking_xz`).
   - `wants_car` is true for `gas_station` and `house_small` with `spawnChance` forced to 1.0 (a test config copy) and false for `shed`; false when the roll is above the chance (use `car_roll` with a seed that gives a high roll; find one by search in the test).
   - `ensure_poi_car` twice for the same POI makes ONE record (`car_<poi>`); a record that already exists is kept.
   - Colour is one of `colours`; fuel is between `spawnFuelMinFrac` and `spawnFuelMaxFrac` times the tank.
   - `spot_is_clear`: water true -> false; lot true -> false; tree true -> false; spread above max -> false; all clear -> true.
   - Solid test: the parked car's collider list comes from the pack colliders (`car_solid.rs:68-80`); test with `ParkedCarSolids::with_colliders(...)` that each collider in the list adds one solid (use the default box when the pack is absent). Test EVERY piece of the list, not just the first.
   - Old save: a save JSON with no POI car records still loads (`Cars::from_save` on `{}`).
6. Count stays light: at most one car per POI, and only chunks that are loaded. No per-frame scan of all POIs: check loaded chunks only when a chunk loads (use the existing chunk-loaded event, not every frame) or cache per chunk coord.

## Do not
- No new spawn rules or numbers outside `data/vehicles.json` (only `maxGroundSpreadM`, tagged).
- No sounds. No visual changes to cars.
- Do not edit `rotland/src/app/state.rs`, `rotland/src/main.rs`, `game/src/lib.rs` (lead). Write the exact re-export lines in Worker notes.

## Worker notes
(fill in: files changed; lead lines: `pub mod poi_cars;` already in vehicles mod.rs; re-export lines for `game/src/lib.rs`; `mod poi_cars_tests;` for `game/tests/all/main.rs`; how to see it: `rotland --save-dir=/tmp/r56-saves --broken-loops=cars` (R56-01) and check the gas station; open questions)

## Gate report
(gate writes this)
