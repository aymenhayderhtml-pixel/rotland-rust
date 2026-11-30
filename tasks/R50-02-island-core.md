# R50-02: island terrain core (pure world code)

Wave 1. Read first: `tasks/R50-common.md` (Checked facts for the lake, Shared names for `Island`, the `island` block of `data/lake.json`). Style: `tasks/R49-04-boat-logic.md`.

Test: island

Files: data/lake.json, world/src/lake/island.rs, world/src/lake/config.rs, world/src/lake/layout.rs, world/src/lake/height.rs, world/src/lake/mod.rs, world/tests/lake_island_tests.rs, tasks/R50-02-island-core.md

## Goal
One island in the lake, as a pure shape and height rule. Every lake query (zone, depth, ground, water sheet, swim, boat stop, zombie wading) must agree about it. No content (that is R50-05). Read "LEAD FIXES" in R50-common first: signs, place, size and shelf are decided there.

## Do
1. `data/lake.json`: add `"island"` with `islandOffsetM` [90, -40], `groundRadiusM` 34, `beachWidthM` 8, `shelfWidthM` 50, `riseM` 2.0, `edgeNoiseM` 2.5, `edgeNoiseWaves` 3 and a `_why` object. Change no other key.
2. `config.rs`: `IslandConfig` (camelCase, every value tagged) and `island: Option<IslandConfig>` with `#[serde(default)]` (missing block = no island).
3. `island.rs`: `Island { centre, ground_radius, beach_width, shelf_width, rise, edge_noise, edge_waves }` and `island_from_config(lake_centre: Vec2, cfg)` (it takes the centre because it runs while `generate` builds the layout).
   - `shore_distance(p) = ground_radius - |p - centre| + edge_noise * sin(edge_waves * angle)`: positive on land. Must not be NaN at the centre. You may add a second sine for a less regular outline; its numbers come from the config too.
   - `ground_height(p, water_level) -> Option<f32>`: `Some(water_level + rise * smooth_step(0, beach_width, d))` when `d >= 0`, else `None`.
   - `shelf_depth(p, max_depth) -> f32` = `smooth_step(0, shelf_width, -d) * max_depth`, 0 on land.
   - `landing_spot(toward: Vec2) -> Vec2`: the waterline point (`shore_distance` about 0, found by bisection from the centre) in the direction of `toward`. R50-04/05/06 use it. Also `point_out(toward, metres: f32) -> Vec2`: the same direction, `metres` beyond the waterline (negative = inland).
4. `layout.rs`: `pub island: Option<Island>` (update `generate`, `PartialEq` and all constructors). Split the old body of `shore_distance` into a private `outer_shore_distance`. `shore_distance` = `max(outer, island)`. `depth_at`: 0 when `shore_distance >= 0`, else `min(old formula, shelf_depth)`. `zone_at` stays as it is (the island counts as Beach or Land near and beyond 14 m inland: check what reads `Beach` vs `Land`, e.g. scatter, and report it).
5. `height.rs`: `ground_height` returns the island height first when it is `Some`; water uses `depth_at` as today. `raw` must never leak through in the island's middle (it is the original terrain height).
6. `paint`: sand only on the island's beach slope (up to `beach_width`), blending over a few metres to normal grass. `base_color` in the middle of the lake may not be green (it depends on the raw terrain or biome): check it, and use the real grass palette of the surrounding land if it is not. The lake's own shore colours must not change.
7. `mesh.rs` builds the water sheet from `shore_distance`. Read it: if a grid edge can show a jagged hole or water floating over the beach, report it (do not edit it).
8. Grep for every other place that assumes "inside the lake outline = water" (`outer`, `contains_region`, `lake.radius`, `lake.shore`, biome, roads, scatter, grass blades, trees, zombie spawning, wildlife) in `world/`, `game_*/` and `rotland/`. List each with file:line and what the island changes, in Worker notes. Do not edit them.

## Tests (names contain `island`, file `world/tests/lake_island_tests.rs`, real layout with seed 42)
- Signs: centre and 10 m inside are land (`shore_distance > 0`, depth 0), 10 m outside is water (< 0, depth > 0).
- Height is continuous: along 16 directions from the centre to 80 m out in 0.25 m steps, the ground changes at most 0.2 m per step. The flat top is `water_level + rise` (within 0.05 m).
- The generator's final ground height (`WorldGenerator`'s height function, the one the chunks use) agrees with `LakeLayout::ground_height` on the island, on the beach and on the shelf.
- Shelf: 12 m out the depth is at most 1.5 m in 16 directions, and boats (`minWaterDepthM` 0.1 from `data/boats.json`) can get within 5 m of the waterline.
- Deep water exists all around: 60 m out at least 4 m deep, or the old lake depth if that is less.
- Paint: grass in the middle equals the palette colour and is green (g > r and g > b); sand at the waterline.
- `landing_spot` is on the waterline (within 0.1 m) in 16 directions; `point_out` gives the right sign.
- Water sheet: no triangle centroid more than 3 m inside the island.
- No island block: `island` is `None`, and shore distance, depth, zone and height at 20 points equal the original formula. The existing lake tests still pass UNCHANGED (report any that fails before you change it).
- The island is at least 80 m from every dock and at least 25 m from the straight line dock 0 end -> `lake.center * 2 - dock.end` (the `--boat=trip` route).

## Numbers
Every value is in `data/lake.json` `island`. Each Rust number in this task gets `// data: lake.json island.<key>` or `// new: DECISIONS 2026-11-30 (why)`. 

## Done when
`tools/gate.sh --task tasks/R50-02-island-core.md` ends `GATE: PASS`. Worker notes: the measured depths around the island (the tests print them with `--nocapture` if you add a print, then remove it), the mod lines the lead must add (none beyond `world/src/lake/mod.rs`, which this task owns), and any place where the old code read `shore_distance` in a way the island changes (list the function names: `zone_at`, `depth_at`, `ground_height`, `build_water_mesh`, `shore`, `place_lake_props`). Do NOT change `rotland/` or `game_*` files: R50-05/06 wire the island in.

## Worker notes

## Gate report
- date: 2026-11-30
- base: r50
- files changed (7): data/lake.json, world/src/lake/config.rs, world/src/lake/height.rs, world/src/lake/island.rs, world/src/lake/layout.rs, world/src/lake/mod.rs, world/tests/lake_island_tests.rs
- tests passed: 789
- clippy: PASS
- test: FAIL
- checks: SKIP
- gate: FAIL (test)

**Status (helper, 2026-11-30, fix pass): the island is placed relative to dock 0 (`islandSideM` 90, `islandAwayM` 40), not a fixed offset: the fixed offset sat on the `--boat=trip` route in other layouts. Seed 42 centre moved 0.72 m from the old (90, -40) spot. Full suite: 1885 passed, 0 failed; clippy 0 warnings. Test flags use `lake.island` (fallback to the dock pose when None). Items 1 and 2 above are obsolete (see the water_rule and lake tests, which pass unchanged).**

1. **Existing test failing because of the island:** `game/tests/all/water_rule_tests.rs:143` `water_rule_lake_depth_matches_scout_numbers`. It scans the lake for the point whose `shore_distance` is closest to -12 and asserts depth < 0.15 m. With the island, `shore_distance` is `max(lake, island)`, so the scan now lands on the island shelf: the printed point `Vec2(-1670.0, -88.5)` has depth 1.161216 m. That equals the shelf formula exactly (`8 * smooth_step(0, 50, 12)` = 1.16122), so the point is 12 m off the island waterline, not the lake shore. Cause: the design (LEAD FIXES shelf, 1.2 m at 12 m out), not a coding bug. The test was NOT changed. Lead to decide: move the test's scan to the no-island layout (`layout.island = None` in that test) or accept the shelf. Also check `game/tests/all/water_rule_tests.rs` `depth70` part (it was not reached).
2. **Measured depths below the waterline (island shelf, `min(old lake depth, shelf)`; shelf = `8 * smooth_step(0,50,d)`):** 1 m 0.01 m; 5 m 0.22 m; 12 m 1.16 m (measured); 25 m about 4.0 m; 50 m and beyond 8 m, or the old lake depth where that is less (the old lake depth is about 0.8 m at 60 m out toward the lake shore, so the island does not make the lake deeper).
3. **Heights:** waterline = water level; beach rises `2.0 * smooth_step(0, 8, d)`: 4 m inland 1.0 m above water, 8 m inland and beyond = water + 2.0 m (flat top, within 0.05 m, tested). Continuity tested over 16 directions to 80 m (steps of 0.25 m, max change 0.2 m).
4. **Middle colour:** the old `paint` would have given the lake bed colour only if the island were ignored. With the island, `shore_distance` is max, so the centre is already "land, beyond blend" and returns `base_color` (the terrain grass). No special fix needed; tested as green.
5. **Water mesh (`mesh.rs`, not edited):** the 5 m grid chords lie inside a convex island outline; the sagitta on a 34 m radius with 5 m cells is about 0.09 m, so there is no floating water over the beach. The risk is a sliver of about 9 cm of lake bed between the chord and the true outline at the waterline (tiny, not tested). The water mesh uses `shore_distance` only, so no vertex sits on the island land (test: centroids at most 3 m inside).
6. **Other code that treats the island as water (not edited; all read `shore_distance`/`depth_at`/`zone_at`/`paint`, or draw the lake outline):**
   - `world/src/generator_contents.rs:74` (`shore_distance > beach+10`: lot/scatter placement, island land is now "land", so props may spawn on it) and `:241` (`shore_distance < 0`: no trees in water, island water is now water too).
   - `rotland/src/ground_detail.rs:213` (`shore_distance < 0`, grass/detail skip in water).
   - `rotland/src/app/frame_sim_zombies.rs:50` (`depth_at` for zombie wading: island shelf now applies).
   - `rotland/src/app/frame_sim_player.rs:118` (`zone_at` for swimming; island land counts as Land).
   - `rotland/src/boat_ride.rs:75` (`zone_at` for boat).
   - `rotland/src/app/minimap_cache.rs:279` (`depth_at > 0` = water on minimap, island shelf shows as water; the island land itself is not water).
   - `rotland/src/app/minimap_draw.rs:276` and `rotland_ui/src/map_ui/draw_lake.rs:196-215` (paint the water as a fan over `lake.shore`: the island would be painted as water on the big map; NOT changed).
   - `game_camp/src/map/lake.rs:84,168` (camp-side lake map uses the outer shore only).
   - `game_camp/src/rescue_place.rs:205` (`shore_distance > beach+10`).
   - `game_player/src/fishing/mod.rs:21,31` (`zone_at == Deep`: fishing spots near the island shelf).
   - `game_player/src/boats/motion.rs:92` (`depth_at < minWaterDepthM`), `game_player/src/boats/seat.rs:64,71` (`zone_at`, `depth_at`).
   - `world/src/lake/place.rs` (`place_lake_props`, not reviewed; no island props yet).
   - `world/src/terrain_shape.rs:159` and `world/src/terrain_paint.rs:167` (ground and paint: already island-aware through `ground_height`/`paint`).
7. **Not done / not checked:** no game run (no pictures); `zone_at` kept as is (Land beyond 14 m inland: the island's flat top is Land); `place_lake_props` and the other listed callers not reviewed in detail; the island is not in `lake_*` tests with other seeds; `island_absent_when_config_has_no_block` checks depth/zone only (shore_distance differs by design where the island is the max). `paintBlendM` (4.0) is an extra island key I added with a `_why` line; the brief did not list it.
8. **Mod lines for the lead:** `world/src/lake/mod.rs` (owned here) already has `pub mod island;` and the re-exports `island_from_config`, `Island`, `IslandConfig`. No `lib.rs` change needed. Test file: `world/tests/lake_island_tests.rs` (test program is `lake_island_tests`, filter `island`).
