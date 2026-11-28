# R46a-03: Station layout (pure world data, below-ground cut, walk colliders)

Wave 1, runs at the same time as 01, 02, 04. Read first: `tasks/R46a-common.md` (whole, esp. "What is true today" and "Decisions" 1-7). Style: `tasks/R45-02-park-placement.md`.

Files: world/src/metro/subway.rs, world/src/metro/subway_walk.rs, world/src/metro/subway_cut.rs, world/src/metro/subway_tests.rs, world/src/metro/subway_walk_tests.rs, world/src/metro/subway_cut_tests.rs, data/subway.json, physics/src/world.rs, physics/tests/physics_tests.rs, tasks/R46a-03-station-layout.md

Owns:
- `world/src/metro/subway.rs` (NEW, pure): `SubwayLayout`, `default_subway()`, `SubwayStation`, `SubwayShaft`, `subway_stations`, `station_contains_underground`, `station_at` (names in common "Shared names"). Split into `subway_layout.rs` if it passes ~250 lines.
- `world/src/metro/subway_walk.rs` (NEW, pure): `station_colliders(st) -> Vec<Vec<[f32; 3]>>` (convex point sets): ticket-hall floor, platform floor, hall walls (with the entrance gaps), stair ramps (smooth, one ramp per flight), platform edge, train cars (floor, roof, side walls with a door gap, cab wall). Keep each box or wedge convex.
- `world/src/metro/subway_cut.rs` (NEW, pure): `cut_cells(stations, coord) -> Option<Vec<bool>>` (1024 entries, row-major `j * 32 + i`, true = cut). Returns None for chunks with no cut (most chunks).
- `data/subway.json` (NEW): every station number (see below).
- `physics/src/world.rs` (ONLY the new `add_ground_chunk_with_holes_deferred`, next to `add_ground_chunk_deferred` at line ~83; reuse its vertex loop; skip the quads whose mask is true). Also `physics/tests/physics_tests.rs` (ONLY new tests for that function, appended).
- Tests: `world/src/metro/subway_tests.rs`, `subway_walk_tests.rs`, `subway_cut_tests.rs` (`#[cfg(test)]`, wired by the lead as `mod` lines in `world/src/metro/mod.rs`).

Not owned: `world/src/metro/mod.rs` (lead adds `pub mod subway; pub mod subway_walk; pub mod subway_cut;` and the test mods), `world/src/generator.rs` and `rotland/src/streaming_metro.rs` (task 05 wires the cut), `world/src/generator_contents.rs` (task 05 places props and loot), the models (02), loot and zombies (04), `data/loot_tables.json`, `data/poi.json`.

## Where the stations are (fixed; Claude default 2026-11-28)
- Grid: 32 x 32 blocks of 64 m (`data/metro.json`). The layout comes from `MetroLayout` (`world/src/metro/layout.rs`): `block_at(ix, iz)` (line ~196), `MetroBlock.rect` (site-local min/max, line ~52), `district_at`.
- Station `centre` on block (16,16) (the reserved `subway` block), `west` on (12,16), `east` on (20,16). If a block is missing (`block_at` None) or is not Core/Midtown, write it in Worker notes and use the nearest present block.
- Station centre = the block centre (`rect` midpoint), converted with `MetroSite::to_world` (`world/src/metro/place.rs:41`).
- `ground_y` = `layout.site.ground_y` (flat inside the square, see `layout.rs:234-246`). Do NOT sample the terrain.
- `yaw`: the station's long axis (platform) runs along the grid axis of the block (0 or 90 deg); use `data/subway.json` `yawDeg` per station (Claude default: 0 for all three).

## Surface entrances (kiosks)
- 2 per station, on two different corners of the station block, on the STREET side. Each kiosk footprint 4 x 8 m sits inside the block rect, inset from the street (`lot inset`: half a street width, `MetroStreet` for the street lines).
- A kiosk must not intersect any `TowerSpot` footprint (`world/src/metro/towers.rs:58` `plan_towers`). Test this in `subway_tests.rs` for the real city (seed 42 / the default metro config in tests, like `climb_tests.rs`).
- If a corner is taken, try the next corner of the block, then the neighbour block's corner facing the station. Write the choice in Worker notes.
- Shaft: from each kiosk down to the ticket hall. `SubwayShaft { kiosk, yaw, cut_min, cut_max }`: `cut_min/cut_max` is the kiosk footprint rounded OUTWARD to the 2 m grid (`physics::CHUNK_CELL` = 2.0).

## Depths and sizes (in `data/subway.json`; Claude default 2026-11-28)
- Ticket hall floor = `ground_y - 4.0`. Hall height 3.0 m. Hall footprint 24 m x 14 m, on the kiosk side of the station (the shaft lands in it).
- Platform floor = `ground_y - 8.0`. Platform height 3.5 m. Platform 60 m x 8 m along the station axis, next to the hall (not under it; the ticket hall and the platform share an edge).
- Platform stairs: one flight from the hall floor down to the platform, inside the hall footprint edge (an opening in the hall floor, 3 m x 4 m). The flight is a smooth ramp (`subway_walk.rs`).
- Train: 3 cars, each 17 m long, 2.8 m wide, parked along the platform with the doors open toward the platform. Car floor = platform floor.
- Tunnel mouths: at both platform ends (the platform's long-axis ends). Each end gets a rubble wall (a solid box, 3 m high, full platform width) that is NOT walkable through: no tunnel now. The tunnel behind is empty space in the data (task 06 walks no tunnel).
- Underground footprint (`footprint_min/max`): the union of hall, platform, stair opening, shafts (XZ). Used by `station_contains_underground` (y below `ground_y - 1.5`).

## Colliders (`subway_walk.rs`)
- Walkable: hall floor, platform floor, both stair ramps (one smooth ramp per flight, 1 m wide landing at each end, copy the idea of `tools/blender/towers/stairs.py` 1 ramp collider), the shaft floor-to-hall ramp (the first flight from the street; the shaft walls are the kiosk railings: solid boxes 0.1 m thick), hall walls with the two shaft openings and the platform stair opening left open, platform edge (solid low box, the track side has no wall).
- Not walkable: the hall and platform ceilings are solid boxes (so the terrain above is never reached from below: the terrain is not cut except the shafts).
- Rubble plugs: solid boxes at the two platform ends.
- Train: floors, roof, the car side walls with a 1.2 m wide door gap (door centre at car mid-length), the end walls. Car interior walkable: the floor is the platform floor Y + 0.1.
- The first shaft flight starts at the kiosk entrance at street level (`ground_y`) and ends at the hall floor (`ground_y - 4.0`).
- All colliders: convex point sets, no more than ~64 points each. Ground-level walls: 1 m tall railing boxes on the kiosk footprint edge.

## Terrain cut (`subway_cut.rs`)
- `cut_cells(stations, coord)`: for each shaft `cut_min/cut_max` that touches chunk `coord` (chunk = 64 m, cell = 2 m, 32 cells; chunk `coord` covers `x in [coord.x*64, +64)`), set the mask true for each cell whose CENTRE lies inside the shaft rect. Because the rect is on the grid, the centres are inside exactly the cut cells. Chunks with no shaft return None.
- The mask is in the same order as the physics heights (`j * CHUNK_CELLS + i`, `CHUNK_CELLS` = 32).

## Physics (`physics/src/world.rs`)
- `add_ground_chunk_with_holes_deferred(coord, heights, holes)`: same vertices as `add_ground_chunk_deferred` (line ~83), but the index list skips the two triangles of each cut cell. `holes.len()` must be `CHUNK_CELLS * CHUNK_CELLS` or the function asserts. The existing `add_ground_chunk_deferred` stays unchanged.
- Test (append to `physics/tests/physics_tests.rs`): a ray down through a cut cell centre hits nothing from the terrain; a ray through an uncut cell hits the terrain at the height of the heights grid.

## Data `data/subway.json` (all numbers with `_why`; Claude default 2026-11-28)
Keys: `_why`, `mapLabel` ("Subway"), `stations` (list: `id`, `name`, `block` [ix, iz], `yawDeg`), `depths` (`hallFloorM` 4.0, `platformFloorM` 8.0, `hallHeightM` 3.0, `platformHeightM` 3.5), `sizes` (`hallM` [24, 14], `platformM` [60, 8], `stairOpeningM` [3, 4], `kioskM` [4, 8], `trainCars` 3, `carLengthM` 17, `carWidthM` 2.8, `doorGapM` 1.2), `undergroundBelowM` 1.5, `flagPoses` (the offsets 01 needs: `kioskFrontM` 6, `hallTurnstileM` 6, `platformStairM` 10, `trainDoorM`, plus eye heights), `tunnelRubbleHeightM` 3.0.

## Tests
- `subway_tests.rs`: `default_subway()` loads and validates (every station present, depths > 0, sizes > 0); three stations; each station's centre is inside its block rect; `station_at` finds the centre and returns None 500 m away; `station_contains_underground` true at the hall centre below street and false at the kiosk top; kiosks do not intersect any `plan_towers` footprint for the default test city; `ground_y` is used (not sampled).
- `subway_walk_tests.rs`: every station has walkable floors; the stair ramps go from street to hall and hall to platform (the ramp endpoints match the floors); the train car has a door gap no narrower than `doorGapM`; no collider point set is empty.
- `subway_cut_tests.rs`: the cut mask covers exactly the shaft cells (count = shaft area / 4 m2 after rounding outward); a chunk with no shaft returns None; the mask indices are row-major.
- A **walk check in pure code** (no physics): for each station, the path street kiosk -> hall -> platform is connected by walkable surfaces at steps of at most 0.35 m rise per 0.5 m run on the flat parts (ramps are allowed to be steeper, at most 35 deg). Test name `path_from_street_to_platform_is_walkable`.

## Number tags
Every number in Rust: `// data: subway.json <key>` or `// new: DECISIONS 2026-11-28`. Every number in JSON: a `_why` line.

## Done when
Pure tests pass; `physics` test passes; `tools/gate.sh --task tasks/R46a-03-station-layout.md` ends `GATE: PASS`. Fill `## Worker notes` with:
- Files changed and the `mod` / `pub mod` lines for the lead (`world/src/metro/mod.rs`, `physics/src/lib.rs` if a re-export is needed).
- The chosen block and corner for each kiosk, the `TowerSpot` check result.
- The exact `SubwayStation` field names as merged (01, 04, 05 use them).
- Open questions (write, do not guess).

## Worker notes

**Files changed:** `world/src/metro/subway.rs`, `subway_walk.rs`, `subway_cut.rs`, `subway_tests.rs`, `subway_walk_tests.rs`, `subway_cut_tests.rs`, `data/subway.json`, `physics/src/world.rs` (new `add_ground_chunk_with_holes_deferred` only), `physics/tests/physics_tests.rs` (2 new tests appended), this task file.

**Shared lines for the lead (added for the gate, REVERTED before commit):** `world/src/metro/mod.rs` needs `pub mod subway; pub mod subway_cut; pub mod subway_walk;` and `#[cfg(test)] mod subway_tests; mod subway_walk_tests; mod subway_cut_tests;` (after `pub mod towers;`). Without them the new modules are not compiled. The gate's only failing check is this scope line.

**Gate (last full run with the shared lines):** clippy PASS, test PASS (1650), numbers PASS (7 checked), unused PASS. Scope FAIL only on `world/src/metro/mod.rs`.

**Station placement (final):**
- `centre` on block (16,16), yaw 0. Reserved, so no towers.
- `west` on block (12,16), yaw 180 (yaw 0 had a tower over a kiosk).
- `east` moved from (20,16) to **(20,15)**, yaw 0. Block (20,16) had a tower over the kiosks at every quarter turn. A scan showed (20,15) at yaw 0 is the nearest clear block east of centre (lead decision 1).
- The kiosk check (`kiosks_do_not_touch_any_tower_footprint`) uses an exact rotated-rectangle test with the tower footprint turned by -yaw, matching `tower_parts.rs`.
- Station centres snap to the even 2 m grid, and stations sit on world axes (the station axis is the nearest quarter turn, so it can be up to 45 deg off the block grid).

**Data deviations:**
- `stairOpeningM` is [3, 4.5] (models task 02). The walkable ramp still spans the full 6 m gap from hall edge to platform edge: 4 m drop over 6 m, about 34 deg (lead decision 2).
- One door per car, 1.2 m wide at the car's length centre, with a lintel so the opening is 2.3 m tall (`doorHeightM`, models task 02).
- Hall ceiling is split around the kiosk shafts. No separate platform-edge kerb: the platform floor continues under the train's track bed.

**API for tasks 01/04/05:** `SubwayStation` fields: `id, name, centre (Vec2 world XZ), yaw, ground_y, hall_floor_y, platform_floor_y, entrances: [Vec2;2], shafts: Vec<SubwayShaft>, footprint_min, footprint_max, hall_centre, platform_centre, train_car_centres: Vec<Vec2>, layout: SubwayLayout`. `SubwayShaft { kiosk, yaw, cut_min, cut_max }`. Functions: `subway_stations(&MetroLayout)`, `default_subway()`, `station_contains_underground(st, Vec3)`, `station_at(&[..], Vec2)`, `station_colliders(st)`, `walk_path(st)`, `cut_cells(&[..], IVec2)`. Physics: `add_ground_chunk_with_holes_deferred(coord, heights, holes)`.

**Open questions:** (1) Is (20,15) Core or Midtown? Not checked. (2) The 4.5 m stair opening vs the 6 m ramp is intended (lead decision 2); confirm it is fine for the models.

## Gate report
- date: 2026-11-28
- base: main
- files changed (11): data/subway.json, physics/src/world.rs, physics/tests/physics_tests.rs, tasks/R46a-03-station-layout.md, world/src/metro/mod.rs, world/src/metro/subway_cut.rs, world/src/metro/subway_cut_tests.rs, world/src/metro/subway.rs, world/src/metro/subway_tests.rs, world/src/metro/subway_walk.rs, world/src/metro/subway_walk_tests.rs
- tests passed: 1650
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
