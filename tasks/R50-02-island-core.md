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
