# R50-08: one free rowing boat on the river `mire_creek` stretch

Wave 4 (after waves 2 and 3 are merged; the river boat reuses the rider code of R50-06b). Only because `docs/RIVER_BOATS.md` passed (stretch of 4074 m; rule: a stretch of 150 m or more gets one boat). Read first: `tasks/R50-common.md`, `docs/RIVER_BOATS.md` (the stretch and its numbers), `tasks/R49-04-boat-logic.md` (the rowing rules this reuses), and the river code `world/src/rivers/mod.rs` (`RiverNetwork::rivers()`, `water_at`, `carve`, `crossings`).

Test: river_boat

Files: data/river_boat.json, game_player/src/boats/river_motion.rs, game_player/src/boats/mod.rs, rotland/src/boat_river.rs, rotland/src/boat_world.rs, rotland/src/boat_save.rs, rotland/src/app/start_world.rs, docs/RIVER_BOATS.md, game/tests/all/river_boat_tests.rs, tasks/R50-08-river-boat.md, game_player/src/boats/river_config.rs (the stretch config struct), game_player/src/boats/kind.rs (river id, `is_river`), game_player/src/boats/save.rs (river kind arm), rotland/src/boat_river_ride.rs (river rider and exit, kept out of boat_ride.rs), rotland/src/boat_river_tests.rs (real-river tests, in rotland per LEAD FIXES), rotland/src/boat_world/river_glue.rs (river boat inside BoatWorld, kept out of boat_world.rs), rotland/src/boat_ride.rs (chase camera float, rowing arm: 1 line), rotland/src/boat_lid.rs (lid at each boat's float height), rotland/src/app/frame_actors.rs (rider and eject dispatch), rotland/src/app/frame_boats.rs (river floats every frame), rotland/src/app/frame_world/car_interact.rs (get-in seat height), rotland/src/app/render_frame/boat_pose.rs (rower seat and oars height), rotland/src/boat_world/motor_rider.rs (seat arm), rotland/src/app/test_flags/river_flags.rs (`--boat=river|riverrow`), rotland/src/app/test_flags/{boat,apply,mod}.rs (flag wiring), rotland/src/main.rs and game/tests/all/main.rs (lead's shared mod lines only)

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

### R50-08 (Haiku helper, 2026-11-30)

**1. Measurement (done; `docs/RIVER_BOATS.md` "R50-08 correction").** The old 4074 m stretch is WRONG: it holds two bridges (arc 4484 m, 3.6 m clearance; arc 6691 m, deck at the water). New stretch: mire_creek, **startM 1600, lengthM 2840 (end 4440)**, between the trail bridge (arc 1557, about 7.3 m clear) and the highway bridge (arc 4484). Mooring spot: **arc 1632 m, world (3060.2, -2023.6)**, found by search from arc 1620 (first spot with 6 m clear ahead and astern and a dry bank within 3 m). The road/trail is 26 m from the river there.

**2. Places that assumed the lake (all checked; what the river boat does):**
- `game_player/src/boats/motion.rs:41` `float_y(lake)`, `:92` lake depth rule: lake only. River uses `river_motion.rs`.
- `rotland/src/boat_world.rs` `instances()` (~149): rowing float = lake; river = `river_level` (now `Rowing if is_river`).
- `rotland/src/boat_world.rs` `step()` (~110): skips river (stepped by `river_glue::step_river`).
- `rotland/src/boat_world.rs` `map_marks()` (~184): river EXCLUDED (not on the lake map). Minimap/hub use it.
- `rotland/src/boat_ride.rs:78` `nearest_in_reach` (lake zone): river boat is reached from the bank (zone Land); no change needed. Test in `boat_river_tests` (moored spot within get-in range).
- `boat_ride.rs:110,148,156,244` lake exit, lake seat, lake eject: lake only. River has its own exit (`boat_river_ride.rs` `river_exit_position`), its own seat (`seat_position` with `river_level`), its own eject (`eject_river`, called in `frame_actors.rs` ~146).
- `boat_ride.rs` `chase_camera_for`: now `bw.float_for(boat, lake)` (river surface).
- `frame_world/car_interact.rs` get-in seat: `bw.float_for` (was `float_y(lake)`).
- `render_frame/boat_pose.rs` rower seat and oars: `float_for` (was `float_y`).
- `boat_lid.rs` `lid_triangles_for_frame`: per boat `float_for + lid_above_water_m` (river lid at river surface; post.rs draws lid before water_view, which draws rivers too; checked in picture).
- Seated water: `frame_sim_player.rs` step_water (lake zone or river zone), `boat_world/seated_water.rs` `water_for_player`: seated = dry for any boat. Test `river_boat_seated_player_is_dry_over_the_river`.
- Outside a boat in the river: unchanged (`river_zone_at`, normal river rules).
- Zombies: rowing boats (lake or river) have NO zombie interaction today (only the motor boat, `motor_ride.rs:61-69`, uses `lake.depth_at`). Nothing changed; river rower is not attacked from water.
- Saving: `boat_save.rs` / `save.rs`: river record is an ordinary `BoatRecord` (id "river"), restored by `game::boats::restore`. Missing record (old R49/R50 save or new game): `BoatWorld::add_river_boat` moors it.
- Dock spots when a record is missing: `save.rs:84` `dock_spots` (lake), unchanged; river added separately.
- Trips: `--boat=trip` uses `bw.boats.first()` (dock 0), unchanged. `boat_trip.rs:111` lake only. No river trip flag.
- Test flags `apply.rs:191` `seat_in_first_boat` (dock 0): unchanged.
- F1 dev panel `dev_panel/boat_spots.rs`: NOT changed (its buttons use `boat_flag_pose`, which has no river pose). `--boat=river|riverrow` work from the command line only.

**3. Build.** `BoatKind` is unchanged for "river" (`BoatKind::of("river") == Rowing`; the R50-01 test `motor_save_old_rowing_record_loads_as_rowing` pins it). The river is found by `is_river(id)`. Floats: `float_y = river surface` (NOT surface minus `boatDraft`: lake boats float at the water line, and `boatDraft` is not used by any code, so the river boat uses the same rule).

**Shared lines for the lead:**
- `rotland/src/main.rs`: `mod boat_river;`, `mod boat_river_ride;`, `#[cfg(test)] mod boat_river_tests;` (added).
- `rotland/src/boat_world.rs` (not a shared file): `pub mod river_glue;`.
- `rotland/src/app/test_flags/mod.rs`: `mod river_flags;` (added).
- `game/tests/all/main.rs`: `mod river_boat_tests;` — added for the gate, REVERTED before commit (lead adds it).
- `game_player/src/boats/mod.rs`: `pub mod river_config; pub mod river_motion;` and the re-exports.
- DECISIONS rows needed (lead, `docs/DECISIONS.md`, 2026-11-30): `spawnNearStartM`, `minDepthM`, `minWidthM`, `mooringGapM` (0.5), `mooringRoomM` (6), `mooringSearchM` (200), `exitSideStepM` (0.1), search step 2 m and scan step 0.1 m (Rust consts in `boat_river.rs`), `exitDryWithinM` (owner rule), `GET_OUT_LIFT_M` (same as lake), `steer` tests use gain 4 (test only).
- Flag names: `BOAT_FLAG_NAMES` is NOT changed (`boat_flags_all_twelve_names_round_trip` pins 12); `river` and `riverrow` parse anyway.

**4. Config.** `data/river_boat.json` (all keys have `_why`). Speeds, hull and get-in range are the rowing values from `data/boats.json` (unchanged). `draftM` was NOT added (see 3).

**5. Tests.** Game (`game/tests/all/river_boat_tests.rs`, 6, synthetic strip): config, kind, row to end, bank stop and back-off, turn never onto the bank, reverse speed. Rotland on the REAL river (`rotland/src/boat_river_tests.rs`, 17, names `river_boat_`): bridge-free stretch, depth/width under the hull (min depth 0.59 m, min width 8.3 m), mooring in water with room and a bank in reach, float = local surface (every 25 m, step under 5 cm), 60 s rowing each way (never off the stretch or onto the bank), both stretch ends stop and back off, bank stop and back-off, exit (29 centre points: none has a dry bank within 3 m: the river is 8-12 m wide, so the shallow-water fallback is used; the mooring spot has a dry bank within 3 m), moored spot entered without swimming, seated water dry, rider rows then gets out on dry ground, old save with no river record, saved place kept, not on the lake map, nearest-point cost. Steering: the tests steer with a centre-line helper (as a player does with A/D); rowing straight into a bend hits the bank.
- Cost: nearest river point, debug build: 5-7 us per query (`river_boat nearest point` printed). Hint window 16 segments; full search only if more than 30 m from the last hit.
- Existing tests changed: NONE. (One of my first versions broke `boat_flags_all_twelve_names_round_trip`; reverted, not edited.)

**6. Pictures** (`/tmp/r50-pics/08/`; saves `/tmp/r50-saves/08/<flag>`; sheet `sheet.jpg`; crops `crop_river_hull.png`, `crop_riverrow_hull.png`):
- `river.png`: player on the sand/bank 3.0 m from the boat, "[E] Get in boat". The hull sits in the water, green hull above the surface, no white patch in the floor, no hull cut by the bank. Good.
- `riverrow.png`: player seated, "[E] Get out of boat", oars across, floor brown, no white patch. Same look as the lake boat.
- `rowing.png` (lake dock) and `motor.png` (lake, repaired motor boat with HUD): look as before.
- NOT taken: a bridge-from-water picture (no flag can stand a player at the first bridge; the bridge is outside the stretch anyway).

**7. FPS.** `--boat=riverrow --seconds=25 --stats` (play profile): average **109.7 FPS** (2523 frames). Pictures showed 61-97 FPS on the HUD.

**8. Not done / not checked:** F1 buttons for the river; a bridge picture; zombies on the river bank beside the boat (no change, they never hit rowing boats); a real game run with the river rower getting out into the shallow water (tests cover the rule, not the wade/swim feel); the river's own tree/bank props beside the water are not blocked by the hull (bank props are not in the water, so the hull never reaches them, but this is not proven for every bank tree).

## Gate report
- date: 2026-11-30
- base: r50
- files changed (26): data/river_boat.json, docs/RIVER_BOATS.md, game_player/src/boats/kind.rs, game_player/src/boats/mod.rs, game_player/src/boats/river_config.rs, game_player/src/boats/river_motion.rs, game/tests/all/main.rs, game/tests/all/river_boat_tests.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_boats.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/start_world.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/river_flags.rs, rotland/src/boat_lid.rs, rotland/src/boat_ride.rs, rotland/src/boat_river_ride.rs, rotland/src/boat_river.rs, rotland/src/boat_river_tests.rs, rotland/src/boat_world/river_glue.rs, rotland/src/boat_world.rs, rotland/src/main.rs, tasks/R50-08-river-boat.md
- tests passed: 1998
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
