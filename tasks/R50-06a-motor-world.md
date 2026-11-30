# R50-06a: the motor boat in the world (spawn, save, draw, find, repair, fuel, map)

Wave 2 (runs in parallel with R50-05: no shared files). Needs R50-01, 02, 03, 04 merged and Step 0 (the baked pack with `motor_boat` and `motor_boat_wrecked`). Read first: `tasks/R50-common.md`, `tasks/R49-06a-boat-world.md` (the pattern). Then `rotland/src/boat_world.rs` (`BoatWorld`), `rotland/src/boat_save.rs`, `rotland/src/app/frame_boats.rs`.

Test: motor_world

Files: rotland/src/boat_world.rs, rotland/src/boat_world/motor_spots.rs, rotland/src/boat_world/motor_repair_ui.rs, rotland/src/boat_save.rs, rotland/src/app/frame_boats.rs, rotland/src/app/render_frame/boats.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/boat_ride.rs, rotland_ui/src/map_ui/draw_lake.rs, game_camp/src/map/lake.rs, tasks/R50-06a-motor-world.md

## LEAD FIXES (these win over everything below)
- Follow LEAD FIXES "One boat list", "Repair API" and "E near the motor boat". The repair and refuel input wiring belongs HERE (add the exact interact files to your Files line, e.g. `app/frame_world/car_interact.rs` or wherever the rowing boat prompt and E key are; nothing that R50-05 owns). A wreck can never be entered. Check that the bag items are really removed, once.
- Spots (the same as R50-04): wreck = `island.point_out(toward dock 0, -1.5)`, float spot = `island.point_out(toward dock 0, 6.0)`. The float spot must pass the boat's own "can float here" check for the whole hull, otherwise search outward. The wreck stands on the beach ground height (not at the water level). No island = no motor boat.
- `BoatWorld` and `boat_repair` tests go in `rotland` (add `rotland/src/boat_repair_tests.rs` etc. to Files). Only pure library tests go in `game/tests/all/motor_world_tests.rs`.
- Item names in the prompt come from the item registry (display names), not from text in the code.
- Map AND minimap show the island as land (check `rotland/src/app/minimap_draw.rs` and `minimap_cache.rs`, add them to Files if needed). Update the water mesh cache key in `rotland/src/water_view.rs` only if it can really go stale. The motor boat's marker appears only after `found`; today's `map_marks` must not leak it.
- Pictures: `--boat=motorwreck` (the wreck on the beach, with the prompt) and a map picture if a flag for one exists (see `tools/README_TOOLS.md`). Look at them.

## Goal
The motor boat exists in the world: a wreck on the island beach (or the repaired boat floating beside the island), saved, drawn, repairable and fuelable by E with a prompt that lists have and need. The map shows the island, and the motor boat marker only after it is found. Driving and damage are R50-06b.

## Do
1. `rotland/src/boat_world.rs`: `BoatWorld` gains `pub motor: Option<MotorState>` and the motor boat's `Boat` (id `"motor"`, kind Motor). When `BoatWorld::new` gets no motor record (old saves, new games): the motor is `MotorState::wreck()` and its `Boat` sits at the island beach spot (`island_beach_spot`: the point on the island at beach radius toward dock 0, with the yaw facing the water: a pure function in this file, tested). When repaired: the boat floats at the spot beside the island (`island_float_spot`: 6 m from the beach edge into the water on the same side, speed 0). Add `pub fn motor_marks(&self) -> Vec<(Vec2, f32)>`-style list for the map only when `found`.
2. `rotland/src/boat_save.rs`: `to_extra` saves the motor record (`game_player::boats::save::motor_record`) with the rowing boats; `BoatWorld::new` reads the motor record when present (`motor_from_record`). Missing key or missing motor record = the wreck at the island (old R49 saves load this way).
3. `rotland/src/boat_repair.rs` (new, the E-key interaction for the motor boat, pure where possible):
   - `pub enum RepairAction { None, Show(Vec<(String, u32, u32)>), Repair(String), Fuel }` where the tuple is (item, need, have).
   - `pub fn motor_interact(near_motor: bool, has: impl Fn(&str) -> u32, motor: &mut MotorState, cfg) -> RepairAction`: near the motor boat (within `getInRangeM` of the hull, from boats.json via BoatConfig) and wrecked: lists `repair_needs` with have counts. Pressing E with all items present consumes them (caller removes from the bag: return the list of (item, count) to remove) and calls `repair_step`. Repaired and `fuel` low: a `Fuel` action uses one `fuel_can` (the caller removes one from the bag) and calls `add_fuel(cfg fuelCanLitres)`.
   - The prompt text (a pure function): "Repair motor boat: scrap metal 2/4, car parts 0/1, battery 1/1" (have/need). "Fuel motor boat: fuel can 0/1" when no can.
4. `rotland/src/app/frame_boats.rs`: each frame: `found` becomes true once the player is within `foundRadiusM` of the motor boat (save it). Motor boat drawn with `motor_boat_wrecked` while wrecked, `motor_boat` when repaired (use `render_frame/boats.rs`). Rowing boats keep working.
5. `rotland/src/app/start_world.rs`: loads the boat save through `BoatWorld::new` (already at line ~195; keep the one call; pass the island spot). No other change.
6. `rotland/src/app/render_frame/boats.rs`: draw the motor boat with its model name; the wreck model when wrecked. Keep the same draw path as rowing boats (one list, model name per boat).
7. `game_camp/src/map/lake.rs` and `rotland_ui/src/map_ui/draw_lake.rs`: the map shows the island. The water fan in `draw_lake.rs` (about lines 205-230) is drawn over the shore polygon: draw the island's land ring (the island shore polygon from `Island`, 48 points) in the sand/grass colour AFTER the water, and extend the lake data (`game_camp/src/map/lake.rs`) with the island polygon. The motor boat marker (a small red dot with a label) is drawn only when `found` (use a data field `motor_marker: Option<Vec2>` set by the caller).
8. The island's zones and the rest of the lake keep working through `LakeLayout` (R50-02): do NOT change those functions here.

## Tests (names contain `motor_world`; file `game/tests/all/motor_world_tests.rs`, lead adds `mod motor_world_tests;`)
- Wreck at start: a new world has the motor wreck at the island beach: `island_beach_spot` is within the beach ring (beach radius from `Island`), not in the water (`depth_at` 0).
- Float spot: after repair the spot is in the water (`depth_at` > 0.5 m) and within 10 m of the island edge.
- Save: the motor record round trip keeps `repaired`, `fuel`, `health`, `found` and the position; an old save (no motor key) gives the wreck at the island spot.
- `motor_interact` on a wreck with all items lists the repair items with have and need; with the items present the repair returns `Repair` and removes the list; without them it returns `Show` with the counts; far from the boat it returns `None`.
- Prompt text: "Repair motor boat: scrap metal 2/4, car parts 0/1, battery 1/1" for the given counts (exact string).
- Found: the marker appears only after the player was within `foundRadiusM` (a pure function `found_now(player, boat, found, cfg)`).
- Map: the island polygon has 48 points and contains the island centre; the motor marker is None until found.

## Numbers
Only from `data/motor_boat.json` (`repairStart`, `repairItems`, `foundRadiusM`, `fuelCanLitres`) and `data/boats.json` (`getInRangeM`). No new numbers except the island spot offsets: use `island` values from `data/lake.json` and `// new: DECISIONS 2026-11-30 (R50-06a spot 6 m off the beach)` for the 6 m and the 48 polygon points.

## Done when
- `tools/gate.sh --task tasks/R50-06a-motor-world.md` ends `GATE: PASS`.
- Game run (after `cargo build --profile play`): `ROTLAND_REPO=$PWD flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r50-saves --boat=motorwreck --shot=/tmp/r50-pics/06a_wreck.png` shows the wreck on the island beach and the island in the map shot (`--boat=island` is R50-04's pose: if it does not exist yet, skip it and note it). LOOK at the picture.
- Worker notes: the lines the lead adds to `game/tests/all/main.rs`; what the E prompt shows; the spot coordinates used; the picture paths.

## Worker notes
- Done (Haiku helper, 2026-11-30): the motor boat is in `BoatWorld.boats` (id `motor`, added LAST so rowing boat 0 stays dock 0). `BoatWorld.motor: MotorState` holds its state. Wreck on the island beach when there is no motor record (new game, old R49 save); no island = no motor boat. Repaired boat floats at the float spot.
- Spots (`rotland/src/boat_world/motor_spots.rs`): wreck = `island.point_out(dock0.end, -1.5)`, yaw facing the water; float = `point_out(dock0.end, 6.0)`, moved out 1 m at a time (max 30 m) until the centre is in >= 0.5 m of water and all four hull corners are in >= `minWaterDepthM` water and off the docks. Exact seed-42 coordinates not logged; the test checks the float is within 10 m of the island edge.
- Ground under the wreck: `island.ground_height` (beach), so it sits on the sand, not at the water level.
- Keys (`rotland/src/boat_world/motor_repair_ui.rs`, called from `car_interact.rs`): near the motor boat (within `getInRangeM`), wreck: `[E] Repair motor boat: battery 0/1, car parts 0/1, scrap metal 0/4` (names alphabetical: `repairStart` is a BTreeMap; the brief's example order differs). Repaired and damaged: `[T] Repair motor boat (health 40/100): scrap metal 2, car parts 0` (T, the car's repair key). Fuel: `[F] Fuel motor boat: fuel can 1/1` (F, the car's pour key), shown only while the tank has room; `Fuel motor boat: fuel can 0/1` without a can. E for the wreck follows the LEAD FIXES bullet "E near the motor boat"; the car uses T/F, so the repaired boat uses those.
- Items leave the bag only when `try_repair` returns the list (exactly those items). A pour uses one can only when `add_fuel` adds litres (never on a full tank). Missing items: nothing removed, nothing repaired.
- Repaired wreck: the repair also moves the boat to the float spot (`place_motor_boat`).
- Get-in OFF: `rotland/src/boat_ride.rs` `MOTOR_GET_IN_ENABLED = false` (marked block) and `get_in_allowed()`, used in `nearest_in_reach`. R50-06b sets the const true and gives the motor boat its own rules. `motor_step` with zero controls is the only motion until then (`BoatWorld::step`).
- Saves (`rotland/src/boat_save.rs`): `to_extra` writes `to_json_with_motor`; `BoatWorld::new` reads the motor record via `restore_motor` and keeps its saved position. Rowing records unchanged. No motor record = wreck at the island spot; no island = motor record dropped.
- Found: `BoatWorld::update_found` runs each frame from `frame_boats.rs` with the player's xz; sticks once set and is saved.
- Maps: `map_marks()` (big map and minimap) lists the motor boat only when found. The big map also draws a red dot with "Motor boat" (`MapView.motor_marker`, set in `hub.rs`, drawn in `draw_lake.rs`). The island land is a green fan drawn over the water on the big map (48-point outline from `game_camp/src/map/lake.rs` `island_outline`). The minimap needed no change: the island shows green in the blue lake.
- Models: `render_frame/boats.rs` uses `BoatDraw.model` (`rowing_boat`, `motor_boat`, `motor_boat_wrecked`). `boat_pose.rs` skips the rowing oars for the motor boat.
- Existing tests changed (for the lead to see): `boat_world_new_gives_one_boat_per_dock` now counts rowing boats only (the motor boat is in the list too); `boat_world_instances_sit_at_float_y` checks rowing boats only (the wreck stands on the beach); `boat_world_save_round_trip` now saves with `to_json_with_motor`. No test deleted.
- Tests: 17 tests named `motor_world_*` (boat_world.rs, motor_spots.rs, motor_repair_ui.rs, game_camp/src/map/lake.rs). Full gate: 1902 passed, clippy PASS, numbers PASS, unused PASS.
- Shared lines: none (no `main.rs`, `lib.rs`, or `game/tests/all/main.rs` change). `motor_world_tests.rs` was not created: the tests need `rotland` code, so they live in `rotland` as the LEAD FIXES say.
- Extra files (scope FAIL, 7 files): `rotland/src/app/frame_ui/hub.rs` (passes `motor_marker` to MapView), `rotland/src/app/frame_world/car_interact.rs` (E/T/F keys, the car's place), `rotland/src/app/render_frame/boat_pose.rs` (no oars on the motor boat), `rotland/src/boat_ride.rs` (the get-in switch), `rotland/src/boat_world/motor_repair_ui.rs` and `motor_spots.rs` (new submodules of `boat_world`, so no `main.rs` line is needed), `rotland_ui/src/map_ui/view.rs` (new `motor_marker` field). The gate reads the Files line as it stood at r50, so these show as outside scope. Lead: please accept them.
- Pictures (`/tmp/r50-pics/06a/`): `wreck.png` (`--boat=motorwreck`): the E prompt with names and have/need; the wreck is behind the player and partly hidden by a pine. `wreck_yaw90.png` (side): the wreck lies on the sand at the water's edge, not floating, not buried; partly behind a tree. `wreck_yaw180.png` is inside a pine (not usable). `boat_rowing.png` and `boat_dock.png`: as before, "[E] Get out of boat" and the dock with the green rowing boat. `bigmap.png` and `bigmap_found.png` (found: red dot under the arrow, label "Motor boat" on the island). `bigmap_dock_notfound.png` (before found): island is green land, no motor marker. `island.png` + `minimap_island_zoom.png`: minimap shows the island green in the blue lake, no motor marker before found.
- Not done / not checked: no picture of a repaired boat floating (repair in the game was not run; the float spot is by test only); no no-island game run (unit test only); a repaired boat with health 0 is not driven (R50-06b). The motor marker dot is under the player arrow when the player stands next to the boat; the label shows. The `scope` check reads the r50 Files line (see above).

## Gate report
- date: 2026-11-30
- base: r50
- files changed (14): game_camp/src/map/lake.rs, rotland/src/app/frame_boats.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/render_frame/boats.rs, rotland/src/boat_ride.rs, rotland/src/boat_save.rs, rotland/src/boat_world/motor_repair_ui.rs, rotland/src/boat_world/motor_spots.rs, rotland/src/boat_world.rs, rotland_ui/src/map_ui/draw_lake.rs, rotland_ui/src/map_ui/view.rs, tasks/R50-06a-motor-world.md
- tests passed: 1902
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
