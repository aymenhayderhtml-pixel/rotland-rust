# R46b common: New Halden subway tunnels (2 tunnels, service rooms, wrecks, tunnel zombies)

Setup and lead loop: `tasks/LEAD.md`. Plan: `docs/PLAN_1.1.md` (R46b row). Predecessor: `tasks/R46a-common.md` (the 3 stations, read its "Shared names" too; R46b keeps those names). Owner choices: `docs/DECISIONS.md` row 2026-11-28 "New Halden subway tunnels (R46b, Claude defaults)". Style reference: `tasks/R46a-common.md`.

## Goal
Two tunnels join the three stations: `centre`<->`west` and `centre`<->`east`. Each tunnel: pitch dark (flashlight only), twin rails, a raised walkway on one side, cable trays, dead lamps, puddles, signal lights. Each has 1 service door into a small room (loot), 1 derailed wrecked car the player squeezes past, side rubble piles, and 2-3 sleeping zombie groups. Walking station to station underground must work without the street. The headless walk test is the proof. No sounds.

## What is true today (checked by scout 2026-11-28)

### Stations and the tunnel ends
- Stations (`data/subway.json` `stations`): `centre` block (16,16) yaw 0; `west` block (12,16) yawDeg 180; `east` block (20,15) yaw 0 (moved off (20,16), see R46a-03 Worker notes).
- Station frame: x along the platform, Vec2 `y` = world z toward the kiosk side. `SubwayStation::to_world` (`world/src/metro/subway.rs:212`) rotates by yaw. Yaw 180 flips BOTH axes.
- Platform rect in the station frame (`world/src/metro/subway_walk.rs:46-52` `plat`): x -30..+30 (`platformM` 60), z from `platform_track_z` (`subway.rs:319-321`, = -4 - 2.8 = -6.8) to +4.0. The track bed and the train sit on the -z side (z -6.8..-4). Platform slab is the rest.
- Depths: hall floor = ground_y - 4.0, platform floor = ground_y - 8.0, platform ceiling 3.5 m above the floor (`data/subway.json` `depths`).
- **Track side flips with yaw.** Centre track centre is at world z = centre.z - 5.4. West (yaw 180) track centre is at world z = west.z + 5.4. The two tracks sit 10.8 m apart sideways, derived from `to_world` + `platform_track_z`. The centre-west tunnel needs a sideways jog. Centre-east: east is one block (64 m) off in z, so that tunnel needs a bend. Derived only: verify in a test.
- Platform ends x = +/-30 get rubble colliders: `subway_walk.rs:93-96` (`RUBBLE_DEPTH_M` 1.5 at `:18`, height `tunnelRubbleHeightM` 3.0). The rubble plug MODEL `subway_rubble_plug` is built (`tools/blender/subway/subway_props.py:113`) but NOTHING places it (no Rust reference). The shell end walls are in `world/src/metro/subway_props.rs:171` `shell_pieces`: check them for gaps at the tunnel ends.
- Which end is open: centre has BOTH platform ends open (one per tunnel). West and east each have ONE open end (the one facing centre). Their far ends keep rubble. Pick the open end by world position (nearest the partner station centre).

### Terrain under the tunnels (nothing is cut)
- Ground is one flat `ground_y` inside the metro square: `world/src/metro/layout.rs:234-245` (`height_at`, `flatten`). Tunnels stay inside blocks 12..20, so the ground above is flat.
- The ground is a heightfield TOP surface only (`physics/src/world.rs:75-90`): there is no underside, so empty space below it is free. Render culls back faces (`engine/src/render/pipelines.rs:103`), so the ground is invisible from below.
- Nothing underground exists besides the stations. Grep `basement|foundation|underground` in `world/src`: only subway code. Towers start at `ground_y` (`world/src/metro/tower_parts.rs:159,172`); parks and stadium use `ground_y`. So no tower or park footprint is below ground.
- Only the shaft cells are cut (`world/src/metro/subway_cut.rs:16`, render `world/src/generator.rs:353-362`, collider `rotland/src/streaming_metro.rs:45-47`). Tunnels need NO terrain cut.

### Physics streaming (long colliders)
- Chunks are 64 m (`world/src/generator.rs:77` `CHUNK_SIZE`). `LOAD_RADIUS` 3, `UNLOAD_RADIUS` 4 (`rotland/src/streaming.rs:21-22`).
- Station colliders are added per chunk and kept by the chunk of the SET CENTRE (`rotland/src/streaming_metro.rs:50-55`, `set_chunk` `:274-281`). A 200 m collider would be loaded only near its centre. Tunnel pieces must be short (16 m in this round).
- `CHUNK_CELL` 2.0 m (`physics/src/world.rs:8`), `CHUNK_CELLS` 32 (`:10`). Tag `SUBWAY_TAG` (`streaming_metro.rs:271`).
- Mover: capsule radius 0.35 m (`physics/src/mover.rs:33`), `max_step_height` 0.35 m (`mover.rs:24-25`). A 0.9 m gap is passable.

### Ground-height snaps (the underground trap)
- `physics.ground_height` (`physics/src/world.rs:322`) casts DOWN from y 1000 and returns the TOP surface. In a tunnel it returns the street.
- Callers (grep of `rotland/src`): `zombies/spawning.rs:27` (`spawn_y`, now checks underground first), `:137` (underground test by comparing y with `ground_height`), `play_metro.rs:54-56` (`metro_spawn_ground`, returns the point when underground) and `:157`, `rescue_play.rs:156`, `stadium_horde_play.rs:153,173`, `safe_house_travel.rs:40`, `app/frame_actors.rs:74` (NOT in the R46a list: check if followers use it), `app/stats.rs:57`, `dev_panel/actions.rs:87,104,161`.
- Rule for R46b: a point inside a TUNNEL volume keeps its own floor Y. R46a's `station_contains_underground` covers only station footprints, so tunnels must be added to every underground check.

### Flow fields (zombie chase) are 2D
- The floor per cell is a raycast UP from 100 m below the terrain (`game_zombie/src/flowfield_scan.rs:18` `BELOW_TERRAIN`, `:105`). That gives the LOWEST floor in each cell. Tunnel floors are found before the street, so a street cell above a tunnel takes the tunnel floor.
- Slope limit 46 deg (`flowfield_scan.rs:9`). The body band check (`:112`) looks only 0.1..1.5 m above that floor, so tunnel ceilings (3.2 m) are not seen.
- Underground chase is NOT proven (R46a risk 3). Sleeping groups do not need the field.

### POI zombies
- The 9 R46a entries: `data/poi.json` lines 34-42, ids `metro_subway_<hall|platform|train>_<station>`, `zombies` [min,max], `zombieModels` [zombie_01, zombie_02, zombie_03], `wakeHeightM` 3.0, `ignorePoiCap` true (R46a-07), `lootTable` "".
- Wake rule: `game_zombie/src/poi_zombies/manager.rs:160-167`: flat distance within `approach_distance`, AND `|player.y - site.y| <= wakeHeightM`.
- Sites are built in the R46a-07 block of `rotland/src/app/frame_sim_zombies.rs:270-280` (`station_zombie_groups` -> `game::PoiZombieSite::new(id, id, pos, yaw, offsets)`). Tunnel groups go in the same block.
- Crawler look `assets/models/characters/zombie_crawler.glb` exists, kind `crawler` in `data/zombies.json:19`. A POI look is picked from `zombieModels` (`manager.rs:296`) and sets only the look. Whether a crawler look in a POI moves like a crawler is NOT checked.

### Loot, dark, stats, flags, map, models
- `LootSpot` (`world/src/loot.rs:12-24`): crate_id, position, yaw, biome, tier, table, model. Looted state is saved already. Station tables: `data/loot_tables.json:686-720` (`metro_subway_hall|platform|train`, shape: rolls, cash, entries with id/weight/count).
- Dark: `rotland/src/light_underground.rs:54` `is_underground(stations, p)` = any `station_contains_underground`. Tunnels are NOT covered. Hint: `rotland/src/metro_subway.rs:28` (`update`) and `:52` (`hint_due`, once per descent). Hint text `data/subway_dark.json` `hintText`. Lighting hook `rotland/src/app/render_frame.rs:276-285`.
- Stats: `rotland/src/app/stats.rs:219-221` (`underground`, `subwayStation`).
- Flags: `rotland/src/app/metro_flags.rs` (R46a variants and parse arms `:201-205`), poses `rotland/src/app/metro_flags_r46a.rs` (111 lines), test flags `rotland/src/app/test_flags/subway.rs`.
- Map: `rotland_ui/src/metro_ui/draw_map.rs` (`R46aMapLabels`, `r46a_label_for`).
- Models: `tools/blender/build_r46a_models.py` (72 lines, prints `R46A BUILD OK`), `tools/blender/subway/subway_train.py`. The train body is single-colour blocks (`car_blue` at `:39`, `:41`, `:45`): the inside of the car has no own colour, so open doors read as solid blue. Seats are `wood_crate` (`:89`), grab poles `chrome` (`:92`).

## Decisions this round follows (DECISIONS 2026-11-28, Claude defaults, owner may change)
1. **Two tunnels:** `centre_west` and `centre_east`. Each runs from a platform end of one station to a platform end of the other. Centre has both ends open. West and east have one open end each (the end facing centre). The far ends keep the rubble plugs (collider and visual).
2. **Bore:** tunnel floor = platform floor (ground_y - 8.0). Bore 6.0 m wide, 3.2 m high (ceiling = floor + 3.2). Track centreline on the track centre of each end, in world XZ.
3. **Path:** straight lead-out from each mouth (6 m along the platform axis), one straight diagonal between the lead-outs (two gentle bends, each <= 20 deg). The sideways jog (10.8 m west, about 64 m east) is absorbed by the diagonal. The floor stays flat (no slope).
4. **Pieces:** the tunnel is built in pieces of 16 m (`pieceLengthM`). Each piece has its own colliders, props and walk-path points, and its colliders are kept by its chunk (short sets).
5. **Walkway:** one raised walkway, 0.8 m wide, raised 0.3 m (below `max_step_height` 0.35 m), on the +z (world) side of the bore. Track bed on the other side of the rails.
6. **Wreck:** one derailed car (10 m piece of the car model), tilted, at path fraction 0.5. It blocks the track and most of the bore. The only way past is the gap on the walkway side, clear width >= 0.9 m (`gapM`, from the capsule 0.35 m radius with margin), at head height >= 1.8 m. Side rubble piles on both sides.
7. **Service door:** one per tunnel, on the far (non-walkway) wall, at path fraction 0.25 (the player meets it before the wreck). Door 1.0 m x 2.2 m. Room behind it: 6 m along the tunnel, 4 m deep, 2.8 m tall, floor at tunnel floor height. Room colliders: floor, ceiling, walls with the door gap.
8. **Zombies:** 3 sleeping POI groups per tunnel, 1-3 each, at path fractions 0.35, 0.65, 0.85 (never inside the wreck or the room). `wakeHeightM` 3.0, `ignorePoiCap` true, the same rule as R46a. No crawler looks by default (owner question).
9. **Loot:** service room 2 crates (`metro_tunnel_service`), wreck 2 crates (`metro_tunnel_wreck`). Crate ids `tunnel_<tunnel>_service_<n>`, `tunnel_<tunnel>_wreck_<n>`, n from 1.
10. **Dark:** the underground rule is extended to tunnel bores: below ground - `undergroundBelowM` (1.5, data/subway.json, one source), inside a bore or room. Same dark values. No automatic flashlight.
11. **Stats:** one new key `subwayTunnel` (tunnel id string, or null) next to `subwayStation`. No save key.
12. **Walk limits:** a tunnel walk may take up to 120 s (`tunnelWalkLimitS`, walk speed 2.5 m/s, 196 m of bore takes about 80 s).
13. **Map:** a thin dashed line between the two station centres of each tunnel, drawn from the start (owner question: hidden until found?).
14. **No sounds.** Numbers in `data/subway.json` (new section `tunnels`) with `_why` lines.

## Shared names (every task uses EXACTLY these)
World (`world/src/metro/`):
- `tunnel.rs` (NEW, pure, task 03): `pub struct SubwayTunnel { pub id: String, pub from: String, pub to: String, pub centreline: Vec<Vec3>, pub bore_width_m: f32, pub bore_height_m: f32, pub walkway_side_z: f32 /* +1.0 = world +z */, pub doors: Vec<TunnelDoor>, pub wreck: TunnelWreck, pub room_centre: Vec3 }`, `pub struct TunnelDoor { pub at: Vec3, pub yaw: f32 }`, `pub struct TunnelWreck { pub centre: Vec3, pub yaw: f32, pub length_m: f32, pub tilt_deg: f32, pub gap_m: f32 }`, `pub fn subway_tunnels(stations: &[SubwayStation]) -> Vec<SubwayTunnel>`, `pub fn tunnel_contains_underground(t: &SubwayTunnel, p: Vec3) -> bool`, `pub fn tunnel_at(tunnels: &[SubwayTunnel], p: Vec3) -> Option<&SubwayTunnel>`, `pub fn point_at_fraction(t: &SubwayTunnel, f: f32) -> Vec3` (floor point on the centreline).
- `tunnel_walk.rs` (NEW, pure, task 03): `pub fn tunnel_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32; 3]>>` (convex sets, each piece's floor, walkway, walls, ceiling, wreck boxes (tilted), room parts), `pub fn tunnel_walk_path(t: &SubwayTunnel) -> Vec<Vec3>` (waypoints from one mouth to the other, through the wreck gap).
- `tunnel_props.rs` (NEW, pure, task 03): `pub fn tunnel_pieces(t: &SubwayTunnel) -> Vec<(&'static str, Vec3, f32)>` (model name, world position, yaw), names from `tasks/R46b-02-models.md`.
- `tunnel_loot.rs` (NEW, pure, task 04): `pub fn tunnel_loot(t: &SubwayTunnel) -> Vec<LootSpot>`.
- `tunnel_zombies.rs` (NEW, pure, task 04): `pub fn tunnel_zombie_groups(t: &SubwayTunnel) -> Vec<SubwayZombieGroup>` (reuses the R46a struct from `subway_zombies.rs`), ids `metro_tunnel_<tunnel>_<n>`, n 1..3.
- Dark (`rotland/src/light_underground.rs`, task 04): `pub fn underground_in_subway(stations: &[SubwayStation], tunnels: &[SubwayTunnel], p: Vec3) -> bool` (stations OR tunnels). `is_underground` stays.
- Data: `data/subway.json` new top-level `tunnels` object (03), `data/loot_tables.json` keys `metro_tunnel_service`, `metro_tunnel_wreck` (04), `data/poi.json` entries `metro_tunnel_<tunnel>_<n>` (04).
- Stats (task 05, `rotland/src/app/stats.rs`): `subwayTunnel` (string or null).
- Flags (task 01): `--metro=tunnel|tunnel_door|tunnel_wreck|tunnel_dark`. Map (task 01): tunnel lines between station centres.
- Models (task 02): see `tasks/R46b-02-models.md` for the names (all start `subway_`).

## File ownership (wave 1 = 02 + 03 + 04 start after 03 is merged for 04; wave 1b = 01; wave 2 = 05; wave 3 = 06)
| Task | Owns (Files) |
|---|---|
| 01 flags, labels | `rotland/src/app/metro_flags_r46b.rs`, `rotland/src/app/metro_flags_r46b_tests.rs`, `rotland/src/app/metro_flags.rs`, `rotland/src/app/test_flags/tunnel.rs`, `rotland_ui/src/metro_ui/draw_map.rs` |
| 02 models | `tools/blender/build_r46b_models.py`, `tools/blender/subway/tunnel_*.py`, `tools/blender/subway/subway_train.py` (interior colour ONLY), `assets/models/props/subway_*.glb` (new names + `subway_train_car.glb`) |
| 03 layout | `world/src/metro/tunnel.rs`, `world/src/metro/tunnel_walk.rs`, `world/src/metro/tunnel_props.rs`, `world/src/metro/tunnel_tests.rs`, `world/src/metro/tunnel_walk_tests.rs`, `data/subway.json` |
| 04 loot, zombies, dark, loot tables | `world/src/metro/tunnel_loot.rs`, `world/src/metro/tunnel_zombies.rs`, `world/src/metro/tunnel_loot_tests.rs`, `world/src/metro/tunnel_zombies_tests.rs`, `rotland/src/light_underground.rs`, `rotland/src/light_underground_tests.rs`, `data/loot_tables.json`, `data/poi.json` |
| 05 wiring | `world/src/generator_contents.rs`, `world/src/metro/subway_props.rs`, `rotland/src/streaming_metro.rs`, `rotland/src/metro_subway.rs`, `rotland/src/app/render_frame.rs`, `rotland/src/app/stats.rs`, `rotland/src/zombies/spawning.rs`, `rotland/src/play_metro.rs`, `rotland/src/app/frame_sim_zombies.rs`, `rotland/src/metro_render/curb_mesh.rs` |
| 06 walk test, docs, checks | `game/tests/all/subway_tunnel_walk.rs`, `docs/WORLD.md`, `tools/README_TOOLS.md` |

Lead only: `world/src/metro/mod.rs`, `world/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/state.rs`, `game/tests/all/main.rs`, `Cargo.toml`, `docs/STATUS.md`, `docs/PLAN_1.1.md`, `docs/DECISIONS.md`, `docs/CODEMAP.md`.

## Safety and loop rules
- Save folders: always `--save-dir=/tmp/r46b-saves`. Heavy commands under `flock /tmp/rotland-heavy.lock`. Blender under `flock /tmp/rotland-blender.lock`.
- Never `pkill -f`. No sounds. Ground stays green (grass palette intact).
- Numbers: `// data: subway.json <key>` or `// new: DECISIONS 2026-11-28`. Every number in JSON has a `_why` line ("Claude default 2026-11-28").
- Files under ~300 lines. Pure logic in library crates with unit tests.

## Tests that must stay green
`world/tests/golden.rs` UNEDITED (tunnels may change chunk props near the path: see RISKS). R46a tests (`subway_walk`, stations, `pre_r46a_save`). R45/R44/R43 metro tests. Zombie cap `hard_cap` 60 (`data/spawning.json`).
