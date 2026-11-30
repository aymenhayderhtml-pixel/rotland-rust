# R50-08: one free rowing boat on the river `mire_creek` stretch

Wave 4 (after waves 2 and 3 are merged; the river boat reuses the rider code of R50-06b). Only because `docs/RIVER_BOATS.md` passed (stretch of 4074 m; rule: a stretch of 150 m or more gets one boat). Read first: `tasks/R50-common.md`, `docs/RIVER_BOATS.md` (the stretch and its numbers), `tasks/R49-04-boat-logic.md` (the rowing rules this reuses), and the river code `world/src/rivers/mod.rs` (`RiverNetwork::rivers()`, `water_at`, `carve`, `crossings`).

Test: river_boat

Files: data/river_boat.json, game_player/src/boats/river_motion.rs, game_player/src/boats/mod.rs, rotland/src/boat_river.rs, rotland/src/boat_world.rs, rotland/src/boat_save.rs, rotland/src/app/start_world.rs, docs/RIVER_BOATS.md, game/tests/all/river_boat_tests.rs, tasks/R50-08-river-boat.md

## LEAD FIXES (these win over everything below)
- Since this file was written, these were added: the motor boat (`boat_world/motor_*.rs`), the depth-only hull lid (`boat_lid.rs`, `boat_lid_pass.rs`, `hull_lid.rs`, `data/boat_hull.json`), `seated_water.rs` and `noise_push.rs`. Read them first. The river boat needs a lid at the RIVER's surface, or water and white patches will show inside it. The water over a river may be drawn by different code than the lake (`rotland/src/river_view.rs`): check that the lid is drawn before it too.
- **Bridges are not proven.** `docs/RIVER_BOATS.md` only estimates the decks from the ground at both ends. Measure the real lowest solid point (the model and its colliders) of every bridge, road deck or other solid thing over the stretch, compared with the water level. A seated rower needs 1.8 m above the water. If one is too low or has pillars in the way, cut the stretch before it (it must still be at least 150 m long) and say so. Update `docs/RIVER_BOATS.md` with the real numbers.
- Also check for solid things IN the river along the stretch (rocks, pillars, logs, bridges' legs): the boat must stop at them or the stretch must avoid them, and it must never pass through a solid thing.
- Zombies near the river boat follow the same wade rule using the river's depth, or report exactly what they do today (the river is 0.8 m deep and zombies wade at most 0.5 m).
- A dry bank spot for getting out must be found in the real world, not only in a test with made-up water.
- The river boat (id "river") IS in `BoatWorld.boats`. Every place that steps, draws, floats or lets the player out of a boat must use the river's surface for it, not the lake's. Find them all (`float_y`, `get_out_spot`, the get-in check, the rider's y, the camera, swim/drown while seated, the boat's map marker) and add those files to your Files line.
- Getting out: a dry bank spot within 3 m, else into the 0.8 m deep river water beside the boat (the river is up to 16 m wide, so the bank is often too far). It must never fail.
- `startM` 2884 is NOT proven: measure the arc length in a test against (2683, -1006) and use the measured number. The boat should start moored by the bank (reachable without swimming), not in mid-river, and near a road or town along the stretch if there is one, so the player can find it. Write down why you chose the spot.
- Add the `--boat=river` flag (standing on the bank beside the boat), `--boat=riverrow` (seated in it) and their F1 buttons: `rotland/src/app/test_flags/{boat,boat_tests,apply}.rs` and `rotland/src/dev_panel/boat_spots.rs` are in your Files. Take and LOOK at a picture of each: the hull sits on the water, not above or under it.
- Tests of rotland code go in `rotland`, not in `game/tests/all`. The config struct is read once at load, not every frame. Finding the nearest river point must be cheap (no search of the whole network every frame).

## Goal
One free rowing boat floats on the `mire_creek` river (the stretch that starts at (2683, -1006) and is 4074 m long, `docs/RIVER_BOATS.md`). It floats at the local river surface, rows and turns with the R49 rowing controls, stops at the banks (where the water is too shallow or outside the river) and at the two ends of the stretch. The player gets in and out with E as for the lake boats. Rivers are NOT linked to the lake (nearest 1190 m), so this boat never leaves its stretch.

## Do
1. `data/river_boat.json` (new): `riverName` "mire_creek" (index 2 in `data/rivers.json`), `startM` 2884 (arc length from the river's first point where the stretch starts; check it against the probe: the stretch starts at (2683,-1006)), `lengthM` 4074, `spawnNearStartM` 20 (the boat starts 20 m into the stretch), `minDepthM` 0.3 (`RIVER_BOATS.md` rule), `minWidthM` 4.0, `draftM` 0.18 (`data/lake.json` `boatDraft`: NOT copied; read it there), `hullHalfWidthM` 0.7 and `hullHalfLengthM` 2.0 (read from `data/boats.json`). Each key has `_why` (new: DECISIONS 2026-11-30 or the source). Nothing else.
2. `game_player/src/boats/river_motion.rs` (new): `pub fn river_step(boat: &mut Boat, controls: BoatControls, dt: f32, water: &dyn Fn(Vec2) -> Option<f32>, in_stretch: &dyn Fn(Vec2) -> bool, cfg: &BoatConfig) -> StepEvent`. `water(p)` gives the surface height (None = not in the river), `in_stretch(p)` the stretch test. The move is the rowing move of `game_player/src/boats/motion.rs` (same speed, turn and per-axis block rule, read it and reuse its helpers where they fit; do NOT change `motion.rs`). A point is blocked when `water(p)` is None, or the depth under the hull (surface minus ground) is below `minDepthM` at the centre or either hull side, or it is not `in_stretch`. Add `StepEvent::BlockedBank` only if the enum is in a file you own; otherwise return `BlockedShore` (say so in Worker notes). Depth needs the ground height: pass it inside `water`: `water(p)` returns `Some(surface)` only where the hull fits, and the caller builds it from `RiverNetwork::water_at` and `height` (see step 3).
3. `rotland/src/boat_river.rs` (new): `pub fn river_boat_spot(river: &River, cfg) -> Boat` (id `"river"`, at the start point, yaw along the river's tangent at `startM + spawnNearStartM`, speed 0); `pub fn river_water(net: &RiverNetwork, height: &dyn Fn(f32, f32) -> f32, cfg) -> impl Fn(Vec2) -> Option<f32>` (surface from `net.water_at`, rejected when the depth at the centre or the hull sides is below `minDepthM`); `pub fn in_stretch(river: &River, cfg, p: Vec2) -> bool` (nearest polyline point, its arc length within `[startM, startM + lengthM]`, distance to the centre line at most half the width + 1 m). Float height: `surface - draftM`. Pure helpers are tested. `river_step` is called from `BoatWorld` with the river water function.
4. `rotland/src/boat_world.rs`: the river boat is one more entry, moved by `river_step` (not by the lake `step`). It is drawn with the rowing model (`rowing_boat`, same path as the lake boats; the draw height is `float_y` from the river surface). Its rider uses the R49 rowing controls (`rower_controls`), no motor.
5. `rotland/src/boat_save.rs`: the river boat is saved with the lake boats (the record `id` "river"); a missing record gives `river_boat_spot`. Old saves load.
6. `rotland/src/app/start_world.rs`: pass the river's `River` (from `gen.rivers().rivers()[2]`, found by name `mire_creek` in `RiversData`) into `BoatWorld::new` or a new `BoatWorld::add_river_boat` (one call, in the same place as the lake boats). No other change.
7. E (get in and out) for the river boat: `boat_ride::nearest_in_reach` already takes the boat list: check the river boat is in reach and that `get_out_spot` is replaced by the river rule: the exit spot is on the nearest bank (the first point 3 m out from the boat on either side that is outside the water). Write the rule as a pure function in `boat_river.rs` and test it.

## Tests (names contain `river_boat`; file `game/tests/all/river_boat_tests.rs`, lead adds `mod river_boat_tests;`)
- Config: `data/river_boat.json` parses; `lengthM` is at least 150 m and `startM + lengthM` is within the river's length (measured from the real river: `RiverNetwork` built from `RiversData::load()` with seed 42 and `paths::repo_path("data")` as in `docs/RIVER_BOATS.md`).
- The spawn is in water: `water(spawn)` is Some and the depth is at least `minDepthM` at the centre and both hull sides.
- Float: the boat's y is the surface minus `draftM`.
- Rowing forward keeps the boat in the stretch for 60 s at cruise speed (or stops at the stretch end): the boat never leaves `in_stretch`.
- Bank stop: rowing at a bank (a point where `water` is None) stops the boat (speed 0), no NaN.
- End stop: rowing at the end of the stretch stops the boat at the end (`in_stretch` false beyond the end).
- Exit: `exit spot` is on land (not in the water) within 3 m of the boat.
- Old saves: a save with no river record gives `river_boat_spot`.
- The river boat is not in the lake's boat list (no duplicate with the lake boats).

## Numbers
All in `data/river_boat.json`. Speeds and turn rates are the rowing ones from `data/boats.json` (no new speed). Rust numbers: `// data: river_boat.json <key>` or `// data: boats.json <key>`.

## Done when
- `tools/gate.sh --task tasks/R50-08-river-boat.md` ends `GATE: PASS`.
- Game run: `ROTLAND_REPO=$PWD flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r50-saves --boat=river --shot=/tmp/r50-pics/08_river.png` (add the `river` flag: a pose on the river spot, the same kind as `rowing`, in `test_flags/boat.rs` is NOT in your Files list: write the flag wiring in Worker notes for the lead, and take the picture with a short teleport only if a `--boat=` flag exists; otherwise skip the picture and say so). LOOK at the picture if it exists.
- Worker notes: the stretch start point and end point in world coordinates (print them in a test, then remove the print), the `StepEvent` used for banks, and the flag wiring the lead must add.

## Worker notes
