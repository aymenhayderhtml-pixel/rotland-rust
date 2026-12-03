# R54-03: loot crates in about half of the normal cabins

Wave 2 (after R54-02 is merged: the crate height is the cabin floor on the pad). Read first: `tasks/R54-common.md` (sections C and D), `world/src/lake/island_loot.rs` (all, 73 lines), `world/src/lake/island_spots.rs` (lines 50-70), `world/src/generator_contents.rs` (lines 380-420), `world/src/loot.rs` (lines 12-35 and 73-125), `data/island_content.json` (first 30 lines), `world/tests/island_content_tests.rs` (crate tests), `world/tests/r50_12_cabin_floor_tests.rs`.

Test: cabin_crate

Files: world/src/poi_loot.rs (NEW), world/src/lake/island_loot.rs, world/src/generator_contents.rs, data/poi_loot.json (NEW), world/tests/poi_loot_tests.rs (NEW), tasks/R54-03-cabin-crates.md

## Goal
About half of the normal cabins hold the same three searchable crates as the island cabin (same table `cabin`, same model `crate_loot`, same spots inside the walls). The choice is deterministic from the seed. Door corridor free. No old crate id changes.

## Do
1. `world/src/lake/island_loot.rs`: move the crate-making part into `pub fn cabin_crate_spots(generator, origin: Vec2, yaw: f32, floor_y: f32, locals: &[[f32; 2]], table: &str, id_prefix: &str) -> Vec<LootSpot>` (uses `local_to_world` from `island_spots.rs`, `crate_spot`, the existing `CRATE_MODEL`). `island_cabin_loot` calls it with the island values and must return IDENTICAL output (same ids `island_cabin_{i}`, same positions, yaws, tiers, tables). Make `CRATE_MODEL` and `CABIN_TABLE` `pub(crate)` if needed. Keep the file under 300 lines.
2. `data/poi_loot.json` (NEW): `{ "cabinCrateShare": 0.5, "_source": "new: DECISIONS 2026-12-03 (half of normal cabins get the island's three crates; Claude default)" }`.
3. `world/src/poi_loot.rs` (NEW, under 250 lines):
   - `pub fn cabin_has_crates(seed: i32, poi_id: &str, share: f32) -> bool`: `DotnetRandom` seeded from a stable hash of (seed, poi id) with its own salt (`// new: DECISIONS 2026-12-03 salt`), then `next_double() < share`. Pure.
   - `pub fn cabin_crates(generator, pois: &[PoiInstance]) -> Vec<LootSpot>`: for each POI whose `building_id == "cabin"` and `cabin_has_crates`, call `cabin_crate_spots` with `origin = poi.position.xz`, `yaw = poi.yaw`, `floor_y = poi.position.y + cabinFloorM` (`island_content.json` `cabinFloorM`, read through `island_content()` or `IslandContent::default()`), locals = `island_content().cabin_crates`, table `"cabin"`, id prefix `format!("{}_crate", poi.id)`.
4. `world/src/generator_contents.rs` `chunk_crates_from`: add `crates.extend(crate::poi_loot::cabin_crates(self, pois));` next to the island line (about line 410). Only that line.
5. Door corridor: the local spots are the island's (tested in R50-12 against the door). Test them again for a normal cabin: no spot inside `x +-0.6, z -2.35..-0.9` (the door corridor, cabin frame).
6. Tests (`world/tests/poi_loot_tests.rs`, seeds 42 and 7):
   - the share: over at least 200 cabins, 40-60% get crates (fails if the share is ignored);
   - the same seed gives the same list twice (determinism);
   - each crate stands on the floor: y = cabin `position.y + 0.1` (exactly), and the floor top is above the ground at all 4 lot corners (reuse the R54-02 check);
   - each crate is inside the cabin lot (local x, z within the lot minus 0.3 m);
   - the door corridor is free;
   - ids are unique across the chunk and different from the random crate ids (`"{x}_{z}_{n}"`) and from `island_cabin_*`;
   - the island output is unchanged (the existing island tests still pass; add one golden if none covers the ids);
   - a cabin with no crates still has no crates (other POI types get none).
7. Gate: `tools/gate.sh --task tasks/R54-03-cabin-crates.md --quick` while fixing, full gate before commit.

## Pictures (lead)
A normal cabin with its share: the search prompt in front of a crate, and one cabin without crates. Use `--shot` with `--save-dir=/tmp/r54-03-saves`, muted, under 3 minutes.

## Do not
- Do not change `island_content.json` cabin positions, the table, or the model.
- Do not change random crate placement (`loot.rs`): random crates already skip POI lots.
- Do not reuse an id: opened crates are saved by id.

## Worker notes
(fill in: the share measured over N cabins, a golden for the island output, shared-file lines for the lead)

## Gate report
