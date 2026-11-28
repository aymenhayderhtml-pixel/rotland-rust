# R46a-07: Fix pass after the lead's pictures (shell, shaft pavement, zombies, train pose)

Wave fix, runs AFTER R46a-05 is merged. Read first: `tasks/R46a-common.md`, the R46a-05 Worker notes, and the lead's sheet `/tmp/r46a-05/sheet.jpg`. Style: `tasks/R46a-05-wiring.md`.

Files: world/src/metro/subway_props.rs, world/src/metro/subway_zombies.rs, world/src/metro/subway_zombies_tests.rs, world/src/metro/subway_tests.rs, rotland/src/metro_render/curb_mesh.rs, rotland/src/streaming_metro.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/app/metro_flags_r46a.rs, rotland/src/app/metro_flags_r46a_tests.rs, rotland/src/app/test_flags/metro_tp.rs, world/src/poi.rs, game_zombie/src/poi_zombies/manager.rs, game/tests/all/poi_zombies_tests.rs, game/tests/all/rescue.rs, rotland/src/poi_links.rs, data/poi.json, data/subway.json, tools/blender/subway/subway_shell.py, tools/blender/build_r46a_models.py, assets/models/props/subway_wall_segment.glb, assets/models/props/subway_ceiling_segment.glb, tasks/R46a-07-fixpass.md

## Problems (from the lead's pictures)
1. **No visible shell.** Hall and platform show open black at the sides and a white pavement plane above (the metro curbs/sidewalk seen from below). The collider ceiling exists (`subway_walk.rs`) but has no visual.
2. **Zombies not spawned.** `station_zombie_groups` has no call site.
3. **Train pose** `--metro=subway_train` stands inside the train wall (`train_pose` uses the car centre, `trainDoorM` 0).

## Fix 1: visual shell (`world/src/metro/subway_props.rs`, models 02-style)
- New Blender pieces in `tools/blender/subway/subway_shell.py` (origin bottom centre, palette from the existing names: `concrete_grey`, `limestone`, `limestone_dark`, `mortar`, `soot`, `concrete_stain`, `grime_green`, `metal`):
  - `subway_wall_segment`: 2.0 m long, 0.3 m thick, 3.5 m tall, dark concrete core, tile face on both sides below 2.4 m, dark band on top.
  - `subway_ceiling_segment`: 4.0 m x 2.0 m x 0.15 m tile slab, underside at the origin (z 0), seams and one stain.
  - Both are added to `build_r46a_models.py` (GROUPS and NAMES).
- Props in `station_pieces` (same frame and yaw convention as the existing walls):
  - Hall ceiling: `subway_ceiling_segment` at hall top (`hall_floor_y + hallHeightM`) on a 4 x 2 m grid, skipping any tile whose centre is inside a shaft hole (x inside the kiosk, z at or beyond the kiosk's near edge).
  - Platform ceiling: same at `platform_floor_y + platformHeightM` over the platform rect incl. the train side.
  - Walls at the wall lines, 2 m segments, skipping gaps (platform stair gap, shaft holes): hall stair side, hall kiosk side, hall ends, platform back side (z = +4 m, it borders the earth block), platform end walls, platform track-side wall (behind the train). Shaft walls: both kiosk sides from the hall floor up.
  - `subway_wall_tile_panel` in front of each wall segment (0.2 m inward), `subway_pillar` against the platform back wall and the hall stair wall (outside the stair gap).
  - No colliders for any of these (03 owns them; `is_no_collider_prop` already lists the prefixes; add `subway_wall_segment` and `subway_ceiling_segment` in `rotland/src/streaming_metro.rs`).
- Keep `subway_props.rs` under ~300 lines. If it grows past that, move the shell into a new `world/src/metro/subway_shell.rs` and tell the lead (new `pub mod` line).
- Unit test in `subway_tests.rs` (or the props test home): no shell piece sits inside a shaft hole; the hall ceiling count is more than 0.

## Fix 2: shaft pavement (`rotland/src/metro_render/curb_mesh.rs`, `streaming_metro.rs`)
- The curb/sidewalk mesh is built per chunk. Drop each curb triangle whose centroid lies in a cut cell of `world.chunk_subway_holes(coord)` (the same mask as the terrain cut; row-major `j * 32 + i`, cell 2 m). So the pavement over a shaft is open from above and below, and nowhere else is cut.
- `curb_chunk_vertices` takes an `Option<&[bool]>` mask. Pure test: a triangle inside a cut cell is dropped, one outside is kept.

## Fix 3: zombies (`world/src/metro/subway_zombies.rs`, `rotland/src/app/frame_sim_zombies.rs`)
- `subway_zombies.rs`: add `pub fn group_spawn_offsets(room: &str) -> Vec<Vec3>` (station-frame offsets from the group centre, 4 points per room, `// new: DECISIONS 2026-11-28`). Train group Y = car floor (`platform_floor_y + 0.1`, tagged `// new: DECISIONS 2026-11-28`) so zombies do not spawn inside the car floor box.
- `frame_sim_zombies.rs` `step_poi_zombies`: inside the generation-change block (where `poi_zombie_sites` is rebuilt from `st.chunks`), after the chunk loop, push one `game::PoiZombieSite::new(id, id, pos, yaw, offsets)` per group of every station (`world.world_gen` -> `subway_stations()` -> `station_zombie_groups`). `building_id` = the POI id (`metro_subway_<room>_<station>`), so `data/poi.json` wakeHeightM 3.0 applies. Sleep rule: the manager already wakes only when `|player.y - site.y| <= 3`.
- Test (`subway_zombies_tests.rs`): every group has 4 offsets and the hall offsets lie inside the hall rect.

## Fix 4: train pose (`rotland/src/app/metro_flags_r46a.rs`, `data/subway.json`)
- `train_pose`: stand on the platform in front of the first car's door: x = car centre, z = the car's platform-side wall (`track_z + car_width`), plus `flagPoses.trainDoorM` (set to 2.0 with a `_why` line, Claude default 2026-11-28) toward the platform. Yaw faces the car interior (car centre). Y = platform floor.

## Checks (lead's pictures, under the flock)
- `cargo build`, then bake: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46a_models.py` (must print `R46A BUILD OK`), then `flock /tmp/rotland-heavy.lock cargo run --release -p baker`. Copy `assets/models.pack` into the worktree if baked elsewhere.
- Pictures: for each of `subway`, `subway_hall`, `subway_platform`, `subway_train`, `subway_dark`: `flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r46a-saves --metro=<name> --shot=/tmp/r46a-07/<name>.png` (same usage as R46a-05 Worker notes), one sheet `python3 tools/pic_sheet.py /tmp/r46a-07/sheet.jpg /tmp/r46a-07/`.
- Pass: walls and ceiling visible in the flashlight; no white pavement from below except through the shafts; zombies visible in the hall and platform shots (or `--stats` shows the count near the station); the train shot shows the open door from the platform.

## Shared lines (add for the gate only, revert before commit, list in Worker notes)
- none expected (no new modules; if a new `subway_shell.rs` is made, `world/src/metro/mod.rs` needs `pub mod subway_shell;`).

## Number and tag rules
Every number in Rust: `// data: <file> <key>` or `// new: DECISIONS 2026-11-28`. Every JSON number: a `_why` line.

## Done when
`tools/gate.sh --task tasks/R46a-07-fixpass.md` ends `GATE: PASS` (scope may fail only on reverted shared files; say so). Fill `## Worker notes`: files changed, whether the models changed (bake needed), the pictures path, the zombie count seen in the stats, open questions.

## Worker notes

Test: subway

**Files changed:** `world/src/metro/subway_props.rs` (shell: hall and platform ceilings, strip ceiling over the earth block, wall segments with tile panels, shaft walls, pillars, platform stair model; `station_pieces` now `pub(crate)`), `world/src/metro/subway_zombies.rs` (spawn offsets per room, train group on the car floor), `world/src/metro/subway_zombies_tests.rs`, `world/src/metro/subway_tests.rs` (shaft ceiling test), `rotland/src/metro_render/curb_mesh.rs` (curb triangles over shaft cells dropped, 3 tests), `rotland/src/streaming_metro.rs` (passes the shaft mask to the curbs; `subway_wall_segment`, `subway_ceiling_segment`, `subway_pillar` added to no-collider prefixes), `rotland/src/app/frame_sim_zombies.rs` (station zombie groups added to POI sites), `rotland/src/app/metro_flags_r46a.rs` (train pose in front of the first car door; platform pose 2 m in from the back wall), `rotland/src/app/metro_flags_r46a_tests.rs` (train test now checks the door pose), `data/subway.json` (`trainDoorM` 3.0 with `trainDoorWhy`), `tools/blender/subway/subway_shell.py` (NEW), `tools/blender/build_r46a_models.py` (shell group + names), `assets/models/props/subway_wall_segment.glb` and `subway_ceiling_segment.glb` (NEW).

**Models changed: YES (bake needed).** The two new glbs are built and `assets/models.pack` is baked in this worktree (641 models). The pack is gitignored; the main checkout needs `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46a_models.py` then `flock /tmp/rotland-heavy.lock cargo run --release -p baker` after the merge.

**Shared lines:** none needed (no new modules; `world/src/metro/mod.rs` already has `subway_props`, `subway_zombies`, `subway_tests`).

**Pictures:** `/tmp/r46a-07/sheet.jpg` (singles in `/tmp/r46a-07/`, stats in each `<name>.json`).
- Hall: ceiling and walls visible in the flashlight, no white pavement above.
- Platform: ceiling, walls, pillars and the platform stair visible; no white pavement in the middle of the view.
- Train: the pose stands 3 m out on the platform in front of the first car door, facing in. The view is into the car, but the door gap is not clearly readable in the picture; the lead should judge it.
- The white sliver (open issue 1) also shows at the left edge of the train shot.
- Dark: black, "Too dark. Press F for the flashlight." shown once.

**Zombies (stats):** the hall group woke (`poisVisited` 1, `poiZombiesAwake` 2, nearest 7.2 m). The platform and train groups did NOT wake in the platform and train shots (`poisVisited` 0): the POI cap (`max_active_zombies` 16) was already full with 29 city zombies alive in that run, so the groups waited. This is the existing POI rule, not a bug in the wiring. The lead should decide whether subway rooms should ignore the cap or whether the test should clear the city zombies first.

**Open questions / known gaps:**
1. **A white sliver is still visible** at the far left of the platform and train shots (floor level, past the west end of the car). It stays with the metro curbs turned off (checked by a temporary build, reverted), so it is not the curbs. Likely the metro ground or a surface beyond the west end of the platform. Not fixed. Needs a look at the metro ground draw from below.
2. Pillars and wall panels are visual only (no collider), so the player can walk through a pillar placed on the platform's back wall edge.
3. Prop count per station rose (about 400 more shell pieces, each as its own prop). Not measured for FPS here; the stats show 57-64 FPS in the shots.
4. Numbers in the new code carry `// new: DECISIONS 2026-11-28` tags, but there are no new rows in `docs/DECISIONS.md` for R46a-07 (lead's file).

### Pass 2 (lead message after merge edebb70)

**1. White at the far left of the platform shot: partly fixed, NOT closed.**
- Real gap found and closed: the track-side floor beyond the train ends had no visual slab (the view fell through to a pale surface below). Two `subway_slab` pieces now fill it (`subway_props.rs`, after the track beds). This removed the big white floor shape at the left of the default platform view.
- `--yaw` was overridden by the metro pose, so it did nothing for `--metro=`. Fixed in `test_flags/metro_tp.rs` (the yaw applies after the pose). Shots from 4 yaws used to find the gaps.
- Still visible, NOT closed: a pale wedge at the left edge of the default platform view (beyond a dark wall edge, near the far west end) and a pale plane at the right edge at yaw 270. Ruled out by hiding each piece once (not the cause): ground, curbs, tile panels, wall segments, ceilings, hall props, the platform stair, the train, the skyline, chunk props. The shot stays pale with all of them hidden; that points at the background/sky dome or the far city geometry showing through a gap. Not confirmed. A wider roof over the earth strip did not change it (reverted).
- The sky dome is drawn with the underground values (black) in the play scene, so the pale is not the sky colour in play. Next step for the lead or pass 3: a camera at the corner of the west end, or a debug colour on the end walls.

**2. Zombie cap: done.** `ignorePoiCap: true` on the nine `metro_subway_*` entries in `data/poi.json` (with `ignorePoiCap` `_why` "Claude default 2026-11-28 (R46a-07)"). `PoiBuildingDef.ignore_poi_cap` (serde default false, `world/src/poi.rs`), checked in `game_zombie/src/poi_zombies/manager.rs` (`ignores_cap`). The subway groups still add to the alive count. Tests: parse test in `world/src/poi.rs`, integration test `test_subway_rooms_wake_even_when_the_cap_is_full` in `game/tests/all/poi_zombies_tests.rs`. Struct literals in `game/tests/all/rescue.rs` and `rotland/src/poi_links.rs` got `ignore_poi_cap: false`. Stats, platform shot (`/tmp/r46a-07b/subway_platform.json`): `poisVisited` 2, `poiZombiesAwake` 3, nearest zombie 4.2 m. Before this, `poisVisited` 0 with 29 city zombies alive.

**3. Train pose: lined up on the door centre, not yet readable.** The pose is now at the first car's door centre (`train_car_centres` x), at the platform-side wall, 1.5 m out (`trainDoorM` 1.5; was 3.0). It faces into the car. The doorway is in the model (lintel visible in the shot), but the car interior behind it is the same blue as the outside wall, so the opening reads as solid blue in the picture. Fix needs a Blender change (darker car interior, or the `subway_train_door_open` leaf placed in the opening). Not done.

**Scope note:** the gate's scope check reads the `Files:` line from the merge-base copy, so the 7 files added in pass 2 are reported as outside scope. They are needed (see the list above). The lead should accept them.

**Models changed:** no in pass 2. The bake from pass 1 is still correct.

**Pictures:** `/tmp/r46a-07b/sheet.jpg` (singles and stats in `/tmp/r46a-07b/`). Yaw checks in `/tmp/claude-1000/yaw/` (not part of the deliverable).

## Gate report
- date: 2026-11-28
- base: main
- files changed (10): data/poi.json, data/subway.json, game/tests/all/poi_zombies_tests.rs, game/tests/all/rescue.rs, game_zombie/src/poi_zombies/manager.rs, rotland/src/app/test_flags/metro_tp.rs, rotland/src/poi_links.rs, tasks/R46a-07-fixpass.md, world/src/metro/subway_props.rs, world/src/poi.rs
- tests passed: 1688
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
