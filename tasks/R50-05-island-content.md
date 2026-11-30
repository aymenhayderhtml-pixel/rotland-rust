# R50-05: island content (cabin, props, wrecks, loot, zombies)

Wave 2 (runs in parallel with 06a: no shared files). Needs R50-01..04 merged. Read first: `tasks/R50-common.md` (island API, data keys, checked facts: POI cabin, loot, props). Style: `tasks/R49-06a-boat-world.md` (world-side pattern).

Test: island_content

Files: world/src/lake/island_content.rs, world/src/lake/island_place.rs, world/src/lake/mod.rs, world/src/lake/place.rs, world/src/generator_contents.rs, data/island_content.json, world/tests/island_content_tests.rs, tasks/R50-05-island-content.md

## LEAD FIXES (these win over everything below)
- Use `island.landing_spot` / `point_out` (R50-02). Read R50-02's Worker notes: its list of places that treat the island as water (scatter, grass, spawns) is yours when the file is in `world/`; add those files to your Files line (but no R50-06a file). Natural grass should grow on the island.
- The cabin stands at the island CENTRE (not 6 m off it), its door facing dock 0. It must be a real enterable POI building with its containers and zombies. Props only is not good enough: if there is no fixed-spot API, find how the lake village or another fixed place makes buildings and reuse that. Around it: campfire or fishing rack, barrels, crates, stump, log (existing models), so the island looks lived in and dense.
- Total 2-4 loot containers at the cabin, counting what the POI makes itself.
- Wrecks (3): (a) `fishing_boat_wreck` off the island on the side away from dock 0, where the water is about 0.8 m deep (search outward for that depth, resting on the bed, tilted as modelled); (b) a second `fishing_boat_wreck` off the lake's far shore (the side opposite the docks), where the water is about 0.8 m deep; (c) `rowboat_flipped` on the island beach. Each has one loot crate on DRY ground on the closest beach (washed ashore), never under water.
- Every solid thing gets its collider from the same list that draws it. Test each one, including the cutter's tilt and height.
- Pictures: `--boat=island` and `--boat=wreck` (the F1 poses from R50-04), `--save-dir=/tmp/r50-saves`. Look at both. Nothing floats, nothing is sunk into the ground, no water on the beach, the ground is green.

## Goal
Put the content on the island from R50-02: real trees, bushes, rocks and reeds on the land; a fishing cabin (the existing `cabin` POI: its building, loot table and 1-2 zombies come from the POI system); two wrecks on the beach (`rowboat_flipped`) and one `fishing_boat_wreck` if R50-03 made it; explicit loot on the wrecks. Everything is generated per chunk like the lake's other props (deterministic, no per-frame work). No boats here (R50-06a), no map (06a).

## Do
1. `data/island_content.json` (new): `cabinPoi` "cabin", `cabinSpotOffsetM` [0.0, -6.0] (island-relative: 6 m off the centre toward the lake's dock side, pick the side in code from the dock direction), `treeCount` 14, `bushCount` 18, `rockCount` 8, `reedCount` 12 (all new: DECISIONS 2026-11-30), `wrecks` list: `{ "model": "rowboat_flipped", "offsetM": [..], "yawDeg": .., "loot": "cabin" }` x2 and `{ "model": "fishing_boat_wreck", ... }` only if R50-03 made the model (check `tools/blender/boats/` and `assets/models.pack` names), `wreckLootCount` [1, 3] (new). Each key has a `"_why"` line. Add `island_content` to nothing else.
2. `world/src/lake/island_content.rs`: `pub struct IslandContent` (serde camelCase, `#[serde(default)]`, Default = the file's values) and `pub fn load_island_content() -> Result<IslandContent, String>` reading `paths::repo_path("data/island_content.json")` (copy the pattern of `RiversData::load` in `world/src/rivers/mod.rs`).
3. `world/src/lake/island_place.rs`: pure placement, deterministic from the lake seed (use `DotnetRandom` as the lake code does, see `world/src/lake/place.rs` imports):
   - `pub fn island_props(generator: &WorldGenerator, lake: &LakeLayout, island: &Island, content: &IslandContent, coord: IVec2) -> Vec<PropInstance>`: trees/bushes/rocks/reeds on the island land (`island.shore_distance(p) > beach_width * 0.5`, not inside the cabin footprint), and the wreck props at their `offsetM` positions (only those in this chunk, use the `in_chunk` rule of place.rs). Use the existing model names only (see Checked facts list: `tree_pine_01`, `tree_broadleaf_01`, `tree_birch`, `bush_01`, `rock_01`, `rock_02`, `boulder_big`, `reeds`, `cattails`, `rowboat_flipped`).
   - `pub fn island_cabin_spot(island: &Island, content: &IslandContent) -> Vec2`: the cabin's centre (the POI system places the building; this only gives the spot).
   - `pub fn island_wreck_loot(content: &IslandContent, lake, coord) -> Vec<LootSpot>`: one `LootSpot` per wreck in the chunk, `table: Some("cabin")`, `model: Some("crate_loot")`, `yaw` from the wreck, `tier: 1`. Counts in `wreckLootCount` (the seed picks a count in the range).
4. `world/src/lake/place.rs`: `place_lake_props` calls `island_props` when `lake.island` is `Some` (1-3 lines). Do not change dock or boat code there.
5. `world/src/generator_contents.rs`: (a) in the POI list of a chunk (`chunk_contents`, look for where POIs are built per chunk) add the island cabin as a `PoiInstance` with the `cabin` definition when the cabin spot is in the chunk (build it like the other POIs; if there is no fixed-spot API, write that in Worker notes and add the props-only fallback: `crate_loot` and `fishing_rack` near the spot). (b) in `chunk_crates_from` append `island_wreck_loot`. Keep the change to a few lines each. Check `chunk_crates` is the only place crates are read: grep for `chunk_crates` callers.
6. `world/src/lake/mod.rs`: `pub mod island_content; pub mod island_place;` (wave 2: `mod.rs` is free after R50-02).
7. The ground stays green: island props use the palette of the lake props (no new colours).

## Tests (names contain `island_content`; file `world/tests/island_content_tests.rs`)
- Config: `load_island_content()` parses the file; the counts equal the Default; `cabinPoi` is "cabin" and that POI exists in `data/poi.json`.
- Placement is deterministic: the same chunk gives the same props twice (compare the props' model names and positions).
- Props stay on the island land: every tree/bush/rock/reed position has `island.shore_distance(p) > 0` (on land, not in the water).
- Wrecks are reachable: each wreck is within 3 m of water with depth at least 0.1 m or on the beach (`lake.zone_at` is `Beach` or `Shallow`), and no wreck is in deep water (`Deep`).
- Loot: every wreck loot spot is inside its chunk, has table "cabin" and model "crate_loot", and the count per wreck is in `wreckLootCount`.
- Cabin: the cabin spot is 6 m (+-0.5) from the island centre and on the land (`shore_distance > 0`).
- The ground under every island prop is the island height (`ground_height` on land). Use a test helper that reads `WorldGenerator::height` (the same height the chunk mesh uses).
- Collider rule: every visible solid prop placed here has a collider, built from the same model list (test the model names used are in `data/` or `assets/` with a collider list, e.g. `rowboat_flipped` has a collider in `tools/blender/props/rowboat_flipped.py` (grep `add_collider`); if a model has none, write it in Worker notes and do not place it as solid).
- Zombies on the cabin: the cabin POI has `zombies` [1, 2] in `data/poi.json` (test reads the file).

## Numbers
Counts and offsets in `data/island_content.json` (tagged `_why`). Any Rust number: `// data: island_content.json <key>` or `// new: DECISIONS 2026-11-30 (why)`.

## Done when
`tools/gate.sh --task tasks/R50-05-island-content.md` ends `GATE: PASS`. Worker notes: the cabin path (POI or props-only fallback), the wreck list with positions and depths, the loot counts, the lines the lead adds to `world/src/lake/mod.rs` (none if owned), and the names of `chunk_contents` and `chunk_crates_from` callers.

## Worker notes
