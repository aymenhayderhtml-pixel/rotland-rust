# R54-02: flat ground pad under POI cabins (ISSUES 009)

Wave 1. Read first: `tasks/R54-common.md` (section C), `world/src/generator.rs` (lines 195-300), `world/src/poi.rs` (lines 146-300), `world/src/settlement.rs` (lines 113-141), `world/src/scatter.rs` (`ground_normal` only), `world/tests/r50_12_cabin_floor_tests.rs` (the cabin floor example), `data/poi.json` (first 8 lines).

Test: poi_pad

Files: world/src/poi_pad.rs (NEW), data/poi_pad.json (NEW), world/src/poi.rs, world/src/generator.rs, world/src/scatter.rs, world/tests/poi_pad_tests.rs (NEW), tasks/R54-02-cabin-ground-pad.md

## Goal
Every normal POI cabin stands on a flat pad. The green ground no longer comes up through its floor. Terrain outside the cabin blends back to the natural ground. Old saves load: POI positions, yaws and ids do NOT change.

## Design (fixed by the scout; do not change without the lead)
- **Pad height** = the POI's lowest corner, computed from the UNPADDED height (the same `lowest` that `try_place` already stores as `poi.position.y`). Cut only: no fill. Max cut is `maxSink` 1.5 (already enforced).
- **Flat zone** = the cabin lot (`PoiBuildingDef` half width and depth) grown by `flatMarginM`. **Blend** from flat to natural ground over `blendM` outside the flat zone (smooth step, like `SettlementGround::flatten`).
- **Cabins only**: `building_id == "cabin"`. Other POIs keep today's heights (say so in Worker notes if you see a reason to change this; don't).
- **Placement reads the UNPADDED height**: add `WorldGenerator::height_unpadded(x, z)` (same as `sample(...).0` but without the POI pads). `PoiPlacer::try_place` and `ScatterPlacer::ground_normal` used for it must use it. This keeps every POI position, yaw and id identical to today: the test proves it.
- **Where the pad goes** in `sample()`: AFTER `apply_outer_height` (town blend), BEFORE the forest weight. Roads, water and metro flatten stay in `apply_roads_and_water` / metro, which run inside `apply_outer_height` (so a road crossing a pad keeps the road height: say so in Worker notes if a cabin sits on a road in the test seeds).
- **Pad lookup**: a cabin's footprint can reach at most its `reach` + `flatMarginM` + `blendM`. Only chunks with even x and even z can hold a cabin. For a point, check the cabins of the chunks within reach (cache the cabin list per chunk in a `Mutex<HashMap<IVec2, Vec<PoiInstance>>>` or similar on the generator, built lazily; it is pure). Say the cache size and the time added in Worker notes.
- Cabin POI placement is the first building type (`buildings[0]`), so the cabin result does not depend on other types.

## Do
1. `data/poi_pad.json` (NEW): `{ "flatMarginM": 0.5, "blendM": 4.0, "_source": "new: DECISIONS 2026-12-03 (cabin pad; flat margin and blend are Claude defaults)" }`.
2. `world/src/poi_pad.rs` (NEW, under 250 lines): `PoiPadConfig` (serde camelCase, `from_repo`, `Default` = the values above), `pad_height`, `pad_blend(raw, x, z, cabins, cfg) -> f32` (pure: returns the blended height for one point). Unit tests inline or in `world/tests/poi_pad_tests.rs`.
3. `poi.rs`: placement uses the unpadded height and `ScatterPlacer::ground_normal` unpadded. Keep the function signatures; add a `height` closure parameter only if needed.
4. `generator.rs`: add `height_unpadded`, add the pad step as above, add the cabin cache. `raw_height` unchanged.
5. `scatter.rs`: `ground_normal` gets an unpadded variant or a parameter; the scatter props keep using the padded height (props follow the new ground).
6. Tests (`world/tests/poi_pad_tests.rs`), seeds 42 and 7, at least 40 cabins in total:
   - **Every cabin corner**: for each cabin, each of the 4 lot corners and the centre: `terrain_height(corner) <= cabin.position.y + 0.1 + 1e-3` (the floor top is `position.y` + `cabinFloorM` 0.1; use `island_content` `cabin_floor_m` or the same constant, tagged). This test must FAIL on today's code (show the failing number first in Worker notes).
   - **Flat**: inside the flat zone the height is exactly `position.y` (within 1e-4).
   - **Blend**: a point 2 m outside the flat zone is between the pad and the natural height; a point beyond `blendM` equals the unpadded height.
   - **Placement unchanged**: `PoiPlacer::place` gives the same list (ids, positions, yaws) with the pad code on as with it off (use a test switch or compare against the stored list for seed 42 from before the change: write the list into the test as a golden, generated before the code change).
   - **Non-cabin POIs** keep their height (a shed or house point gives the unpadded value).
   - **Terrain stays green**: `terrain_paint` / ground colour of a cabin's neighbourhood is unchanged in biome paint (the pad only changes height; assert the paint function is called with the same inputs, or skip if too heavy, and say so).
   - **Cut bank**: the largest height change inside the flat zone is at most `maxSink` (1.5).
7. Run `tools/gate.sh --task tasks/R54-02-cabin-ground-pad.md --quick` while fixing; the full gate before commit.

## Pictures
Lead does this after merge: normal cabin from inside (floor above grass) and outside (bank). Helper: none, but you may take one run with `--shot` if it is cheap; `--save-dir=/tmp/r54-02-saves`.

## Do not
- Do not change `data/poi.json`, `data/settlements.json`, the settlement flatten, or the island cabin.
- Do not touch `ground_detail` (R54-01 owns it) or any loot file (R54-03 owns it).
- Do not write a save or read the owner's save folders.

## Worker notes
(fill in: the failing test value before the fix, cache size and time added per chunk, cabins on roads in seeds 42/7, shared-file lines for the lead)

## Gate report
