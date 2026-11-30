# R50-12: the inside of the island cabin

Found by the lead in `/tmp/r50-pics/07/cabin_inside.png`. Cabin model: `tools/blender/buildings/cabin.py` (Blender x, y; the game's local z = -Blender y; the floor is raised by `F`).

Test: r50_12

Files: data/island_content.json, world/src/lake/island_content.rs, world/src/lake/island_loot.rs, world/tests/island_content_tests.rs, rotland/src/ground_detail.rs, tasks/R50-12-cabin-inside.md (add the files you need, with the reason), world/tests/r50_12_cabin_floor_tests.rs (NEW: the cabin crate tests; island_content_tests.rs is already past 300 lines), rotland/src/ground_detail/buildings.rs (NEW: POI floor outlines and their tests, kept out of ground_detail.rs; it is a child module so main.rs is not touched), rotland/src/app/render_frame.rs (one argument: the tuft layer now gets the streamer's loaded chunks for their POI list)

## A. Loot containers
Checked by reading: `cabinCrates` (-1.9, 1.2) is inside the bed, (1.9, -0.6) touches the table, and all three use the terrain height, not the cabin floor. The model already has `loot_1` (table), `loot_2` (shelf top) and `loot_3` (bed). R50-05 said that the POI makes no containers: NOT proven.
1. Prove it: follow how POI `loot_N` markers become searchable containers for a normal cabin, and test, through the real functions, what the `island_cabin` POI gives. Report the number, the positions and the loot table.
2. If the markers work: remove the three extra cabin crates (2-4 containers is the rule, so the 3 markers are right). If they don't work for `island_cabin` but do for normal cabins, make them work the same way. Only if markers never make containers anywhere, keep crates, but move them to free floor, on the floor's real height, where the player can reach them, with no furniture, wall or doorway overlap (test against the model's furniture boxes).
3. Saves: nothing else changes its id, position or loot. No opened-crate id is reused for something else.
4. Check the cabin's two zombies and the player can walk in through the door (the yard props and the cabin's height above the ground don't block it), and that the raised floor isn't below the ground at any corner.

## B. Grass through the floor
`rotland/src/ground_detail.rs` skips tufts in towns, New Halden, roads and water, but has no check for POI buildings.
1. Prove it with a picture of a NORMAL cabin or house far from the lake, from the inside, before the fix. Say whether it is an old fault everywhere or only on the island.
2. Fix it for every building that has this fault: no tufts inside the building's floor outline (its real outline, rotated with its yaw, not the whole yard: grass outside stays as it is). It must be cheap: do it once per chunk or cell when the tufts are made, never per frame, and reuse the POI list the chunk already has if there is one. Measure the time it adds.
3. Tests: no tuft inside the outline of a rotated building; a tuft just outside it stays; tufts far from buildings are exactly the same as before.

## Pictures (look at all of them)
Inside the island cabin before and after (the same camera; use daytime, or a flashlight if there is a flag), a normal cabin inside before and after, and the island from outside (grass still grows right up to the walls). Show each loot place or its search prompt.

## Done when
`tools/gate.sh --task tasks/R50-12-cabin-inside.md --base r50` ends `GATE: PASS`, the proofs are in Worker notes, and the pictures are right.

## Worker notes

Helper (Haiku), 2026-11-30, branch worktree-agent-a9a80acfa5ba9c18a on r50 b78144a.

**A. Proof: loot markers never make containers.** `loot_1..3` in `tools/blender/buildings/cabin.py` are empty nodes in the pack. No Rust code reads a `loot_N` marker (grep: only `pack/src/marker.rs`, `baker/src/transform.rs`, and the ladder code for `ladder_*`). Containers come only from `LootPlacer` random crates (`world/src/loot.rs`, placed outside POI lots) and explicit spots (island, subway, metro, settlements). So the branch is "keep crates".
- Old island crates (probe, seed 42): 3 crates at the ground height 7.545 while the floor top is 7.645 (under the floor). Crate 0 at cabin (-1.9, 1.2) overlapped the bed (`crate at Vec2(-1.9, 1.2) overlaps the bed`); crate 2 at (1.9, -0.6) touched the table.
- Normal cabins (probe, 199 cabin POIs in chunks -40..40): 184 have NO random crate within 12 m, 15 have one. So most normal cabins have nothing to search. Not changed (separate question for the lead).
- Final containers: 3, ids `island_cabin_0..2` (same ids), table `cabin`, model `crate_loot` (0.8 x 0.6 m, solid). Cabin frame (x across, z forward): (1.5, -1.0) in front of the table, (-1.9, -0.9) beside the bed foot, (-0.3, 1.2) in front of the shelf. World, about: (617.8, -1717.7), (621.0, -1716.4), (620.3, -1719.0). Y = cabin floor top (ground under the cabin centre + `cabinFloorM` 0.1).
- How the player searches: E within reach of a crate in front (`rotland/src/crates.rs` `find_target`/`interact`). Prompt "[E] Search crate" is in `after_search.png`.
- Door and floor check: the door corridor (x +-0.6, z -2.35..-0.9) is kept free (test). The yard props are outside the walls, off the door path (checked in the picture, not in a test). The player walks in (`after_island_cabin.png`). The floor top is at or above the ground at all 4 corners and the centre (test). Zombie spawn markers are not crate spots.

**B. Grass through the floor.**
- Before pictures: `/tmp/r50-pics/12/before_normal_cabin.png` (normal cabin `poi_6_-2` at (426.7, -88.5), 2.8 km from the lake): the whole floor is green grass with tufts. `before_island_cabin.png`: tufts on the floor.
- Old fault everywhere: yes. `ground_detail.rs` skipped towns, roads, water, metro but had no check for POI buildings, so every POI building on every map had tufts inside.
- **The tufts are not the whole cause.** Terrain is also above the floor: a probe over 199 normal cabins found a corner above the floor top in 198 (worst 1.52 m; 196 of them 0.3-1.5 m). The island cabin is clean. No pad is cut under POI lots (settlements have `SettlementGround::flatten`). The tuft fix leaves the green terrain in the low part of those floors (`after_normal_cabin.png`). NOT fixed here: a pad changes terrain heights for every POI in the world, POI placement reads raw height (circular), and it needs cut banks outside the outline. The lead must decide this (a new task).
- Fix: `rotland/src/ground_detail/buildings.rs` (new): floor outlines from each loaded chunk's POI list (lot from poi.json, turned by yaw, `PoiGeometry::to_local`). `ground_detail.rs`: the tuft `blocked` check also refuses points inside an outline. The list is rebuilt only when `Streamer.generation` changes. Only the cells near an outline that came in or went out are made again (`buildings::changed`, `near_any`), not all cells.
- Time added: `footprints()` for 3 buildings 0.005 ms (A/B timing only). A/B of cell generation at start (92 cells): 99.9 ms with the check, 100.2 ms without (noise). Cell generation itself is about 1 ms a cell (terrain sampling, pre-existing). Not measured while walking through chunk loads.
- Other grass unchanged: tests compare `world::ground_detail::place` with and without the check for the same cell. Outside tufts are identical in position, model, yaw and scale (the check only removes candidates; no random numbers change). A far cell is identical.
- Island average FPS: `tools/perf_scenes.sh --set island` with `target/play/rotland` (play profile, not release): island 78.4 avg (1% low 21.7), lake 85.5. The earlier r50 run gave 59.1 on another load: not comparable.

**What I SAW (pictures in /tmp/r50-pics/12/):**
- before_island_cabin: tufts on the brown floor.
- after_island_cabin: no tufts on the floor; two crates visible on the floor.
- before_normal_cabin: floor covered in green grass and tufts.
- after_normal_cabin: no tufts, but the front of the floor is still flat green terrain (the B problem above).
- island_out (after): grass grows up to the walls, as before.
- after_search: "[E] Search crate" in front of a crate.

**Existing tests changed:** none. New: `world/tests/r50_12_cabin_floor_tests.rs` (4) and `rotland/src/ground_detail/buildings.rs` (8, inline). Quick gate: 12 passed with filter r50_12.

**Shared lines for the lead:**
- `rotland/src/app/render_frame.rs`: `render.ground_detail.update(..., world_gen, streamer, actors.player)` (one argument).
- `mod buildings;` is inside `ground_detail.rs` (child module, `main.rs` untouched).
- No new numbers besides `cabinFloorM` (sourced from `tools/blender/buildings/kit.py` FLOOR_TOP). Crate positions are in the R50-05 cabin rule row.

**Not done / open:** (1) terrain above normal-cabin floors (see B); (2) 184 of 199 normal cabins have no crate nearby (see A); (3) time added while walking through chunk loads not measured; (4) the pictures were taken with the play profile build.

## Gate report
- date: 2026-11-30
- base: r50
- files changed (8): data/island_content.json, rotland/src/app/render_frame.rs, rotland/src/ground_detail/buildings.rs, rotland/src/ground_detail.rs, tasks/R50-12-cabin-inside.md, world/src/lake/island_content.rs, world/src/lake/island_loot.rs, world/tests/r50_12_cabin_floor_tests.rs
- tests passed: 2015
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
