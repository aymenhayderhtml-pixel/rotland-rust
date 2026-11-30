# R50 common: motor boat, lake island, river check

Setup and lead loop: `tasks/LEAD.md`. Round plan: `tasks/R50-round.md`. Style: `tasks/R49-common.md`. Plan: `docs/PLAN_1.2.md` (R50 row, "Known traps"). River numbers: `docs/RIVER_BOATS.md`. Decisions: `docs/DECISIONS.md` (2026-11-30 row).

## LEAD FIXES (2026-11-30; these win over anything below or in a task file)
- **Distance signs.** `LakeLayout::shore_distance` is NEGATIVE in water, positive on land. `Island::shore_distance` uses the same sign: `ground_radius - |p - centre| + edge noise` (positive on the island, 0 at its waterline, negative outside). Combined: `max(lake_d, island_d)`.
- **Island place and size:** placed relative to dock 0 (`islandSideM` 90 to the right of the lake-centre-to-dock-0 line, `islandAwayM` 40 back towards the centre; the seed-42 spot is about the old fixed (90, -40)). A fixed offset put the island on the `--boat=trip` route in other layouts (dock turned with camp and city). `groundRadiusM` 34 = the WATERLINE radius. Going inland the beach rises over `beachWidthM` 8 from the water level to `riseM` 2.0, then a flat top of about 26 m radius.
- **Underwater shelf:** depth near the island = `min(old lake depth, smooth_step(0, shelfWidthM, -island_d) * max_depth)`, `shelfWidthM` 50. It is 0 at the waterline, and at most about 1.2 m at 12 m out (where the Deep swim zone starts). No cliff, height is continuous everywhere.
- **One boat list.** The motor boat is a normal `Boat` in `BoatWorld.boats` with id `MOTOR_BOAT_ID` = "motor" (const in `boats/kind.rs`); the river boat has id "river". `BoatKind::of(id: &str)` gives the kind. `Boat` gets no new field and there is no `BoatWorld.motor_boat`. `BoatWorld.motor: MotorState` (not Option) holds the extra state. Get-in, draw and save loops therefore must handle these ids; find every loop over `boats`, and every place that indexes it.
- **Paddling** works when the boat is repaired and the engine can't run (no fuel OR health 0): forward AND backward AND turning, `paddleSpeedMps`. Above that speed it first coasts down (`coastDecelMps2`). Otherwise the boat gets stuck nose-in at a shore.
- **`MotorStep`** = `{ moved_m, blocked, engine_on, out_of_fuel, bump_speed }` (bump_speed = speed just before a block, else 0).
- **Repair API** (replaces `repair_needs` / `repair_step`): `repair_cost(state, cfg) -> Vec<(String, u32)>` lists what to show; `try_repair(state: &mut MotorState, have: &dyn Fn(&str) -> u32, cfg) -> Option<Vec<(String, u32)>>` repairs and returns exactly the items the caller removes. Wreck: needs all of `repairStart`, then health = `startRepairHealth`. Repaired but damaged: uses ONE item, scrap_metal first, else car_parts. Full health or items missing: `None` and nothing changes. `repairItems` is therefore an ordered list `[{"item": "scrap_metal", "health": 25}, {"item": "car_parts", "health": 60}]`.
- **E near the motor boat:** wreck -> repair. Repaired -> E gets in. Repair and refuel of the repaired boat happen WHILE STANDING beside it, with the same key and style the car uses for refuel/repair (read `frame_world/car_interact.rs` and copy it, no new controls); they never block getting in.
- `litresPerMetre` is 0.01 (one can = about 1 km, 20 l = about 2 km).
- **Seated pose:** a new clip `boat_motor` (R50-09), NOT `car_sit_drive`. It faces the bow with one hand on the tiller.
- **Tests that need `rotland` or `rotland_ui` code live in that crate** (a `#[cfg(test)]` module or `<name>_tests.rs` beside the file, like `boat_tests.rs`; add it to your Files). `game/tests/all` can only see the library crates (`game`, `world`, `humanoid`...).
- **No save guard task.** It was dropped; every game run must pass `--save-dir=/tmp/r50-saves`.
- Commits: base your branch on the LOCAL `r50` branch. Shared `mod` line for tests: as written below.

## Goal
One motor boat is a goal. It starts wrecked on the lake island's beach. The player rows to it (R49 rowing boat), repairs it with bag items, fuels it, then drives it: fast, inertia, a seated pose, a running engine that zombies hear, damage and a broken engine that can be repaired again. On the same lake there is one island with a fishing cabin, loot, zombies and 2-3 wrecks. River boats only if `docs/RIVER_BOATS.md` passes (it passed: one rowing boat on `mire_creek`, task R50-08).

## Owner choices (decided, do not ask again)
- ONE motor boat. Starts WRECKED (model `motor_boat_wrecked`) on the island's beach. After repair it is the `motor_boat` model and floats beside the island.
- Repair with items already in the bag, found by pressing E; the prompt lists have/need. Then fuel with the existing `fuel_can`. Start fuel 0 (no engine without fuel).
- Driving: same E/W/S/A/D as rowing. About 3x rowing cruise speed, with inertia; wider turns at speed; its own slower reverse. Seated pose with a hand on the tiller. Chase camera slightly further back than the rowing boat.
- Fuel burns per metre and per second. With no fuel it coasts to a stop and the player can get out. With no fuel or a broken engine the player can paddle very slowly (about 0.8 m/s), silently.
- Engine noise: a running engine adds noise events like the car. Idle radius smaller than full throttle. NO sounds at all.
- Health: zombies that can reach the boat damage it; hard bumps into docks or shore at speed do small damage. At 0 the engine is broken (slow paddling only; no sinking; the boat is never lost). Repairable again with the same kind of items.
- HUD: a small fuel and health readout while seated, reusing the car HUD bars (`rotland_ui/src/hud/vehicle.rs`).
- Save: new optional fields in the existing boats save (kind, repaired, fuel, health, found), all with defaults. Old R49 saves (rowing boats only) load and get the wrecked motor boat at the island.
- Map: the motor boat gets its own marker ONLY after it is found (found = within `foundRadiusM` 25 m once, saved).
- Island: real walkable ground above the water, beach all round so boats can land, trees and bushes and rocks, a small fishing cabin with 2-4 loot containers and a few zombies, 2-3 wrecks with loot in shallow or reachable water. The map shows the island.
- Test flags extend `--boat=` (see Shared names). They work only with a scratch save dir.
- Models are DONE on this branch (`tools/blender/boats/motor_boat.py`, commit 58d10e4). The baked pack does NOT have them yet (see Step 0).

## Step 0 (lead, before any game run)
`assets/models.pack` (git-ignored, 117 MB, built 2026-11-29 15:50) has `rowing_boat`, `rowing_oar`, `rowboat_flipped`, `bridge_wood` but NOT `motor_boat` or `motor_boat_wrecked` (python byte count = 0). Run `flock /tmp/rotland-heavy.lock cargo run --release -p baker` in `/home/aymen/Documents/rotland-r50` after R50-03 merges. Game-run worktrees copy that pack into their `assets/` first.

## Checked facts (read in the code, line numbers as of r50 716e500)
- Start seed 42: `rotland/src/app/startup.rs:26`, `state.rs:399`. Generator: `WorldGenerator::from_data_dir(seed, data)` (`world/src/generator_world.rs:139`); game uses `game::load_world_generator` (`start_world.rs:76`).
- Lake (seed 42): centre (529,-1679), radius (260,200), water_level 5.55, shore 128 points. Depth: 8.00 m at the centre, 7.1-7.9 m within 40 m of it, 5.1-6.2 m at 80 m. Shore is 199-258 m from the centre in all 8 directions. Docks (3, `data/lake.json` docks): dock 0 start (528,-1478) end (528,-1498), deck 5.95; dock 1 end (483,-1502); dock 2 end (436,-1512). The dock 0 end is about 181 m from the centre.
- ALL lake queries go through `LakeLayout::shore_distance` (`world/src/lake/layout.rs:154`, negative in water). `depth_at` (`:169`), `zone_at` (`:188`), `contains_region` (`:202`), `water_bounds` (`:211`), `build_water_mesh` (`:218`) -> `world/src/lake/mesh.rs:52` builds the water sheet from the SIGN of `shore_distance` on a 5 m grid (`water_grid_cell`). So an island must enter through `shore_distance`.
- Ground: `LakeLayout::ground_height` (`world/src/lake/height.rs:39`) carves the bed to `water_level - depth_at` inside the water and a flat beach outside. Called from `world/src/terrain_shape.rs:158` (`lake_layout.ground_height`) inside the terrain height. Chunk ground heights come from `WorldGenerator::sample` (`generator.rs:320` `build_chunk_ground`), so physics ground and visible ground both follow `ground_height`.
- Paint: `LakeLayout::paint` (`height.rs:65`), called from `world/src/terrain_paint.rs:167`. Island land must keep the grass palette (ground must stay green).
- Water is drawn by `rotland/src/water_view.rs:40` `lake_mesh_vertices` (cache key uses only water_level and centre: a new island needs the key changed or it is stale in one process only). Swim rule: `rotland/src/app/frame_sim_player.rs:104-146`, `game_player/src/swimming.rs:114` `is_on_dock`, `:143` `evaluate_water`.
- Lake props per chunk: `world/src/lake/place.rs:27` `place_lake_props` (docks, the 2 `rowboat_flipped` beach boats via `BEACH_MODELS` at `:19`). Called from `world/src/generator_contents.rs:120-122`. Village lots at `generator_contents.rs:71-80`.
- Map: `rotland_ui/src/map_ui/draw_lake.rs:196-215` paints the water as a fan from the centre over `lake.shore` (so the island would be painted over). Camp-side lake map data: `game_camp/src/map/lake.rs:84` (shore simplified), `:168` (explored check). Minimap: `rotland/src/app/minimap_draw.rs:276`, `minimap_cache.rs:265,279`.
- Loot: `world/src/loot.rs:12` `LootSpot { crate_id, position, yaw, biome, tier, table: Option<String>, model: Option<String> }`. Crates per chunk: `world/src/generator_contents.rs:362` `chunk_crates`, `:373` `chunk_crates_from` (uses `LootPlacer::place`). Loot tables: `data/loot_tables.json` has `cabin`, `barn`, `house` etc. Subway loot shows an explicit-spot pattern (`world/src/metro/subway_loot.rs:24`).
- POI cabin: `data/poi.json` id `cabin`, lot [6,5], `lootTable` "cabin", `zombies` [1,2].
- POI zombies: `game_zombie/src/poi_zombies/manager.rs:37` `PoiZombies`.
- Props that exist (`tools/blender/props/`): `rowboat`, `rowboat_flipped`, `bush_01`, `rock_01..03`, `boulder_big`, `tree_pine_01/02`, `tree_broadleaf_01`, `tree_birch`, `reeds`, `cattails`, `lily_pads`, `fishing_rack`, `barrel_rusty`, `water_barrel`, `crate_loot`, `buoy`, `dock_section`, `dock_end`, `log_fallen`, `stump`, `car_wreck` (cars only).
- Items (`data/items.json`, verified ids): `fuel_can`, `scrap_metal`, `car_parts`, `gun_parts`, `battery`. Car repairs: `game_player/src/vehicles/manager.rs:260` `repair` (scrap_metal, +50), `:276` `repair_with_parts` (car_parts, +150). Fuel: `:321` (fuel_can adds `fuelCanLitres` 10).
- Car fuel and health types: `game_player/src/vehicles/fuel.rs` `CarFuel { new, add, burn, set, fraction, is_empty }`, `health.rs` `CarHealth { new, damage, set, repair, is_wrecked, fraction }`.
- Car noise: `game_player/src/vehicles/car.rs:241-247` (idle radius `noiseRadiusIdle` 40, full `noiseRadiusFull` 80 from `data/vehicles.json`, `NOISE_INTERVAL` 0.5 at `car.rs:14`); horn `hornRadius` 60.
- Car noise LINK (commit ec878a7): `rotland/src/app/frame_cars.rs:62` pushes car noise into `noise_out`, which `frame_sim.rs:166` passes as `actors.scream_noises`; `rotland/src/app/frame_sim_zombies.rs:47` `heard.append(scream_noises)` consumes it the NEXT frame. Zombies update before the cars (`frame_sim.rs:51` vs `:149`). Test: NONE for the car path; only the generic test `game/tests/all/zombie_tests.rs:131` `a_noise_inside_its_radius_is_heard_and_outside_is_not` (pure `hears`).
- Hearing: `game_zombie/src/zombie/senses.rs:19` `Noise { position: Vec3, radius: f32 }`, `:53` `pub fn hears(feet, noise, hearing_multiplier) -> bool` (3D distance <= radius * mult). Import in tests: `game::zombie::{hears, Noise}`.
- Car HUD: `rotland_ui/src/hud/vehicle.rs:13` `VehicleHudInfo { fuel_litres, fuel_fraction, health, max_health, is_empty, is_wrecked, ... }`, `:68` `draw_vehicle_hud`. Bars at `:168-193`.
- Clips: `humanoid/src/car_anim.rs:18` `CAR_SIT_DRIVE_CLIP` = "car_sit_drive" (seated, hands on the wheel); `humanoid/src/boat_anim.rs:7` `BOAT_ROW_CLIP` = "boat_row" (seated, rowing).
- Existing R49 boat code: `game_player/src/boats/{mod,config,motion,seat,save,camera,weapon_rule}.rs`, `game_player/src/riding.rs` (`Riding::{None, Car, Boat, Horse}`, `car_id`, `boat_id`, `is_none`), `rotland/src/boat_world.rs` (`BoatWorld`), `boat_ride.rs` (357 lines: over the 300-line rule, do NOT grow it), `boat_trip.rs` (`--boat=trip`), `boat_save.rs` (`KEY` = "boats"), `app/frame_boats.rs`, `render_frame/boats.rs`, `render_frame/boat_pose.rs`, `app/test_flags/boat.rs` (flags dock, rowing, shore, getout, wade, trip), `dev_panel/boat_spots.rs`.
- Save key: `systems.extra["boats"]` (`boat_save.rs:9`). Load: `start_world.rs:195`.
- Motor models: `tools/blender/boats/motor_boat.py`. Constants: `TRANSOM_Y = -1.8` (stern), `SEAT_TOP_Z = 0.30`, `DRIVER_Y = -0.45` (driver seat), tiller arm at y -1.35, z 0.84, grip at (0, -1.08, ~0.84), fuel can on the stern sheet (`_fuel_tank`, line 47), outboard propeller at y -2.16, cowling top z 0.86, `WRECK_ROLL = 0.22` rad, `WRECK_DROP` z -0.10. Hull from `boat_parts.py`: `HALF_LEN = 1.8` (length 3.6 m, bow +Y), `SIDE_PROFILE` max 0.70 (half beam 0.70 m), same as `rowing_boat`. Export origin: bottom centre of the bounding box (`tools/blender/common.py:228`: x,y centred on the bbox, z = lowest point), NO grip. So the exported seat and tiller points differ from the build coordinates by that shift: R50-03 measures them after the export and writes them to Worker notes. Budget 2500 tris (`motor_boat.py:19`). Actual triangle count NOT measured by the scout.
- Test flags: `rotland/src/app/test_flags/boat.rs:25-30` (`dock`, `rowing`, `shore`, `getout`, `wade`, `trip`). No scratch-dir guard was found in `test_flags/mod.rs` (grep); the R50-04 task adds it for the new flags only.
- Dock spot and rowing numbers: see `data/boats.json` (current values: `minWaterDepthM` 0.1, `hullHalfWidthM` 0.7, `hullHalfLengthM` 2.0, `cruiseSpeedMps` 2.5, `chaseCamDistanceM` 4.5, `chaseCamHeightM` 2.2, `getInRangeM` 2.5, `getOutRangeM` 3.0). The old R49-04 notes said 0.6 m: obsolete.
- Rivers: `docs/RIVER_BOATS.md`. Rivers never reach the lake (nearest 1190 m).
- Decision table: `docs/DECISIONS.md` table ends at line 91 (last row R49-10 trip arrival radius). The R50 row goes after it.

## Shared names and signatures (parallel tasks use these EXACTLY)
World (`world/src/lake/island.rs`, R50-02):
- `pub struct Island { pub centre: Vec2, pub ground_radius: f32, pub beach_width: f32, pub rise: f32 }`
- `Island::shore_distance(&self, p: Vec2) -> f32` (positive on the island land, negative in its water).
- `Island::ground_height(&self, p: Vec2, water_level: f32) -> Option<f32>` (Some inside the island land and its beach blend).
- `LakeLayout.island: Option<Island>` (new field; `None` on the old layout). `LakeLayout::shore_distance` becomes `max(lake_d, -island_d)`.
- `pub fn island_from_config(lake_centre: Vec2, dock0_end: Option<Vec2>, cfg: &IslandConfig) -> Island` (centre = `island_centre`: dock-relative, see `islandSideM`/`islandAwayM`; no dock: fixed +Y direction).
Motor rules (`game_player/src/boats/`, R50-01):
- `pub enum BoatKind { Rowing, Motor }` (file `boats/kind.rs`), `Default` = Rowing.
- `pub struct MotorConfig` (serde, camelCase, `from_repo()` reads `data/motor_boat.json`, `Default` = same values). File `boats/motor_config.rs`.
- `pub struct MotorState { pub repaired: bool, pub health: f32, pub fuel: f32, pub found: bool }` (file `boats/motor_state.rs`). `MotorState::wreck()` = not repaired, health 0, fuel 0, found false.
- `pub fn motor_step(boat: &mut Boat, state: &mut MotorState, controls: BoatControls, dt: f32, lake: &LakeLayout, cfg: &MotorConfig) -> MotorStep` (file `boats/motor_motion.rs`). `MotorStep { moved_m: f32, blocked: Option<StepEvent>, engine_on: bool, out_of_fuel: bool }`.
- `pub fn motor_noise(state: &MotorState, throttle: f32, pos: Vec3, cfg: &MotorConfig) -> Option<(Vec3, f32)>` (file `boats/motor_noise.rs`; the same tuple shape as cars: `(position, radius)`; None when the engine is off).
- `pub fn bump_damage(speed: f32, cfg) -> f32`, `pub fn zombie_damage(dt: f32, cfg) -> f32` (file `boats/motor_damage.rs`).
- `pub fn repair_step(state: &mut MotorState, item: &str, cfg) -> bool`, `pub fn repair_needs(state, cfg) -> Vec<(String, u32)>` (file `boats/motor_repair.rs`).
Boats save (R50-01 owns `boats/save.rs` changes): `BoatRecord` gains `kind` (default "rowing"), `repaired`, `fuel`, `health`, `found` (defaults: `repaired` false only for motor records; the missing motor record = a new wreck at the island).
Rotland (R50-06a/06b): `BoatWorld` gains `pub motor: Option<MotorState>` and `pub motor_boat: Option<Boat>` (06a). The motor boat id is `"motor"`. The ride uses `Riding::Boat("motor".into())`.
Test flags (R50-04): `--boat=motorwreck|motor|motorout|island|wreck|motortrip`. `motortrip` drives from the island to dock 0's end, gets out, logs `boat trip: out` like `trip`.

## Data keys (owner in brackets; every value has a `_why` line in its file)
`data/motor_boat.json` [R50-01]:
| Key | Value | Source |
|---|---|---|
| `topSpeedMps` | 7.5 | owner: about 3x rowing cruise 2.5 m/s |
| `accelMps2`, `brakeMps2` | 2.0, 3.0 | new: DECISIONS 2026-11-30 |
| `coastDecelMps2` | 0.4 | new: coasts to a stop with no fuel |
| `reverseSpeedMps` | 2.0 | new |
| `turnRateSlowDegPerSec`, `turnRateFastDegPerSec` | 60, 20 | new (wide turns at speed) |
| `paddleSpeedMps` | 0.8 | owner design: slow paddling |
| `tankLitres` | 20.0 | new |
| `startFuelLitres` | 0.0 | owner: no fuel at start |
| `fuelCanLitres` | 10.0 | data: vehicles.json fuelCanLitres (same can) |
| `litresPerMetre` | 0.01 | new (full speed scales it) |
| `idleLitresPerSec` | 0.005 | new (engine on, idle) |
| `maxHealth` | 100 | new |
| `startRepairHealth` | 60 | new (what the first repair restores) |
| `zombieDamagePerSec` | 6 | new |
| `bumpSpeedMps`, `bumpDamage` | 4.0, 5 | new (hard hit into dock or shore) |
| `repairStart` | {"scrap_metal": 4, "car_parts": 1, "battery": 1} | new (items from the bag, moderate counts) |
| `repairItems` | ordered list, see LEAD FIXES | new: HP per item |
| `noiseRadiusIdleM`, `noiseRadiusFullM` | 30, 90 | new (smaller idle) |
| `noiseIntervalSec` | 0.5 | data: car.rs NOISE_INTERVAL |
| `foundRadiusM` | 25 | owner: found within about 25 m |
| `hullHalfWidthM`, `hullHalfLengthM` | 0.7, 2.0 | data: boats.json (read there, do not copy) |

`data/lake.json` island block [R50-02] (new object `island`):
| Key | Value | Source |
|---|---|---|
| `islandSideM` | 90.0 | new: right of the lake-centre-to-dock-0 line, clear of the `--boat=trip` route in every layout |
| `islandAwayM` | 40.0 | new: back from the dock-0 line towards the lake centre |
| `groundRadiusM` | 34.0 | new (waterline radius) |
| `beachWidthM` | 8.0 | new (beach all round, inland from the waterline) |
| `shelfWidthM` | 50.0 | new (shallow shelf: wade and land) |
| `riseM` | 2.0 | new (ground above water) |
| `edgeNoiseM` | 2.5 | new |
| `edgeNoiseWaves` | 3 | new |

`data/island_content.json` [R50-05]: `cabinPoi` "cabin", `cabinContainers` 3 (2-4), `cabinZombies` [1, 2] (copy of poi.json cabin), `wrecks` (3 entries: 2 `rowboat_flipped` + 1 `fishing_boat_wreck` if R50-03 made it), each with `position` (island-relative, metres) and `loot`.

`data/river_boat.json` [R50-08]: one spot on `mire_creek` (see RIVER_BOATS.md, start (2683,-1006), 4074 m stretch), numbers listed there.

## Rules every R50 worker follows
- Read `AGENTS.md`, `tasks/LEAD.md`, this file and your task file. Open only the files your task names. Find code by grep, not by old line numbers (they drift).
- Check `git log --oneline -1` shows commit 716e500 or later. If not: `git merge --ff-only r50` in your worktree (r50 is LOCAL and not pushed; never `origin/main`).
- Edit ONLY the files in your `Files:` line. Shared files (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `game/tests/all/main.rs`, `Cargo.toml`) belong to the lead: add the mod line locally to run the gate, revert it, write it in `## Worker notes`.
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing; full gate before committing; last line `GATE: PASS`. Never run `cargo` or the game outside the gate, except the picture runs the task names. Every cargo or game command under `flock /tmp/rotland-heavy.lock`.
- Do NOT set `CARGO_TARGET_DIR`. Run `tools/seed_target.sh` once in a new worktree.
- Source tags: every number in Rust gets `// data: <file> <key>` or `// new: DECISIONS 2026-11-30 (why)`. Numbers go in the data files above.
- Files under about 300 lines. Pure logic in library crates with unit tests. One game test program: add `mod <name>;` to `game/tests/all/main.rs` through the lead.
- No sounds, ever. Never write to real save folders. Game runs: `ROTLAND_REPO=$PWD`, ALWAYS `--save-dir=/tmp/r50-saves`, pictures to `/tmp/r50-pics/`. Copy `/home/aymen/Documents/rotland-r50/assets/models.pack` into your worktree's `assets/` first (after Step 0). Build the game with `flock /tmp/rotland-heavy.lock cargo build --profile play`, run `target/play/rotland`. LOOK at every picture before you report.
- Blender: only `flock /tmp/rotland-blender.lock blender -b --python <script>`.
- Never `pkill -f`. `git add <your files>` only, never `-A` or `commit -a`. Commit once on your own branch; never push; never touch `main`.
- Fill `## Worker notes` (what changed, shared lines, how to see it, open questions). Do not write your own PASS claim; the gate writes `## Gate report`.
- Ambiguous: write the question under `## Worker notes`; choose the simplest option that matches the existing code.

## Worker notes
