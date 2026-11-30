# R50-06a: the motor boat in the world (spawn, save, draw, find, repair, fuel, map)

Wave 2 (runs in parallel with R50-05: no shared files). Needs R50-01, 02, 03, 04 merged and Step 0 (the baked pack with `motor_boat` and `motor_boat_wrecked`). Read first: `tasks/R50-common.md`, `tasks/R49-06a-boat-world.md` (the pattern). Then `rotland/src/boat_world.rs` (`BoatWorld`), `rotland/src/boat_save.rs`, `rotland/src/app/frame_boats.rs`.

Test: motor_world

Files: rotland/src/boat_world.rs, rotland/src/boat_save.rs, rotland/src/boat_repair.rs, rotland/src/app/frame_boats.rs, rotland/src/app/start_world.rs, rotland/src/app/render_frame/boats.rs, rotland_ui/src/map_ui/draw_lake.rs, game_camp/src/map/lake.rs, game/tests/all/motor_world_tests.rs, tasks/R50-06a-motor-world.md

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
