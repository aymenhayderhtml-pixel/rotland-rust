# R46a common: New Halden subway stations (3 stations, dark, loot, zombies)

Setup and lead loop: `tasks/LEAD.md` (worktree per helper, branch per helper, shared lead merge).
Plan: `docs/PLAN_1.1.md` (R46a row; R46b tunnels is NOT this round). Owner choices: `docs/DECISIONS.md` 2026-11-28 row "New Halden subway (R46a, Claude defaults)". Style reference: `tasks/R45-common.md`.

## Goal
Three subway stations under New Halden's centre. Each: 2 street entrances (stair kiosk: steps down, railings, a dead station sign, a roof canopy), a ticket hall (turnstiles, ticket booth, benches, posters, collapsed ceiling tiles, litter), stairs down to a platform, a stopped 3-car train with open doors and loot inside, rubble-blocked tunnel mouths at both platform ends (no tunnel geometry yet: R46b). Pitch dark underground: only the flashlight lights it. Sleeping zombies per station. Loot tables `metro_subway_*`. Map labels "Subway". A test that a pre-R46a save still loads.

## What is true today (checked by Claude 2026-11-28)

### Terrain, colliders, render (the below-ground question)
- The ground is a heightfield per 64 m chunk: `world/src/generator.rs:318` `build_chunk_ground` returns `ChunkGround { coord, heights (33x33), triangles }` (`generator.rs:38`).
- **Render** uses the triangles: `rotland/src/terrain.rs:13` `chunk_vertices`. Back faces are culled (`engine/src/render/pipelines.rs:103`), so from underground the terrain above is invisible.
- **Collision** is a trimesh made from the 33x33 heights: `physics/src/world.rs:75` `add_ground_chunk` / `:83` `add_ground_chunk_deferred`. Cell = `CHUNK_CELL` 2.0 m (`physics/src/world.rs:8`), 32 cells per chunk. The only caller in the game is `rotland/src/streaming_metro.rs:43` (`add_ground_chunk_deferred(b.coord, &b.heights)`).
- `PhysicsWorld::ground_height` (`physics/src/world.rs:261`) casts DOWN from y=1000 and returns the TOP surface. Over a station it returns the roof surface, not the floor below.
- The mover (`physics/src/mover.rs`) is a capsule `move_and_slide`, autostep 0.35 m. Zombies (`rotland/src/zombies/mod.rs:318`) and the player move through it and keep their own Y from physics (gravity in `fall`).
- **Metro ground is FLAT inside the square**: `world/src/metro/layout.rs:234` `height_at` = `site.ground_y`; `:239` `flatten` returns `site.ground_y` inside, blends over the skirt. So a station's Y is `ground_y - depth`, one number. (Check `ground_y` in `world/src/metro/place.rs:31`.)
- Camera: spring-arm raycast only (`game/src/camera_rig.rs:174`). It works underground.

### Stairs and floors (precedent)
- Tower stairs (R43): `tools/blender/towers/stairs.py` builds 10 visual steps and ONE smooth ramp collider per flight (`:145`), plus handrails. Stop-off floors are reached by these stairs and by ladders (`game_player/src/ladders/`).
- The mover does not climb 0.2 m steps reliably by itself: use the smooth ramp collider, not real step colliders.
- Zombie flow fields are 2D: `game_zombie/src/flowfield_scan.rs:16,105` casts UP from 100 m under the terrain and takes the FIRST floor per cell, which is the LOWEST floor. Floors above or below a cell are not separate in the field. Underground chase is therefore unproven: see the RISKS in `R46a-round.md`.
- POI zombie groups wake by height: `game_zombie/src/poi_zombies/manager.rs:165-167` (`wakeHeightM` vs `player.y - site.position.y`), counts from `data/poi.json` (towers use `wakeHeightM` 3.0, e.g. `tw_stair_flight_z`).

### Ground-height callers that would snap underground actors UP to the roof
- `rotland/src/zombies/spawning.rs:125` (ring spawns: `physics.ground_height`).
- `rotland/src/play_metro.rs:153` and `:54` (`metro_spawn_ground`).
- `rotland/src/app/frame_actors_move.rs:125,147` (companions and followers).
- `rotland/src/safe_house_travel.rs:40` (fast travel).
- Rule for R46a: any actor or spawn that is UNDERGROUND (station footprint and y below the street) must use its own floor Y, never `ground_height`. Tasks 04 and 05 handle this.

### Lighting and the flashlight
- Scene light: `rotland/src/app/render_frame.rs:247-268`. The spot comes from `render.flashlight_on` (`:247`, `light::flashlight(camera.position, camera.forward())`). Then `light::at_hour_weather(play.hour, spot, wl)` (`:255`), `sky.apply_biome_fog` (`:260`), `metro_haze::apply` (`:264`), `light::lift_fog_for_height` (`:272`).
- `rotland/src/light.rs:61` `flashlight()`: 25 m range, 30 deg cone, energy 3.0. `light.rs:96` `at_hour` sets sun, moon, sky, ambient and fog.
- Toggle: `rotland/src/app/frame_input.rs:41` (flips `flashlight_on`). Start flag: `--flashlight` (`rotland/src/app/startup.rs:48`). Default is OFF.
- **There is NO underground or indoor concept in lighting.** `generator.indoors` (`world/src/generator.rs:109`) only feeds temperature (`rotland/src/app/frame_warmth.rs:54`). So R46a must ADD an underground lighting override applied last in `render_frame.rs` (task 04 writes the pure function, task 05 hooks it in).

### Loot, save, flags, map
- Loot spots: `world/src/loot.rs:12` `LootSpot { crate_id, position, yaw, biome, tier, table: Option<String>, model }`. Looted state: `game_core/src/loot/state.rs`, saved in `save/src/systems/worldstate.rs:51` `looted`. So station crates need stable `crate_id`s and nothing new in the save.
- Save format: `save/src/file.rs:137` `from_json_str` rejects other versions. Optional fields use serde defaults. Old-save test pattern: `save/tests/saves.rs:776` `old_save_loads_without_base_parts`, fixture `save/tests/fixtures/godot_save.json`.
- Flags: R45 pattern (`tasks/R45-06-flags-map-docs-checks.md`, `rotland/src/app/metro_flags_r44.rs`). Map labels: `rotland_ui/src/metro_ui/draw_map.rs` (`R45MapLabels`, `r45_label_for`).
- Clear zones for surface props: `world/src/generator_contents.rs:97` `keep_scattered_prop` (line 207), and the stadium pattern `world/src/metro/stadium.rs:213` `in_stadium_clear`.
- Model colliders: `tools/blender/common.py:200` `add_collider` (convex parts). Name prefixes with NO collider: `rotland/src/streaming_metro.rs:252` `is_no_collider_prop`.

### Metro grid
- `data/metro.json`: 32x32 blocks, 64 m each (`sizeBlocks` 32, `blockSize` 64), streets 12 m, avenues 20 m every 4 blocks. `centerDistance` 6000.
- The centre block (16,16) is reserved `subway` 1x1 (`reserved` list). Reserved blocks get NO towers (`world/src/metro/towers.rs:72` `Some(_) => {}`). Shape of other reserved kinds: `park` 6,6 3x3; `stadium` 13,4 2x2; `safe_house_tower` 15,15.
- Towers: `world/src/metro/towers.rs:58` `plan_towers(layout, cfg) -> Vec<TowerSpot>`. Use its footprints to keep surface kiosks clear.
- Golden test `world/tests/golden.rs` must stay UNEDITED and green: do not change the layout, only add things.

## Decisions this round follows (DECISIONS 2026-11-28, Claude defaults, owner may change)
1. **Stations (3):** `centre` on the reserved `subway` block (16,16); `west` on block (12,16); `east` on block (20,16). Each station may cover street area underground (underground has no surface rule); only the KIOSKS need surface room, so they go on a block corner with no TowerSpot footprint.
2. **Depths (data, Claude default):** street = `ground_y`. Ticket hall floor = `ground_y - 4.0`, hall height 3.0 m. Platform floor = `ground_y - 8.0`, platform height 3.5 m. The platform stair starts inside the ticket hall's footprint edge (an opening in its floor).
3. **Entrances:** 2 per station, each a stair kiosk 4 m x 8 m on the surface, one shaft (cut in the terrain) down to the ticket hall. Shafts are cut in 2 m grid cells, rounded OUTWARD so no sliver of ground stays.
4. **Sizes:** platform 60 m x 8 m; ticket hall 24 m x 14 m; train 3 cars x 17 m (about 51 m) parked along the platform with doors open onto it; tunnel mouths (rubble plugs) at both platform ends.
5. **Darkness:** underground = inside a station footprint (ticket hall, stairs, platform, shafts) and more than `undergroundBelowM` 1.5 m under the street. Underground lighting: sun 0, moon 0, ambient near 0, black sky, very short fog. The FLASHLIGHT (existing toggle, `F` key, `--flashlight`) is the only light. No automatic flashlight. Instead (task 05): when the player is underground with the flashlight off, show the existing HUD hint/notice "Too dark. Press F for the flashlight." once per descent.
6. **Colliders are pure boxes from world:** the station's walkable floors, walls, ramps (smooth stair ramps), train walls with a door gap, are convex point sets (same shape as model colliders, see `streaming_metro.rs:298` `deck_box_points`). Models are visual only. This makes the walk test possible without the models pack.
7. **Zombies:** per station 3 POI groups (`metro_subway_hall`, `metro_subway_platform`, `metro_subway_train`), counts 2-3 / 2-4 / 1-2, `wakeHeightM` 3.0 in `data/poi.json`. They sleep until the player is within 3 m of their floor Y.
8. **Loot:** hall 2 crates (`metro_subway_hall`), platform 2 (`metro_subway_platform`), train 3 (`metro_subway_train`), per station. Crate ids: `subway_<station>_<hall|platform|train>_<n>`.
9. **Save:** no new save key. Looted crates and POI visits use the existing save fields. The old-save test proves a pre-R46a save still loads.

## Shared names (every task uses EXACTLY these)
- **`world/src/metro/subway.rs`** (NEW, pure; task 03): `pub struct SubwayLayout` (serde, camelCase, `from_json(&str) -> Result<Self, String>`), `pub fn default_subway() -> &'static SubwayLayout` (the one `OnceLock` loader of `data/subway.json` via `paths::repo_path`), `pub struct SubwayStation { pub id: String, pub name: String, pub centre: Vec2, pub yaw: f32, pub ground_y: f32, pub hall_floor_y: f32, pub platform_floor_y: f32, pub entrances: [Vec2; 2], pub shafts: Vec<SubwayShaft>, pub footprint_min: Vec2, pub footprint_max: Vec2, pub hall_centre: Vec2, pub platform_centre: Vec2, pub train_car_centres: Vec<Vec2> }` (03 fills hall/platform/train centres so 01 and 04 never re-derive geometry) (world XZ, `ground_y` = street Y), `pub struct SubwayShaft { pub kiosk: Vec2, pub yaw: f32, pub cut_min: Vec2, pub cut_max: Vec2 }`, `pub fn subway_stations(layout: &MetroLayout) -> Vec<SubwayStation>`, `pub fn station_contains_underground(st: &SubwayStation, p: Vec3) -> bool` (footprint and below street minus 1.5 m; the lighting rule), `pub fn station_at(stations: &[SubwayStation], p: Vec2) -> Option<&SubwayStation>`.
- **`world/src/metro/subway_walk.rs`** (NEW, pure; task 03): `pub struct SubwayBox { pub points: Vec<[f32; 3]> }`-style convex point sets: `pub fn station_colliders(st: &SubwayStation) -> Vec<Vec<[f32; 3]>>` (floors, walls, stair ramps, train with door gap). Used by the game AND by the walk test.
- **`world/src/metro/subway_cut.rs`** (NEW, pure; task 03): `pub fn cut_cells(stations: &[SubwayStation], coord: IVec2) -> Option<Vec<bool>>` (32x32 mask for one chunk; true = no terrain there). Used by `world/src/generator.rs` (triangles, task 05) and `rotland/src/streaming_metro.rs` (collider, task 05).
- **`physics/src/world.rs`** (task 03 adds only): `pub fn add_ground_chunk_with_holes_deferred(&mut self, coord: IVec2, heights: &[f32], holes: &[bool]) -> ColliderHandle` (skips the quads whose mask is true; same vertices).
- **`world/src/metro/subway_loot.rs`** (NEW, pure; task 04): `pub fn station_loot(st: &SubwayStation) -> Vec<LootSpot>` (`world/src/loot.rs` type), crate ids as in Decision 8.
- **`world/src/metro/subway_zombies.rs`** (NEW, pure; task 04): `pub struct SubwayZombieGroup { pub id: String, pub position: Vec3, pub yaw: f32 }`, `pub fn station_zombie_groups(st: &SubwayStation) -> Vec<SubwayZombieGroup>`.
- **`rotland/src/light_underground.rs`** (NEW, pure; task 04): `pub fn underground_lighting(lighting: &mut Lighting, cfg: &SubwayDarkConfig)`, `pub struct SubwayDarkConfig` (serde, `from_repo()` reads `data/subway_dark.json`), `pub fn is_underground(stations: &[SubwayStation], p: Vec3) -> bool`.
- **Data (each file has ONE owner, see the table below):** `data/subway.json` (03), `data/subway_dark.json` (04), `data/loot_tables.json` new keys `metro_subway_hall`, `metro_subway_platform`, `metro_subway_train` (04), `data/poi.json` new entries `metro_subway_hall_<station>` etc. (04).
- **Stats keys (task 05 adds in `rotland/src/app/stats.rs`):** `underground` (bool, `is_underground` at the player), `subwayStation` (string or null, `station_at` id at the player).
- **Flags (task 01):** `--metro=subway|subway_hall|subway_platform|subway_train|subway_dark`. **Map labels (task 01):** "Subway" at each station centre.

## File ownership (wave 1a = 02 + 03; wave 1b = 01 + 04 after 03 is merged; wave 2 = 05; wave 3 = 06)
| Task | Owns (Files) |
|---|---|
| 01 flags-labels | `rotland/src/app/metro_flags_r46a.rs`, `rotland/src/app/metro_flags_r46a_tests.rs`, `rotland/src/app/metro_flags.rs`, `rotland/src/app/test_flags/subway.rs`, `rotland_ui/src/metro_ui/draw_map.rs` |
| 02 models | `tools/blender/build_r46a_models.py`, `tools/blender/subway/*.py`, `assets/models/props/subway_*.glb` (+ `_palette.png` only if needed) |
| 03 layout | `world/src/metro/subway.rs`, `world/src/metro/subway_walk.rs`, `world/src/metro/subway_cut.rs`, `world/src/metro/subway_tests.rs`, `world/src/metro/subway_walk_tests.rs`, `world/src/metro/subway_cut_tests.rs`, `data/subway.json`, `physics/src/world.rs`, `physics/tests/physics_tests.rs` |
| 04 dark, loot, zombies, old save | `rotland/src/light_underground.rs`, `rotland/src/light_underground_tests.rs`, `world/src/metro/subway_loot.rs`, `world/src/metro/subway_loot_tests.rs`, `world/src/metro/subway_zombies.rs`, `world/src/metro/subway_zombies_tests.rs`, `data/subway_dark.json`, `data/loot_tables.json`, `data/poi.json`, `save/tests/saves.rs`, `save/tests/fixtures/pre_r46a_save.json` |
| 05 wiring | `world/src/generator.rs`, `world/src/generator_contents.rs`, `rotland/src/streaming_metro.rs`, `rotland/src/terrain.rs`, `rotland/src/metro_subway.rs`, `rotland/src/app/render_frame.rs`, `rotland/src/app/stats.rs`, `rotland/src/zombies/spawning.rs`, `rotland/src/app/frame_actors_move.rs`, `rotland/src/play_metro.rs` |
| 06 docs, walk test, checks | `game/tests/all/subway_walk.rs`, `docs/WORLD.md`, `tools/README_TOOLS.md` |

Not owned by anyone (lead only): `world/src/metro/mod.rs`, `world/src/lib.rs`, `physics/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/state.rs`, `game/tests/all/main.rs`, `Cargo.toml`, `docs/STATUS.md`, `docs/PLAN_1.1.md`, `docs/DECISIONS.md`, `docs/CODEMAP.md`.

## Safety and loop rules
- Save folders: always `--save-dir=/tmp/r46a-saves`. Never the owner's saves.
- Heavy commands under `flock /tmp/rotland-heavy.lock`. Blender under `flock /tmp/rotland-blender.lock`.
- Never `pkill -f`. No sounds. Ground stays green (grass palette intact).
- Numbers: `// data: <file> <key>` or `// new: DECISIONS 2026-11-28`. Every number in JSON has a `_why` line saying "Claude default 2026-11-28".
- Files under ~300 lines. Pure logic in library crates with unit tests.

## Tests that must stay green
`world/tests/golden.rs` UNEDITED. R45 park/stadium tests. R43/R44 metro tests. `save/tests/saves.rs` existing tests. Spawning outside New Halden unchanged. Zombie cap: `hard_cap` 60 (`data/spawning.json`), POI zombies count in it.
