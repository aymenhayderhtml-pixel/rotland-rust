# R50-06b: riding the motor boat (drive, pose, noise, damage, HUD, motortrip)

Wave 3 (after R50-06a is merged). If the helper fails on size, split it into 06b1 (steps 1-5: ride, noise, damage, E key, seat point) and 06b2 (steps 0, 6-8: flags, F1, pose, HUD, trip), run one after the other. Read first: `tasks/R50-common.md`, `tasks/R50-01-motor-rules.md` (the rules you call), `tasks/R50-06a-motor-world.md` (`BoatWorld.motor`, `boat_repair.rs`). Then `rotland/src/boat_ride.rs` (357 lines: over the 300-line rule; do not grow it, put new code in new files).

Test: motor_ride

Files: rotland/src/boat_motor_ride.rs, rotland/src/boat_motor_noise.rs, rotland/src/boat_ride.rs, rotland/src/boat_trip.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_sim.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/test_flags/boat.rs, rotland/src/dev_panel/boat_spots.rs, rotland_ui/src/hud/boat_motor.rs, rotland_ui/src/hud/mod.rs, rotland_ui/src/hud/manager.rs, game/tests/all/motor_ride_tests.rs, tasks/R50-06b-motor-ride.md

## SPLIT (lead, 2026-11-30): two helpers, one after the other
- **06b1 (first): everything needed to drive.** Float height, getting in and out (switch removed), motor rules once per fixed step, paddling, fuel, bumps, zombie damage, engine noise (with the function shared with cars), chase camera, seat point, the `boat_motor` clip for the rider and no oars, weapon rules, saving while seated, the `motor` and `motorout` flags, and the hearing, damage, float and fuel tests. Also move the `motorwreck` picture pose 3 m sideways along the beach, so that the player doesn't hide the wreck (keep its tests equally strict).
- **06b2 (after 06b1 and R50-10 are merged): what the player sees, plus the trip.** The fuel and health HUD, the out-of-fuel and broken-engine notices, `motortrip` plus its run log, the remaining F1 buttons, and a full picture check with the new pose (including the old `rowing` and `trip`).
Each helper does only its own part; where a step below covers both, do only your half. 06b1 does not edit `rotland_ui/`, `boat_trip.rs` or `dev_panel/`.

## LEAD FIXES (these win over everything below)
- **Float height (lead, 2026-11-30):** the rowing boat's model origin is ON its waterline, but `motor_boat`'s is the bottom of its bounding box, 0.32 m lower (R50-03: export shift z +0.320). `BoatWorld::instances` (R50-06a) draws both at `float_y`, so the repaired motor boat sits 0.32 m too high. Add `modelOriginBelowWaterlineM` 0.32 to `data/motor_boat.json` and draw the repaired motor boat at `float_y - 0.32`. The wreck on the beach keeps standing on the ground. Add a test, and prove it with a side picture next to a rowing boat: the same hull waterline.
- `seatOffsetM` is measured from `float_y`, not from the model's origin: the seat top is 0.62 - 0.32 = 0.30 m above it and the hips are 0.45 m above the seat point, so y = -0.15 (the same as the rowing boat). z comes from R50-10's Worker notes if that is merged, otherwise -0.23.
- Getting in is switched off by `MOTOR_GET_IN_ENABLED` in `rotland/src/boat_ride.rs` (R50-06a). Remove that switch completely; don't just set it to true. R50-06a uses E for a wreck, T to repair and F to refuel: keep those keys.
- Follow LEAD FIXES. The motor boat is in `BoatWorld.boats`. Getting in works the same as for the rowing boats; repair and refuel are already done by R50-06a. The pose is the `boat_motor` clip (`humanoid::boat_anim::BOAT_MOTOR_CLIP`, R50-09), NOT `car_sit_drive`. No oars on the motor boat. The seat point goes in `data/motor_boat.json` (`seatOffsetM`), plus `chaseCamDistanceM` 6.0 and `chaseCamHeightM` 2.6. You own that file in this wave.
- Motor rules run once per fixed step, only while the player is seated. Nobody aboard = engine off, no noise and no fuel use; the boat stays where it is.
- Only living zombies that can reach the hull do damage (the same reach rule as R49's wade rule, not just the distance).
- Weapons in the boat follow the rowing rules (pistol and one-handed melee). Aiming cuts the throttle to idle; the engine keeps running.
- Replace R50-04's copied island offset with `lake.island`. `motor` = repaired, 20 l, seated at the float spot. `motorout` = repaired, 0 l, seated. `motortrip` goes from the float spot to dock 0, gets out and logs `boat trip: out`.
- Hearing tests through `game::zombie::hears` go in `game/tests/all/motor_ride_tests.rs` using the library functions (`motor_noise`; for the car, the real `Cars`/`Car` noise events). Tests of rotland code (the push into the zombie noise list, trip, pose, HUD) go in `rotland`. Make the push of noise into that list one small shared function that cars and boats BOTH call, with a test, so the car link is proven too.
- Pictures: `motor`, `motorout`, the `motortrip` log, and the old `rowing` flag and `trip` run (they must still work). Look at each: the hand is on the tiller, the hips are on the seat, the feet are on the floor, the HUD bars are readable.

## Goal
The player gets in the motor boat (repaired and with the engine running or not), drives it with the same keys as rowing (W/S/A/D) at its own speed and turning, sits in a seated pose with a hand on the tiller, sees fuel and health, and gets out. Its engine noise reaches zombies through the same path the car uses. Zombies that reach the boat damage it. Out of fuel or broken: slow paddling, can always get out. `--boat=motortrip` checks the drive headless.

## Do
0. Flags and F1 (R50-04 left these to wave 2): in `test_flags/boat.rs` wire the six new flags to their poses: `motorwreck` -> `motor_wreck_flag_pose` (beside the island wreck), `island` -> `island_flag_pose` (island centre, beach radius from `Island`), `wreck` -> `wreck_flag_pose` (beside a water wreck: the rowing spot of dock 0), `motor` -> `motor_seat_flag_pose` with the motor boat repaired and fuelled, `motorout` -> the same pose with no fuel, `motortrip` -> the trip (step 8). Only with a scratch save dir (R50-04 `save_guard`). In `dev_panel/boat_spots.rs` add one F1 button per new flag, next to the lake row.
1. `boat_motor_ride.rs` (new): the per-frame motor ride, pure-ish, calling R50-01 functions: `pub fn motor_frame(boat: &mut Boat, state: &mut MotorState, controls: BoatControls, dt, lake, cfg) -> MotorFrame` where `MotorFrame { step: MotorStep, noise: Option<(Vec3,f32)>, zombie_hits: f32, bump: f32, out_of_fuel_notice: bool }`. It calls `motor_step`, `motor_noise` (only every `noiseIntervalSec`: keep the timer in this struct), `zombie_damage` (from the zombie positions passed in: a zombie within `zombieWade.grabReachM` 1.5 m of the hull and on walkable ground: count `n` zombies and sum `zombie_damage(dt) * n`), `bump_damage`, `apply_damage`.
   - Rower controls for the motor: `controls.row` from forward/back (+1/-1), `turn` from A/D; do NOT use the row-stop rule (no oars).
2. `boat_motor_noise.rs` (new): `pub fn noise_for_frame(frame: &MotorFrame) -> Option<(Vec3, f32)>` and `pub fn to_zombie_noise(events: &[(Vec3, f32)]) -> Vec<game::zombie::Noise>` (the same conversion as `rotland/src/app/frame_cars.rs:62-63`). The caller pushes into `actors.scream_noises` (the list the cars use; `frame_sim.rs:166`), NOT into the combat list. Note in Worker notes that the zombies read this list one frame later (`frame_sim_zombies.rs:47`).
3. `boat_ride.rs`: the existing dispatch: when the rider is in the motor (`Riding::Boat("motor")`), `frame_rider` calls the motor code instead of the rowing step. Keep the edit to a few lines (the file is over 300 lines already: do not add functions there, only one branch).
4. `app/frame_actors_move.rs`: the E key: first call `boat_repair::motor_interact` (R50-06a). If it returned a repair or fuel action, the bag items are removed by the caller; otherwise the usual get-in/out logic runs. Get in to the motor boat only when `repaired` (a wreck cannot be entered; the prompt says so). Get out: the same `get_out_spot` rule as rowing (`boat_ride::exit_position`). Set `Riding::Boat("motor")`.
5. `app/frame_sim.rs`: one call per frame: after `step_cars`, call the motor frame for the motor boat when it exists, and push the noise into `actors.scream_noises`. Zombie positions come from the zombie list the frame already has.
6. `render_frame/boat_pose.rs`: when the rider is in the motor boat, use the seated pose (`car_sit_drive`, `humanoid/src/car_anim.rs:18` `CAR_SIT_DRIVE_CLIP`) placed at the seat point of the motor boat from R50-03 Worker notes (`seatLocal` values: pass them in as a const in `boat_motor_ride.rs` with `// new: DECISIONS 2026-11-30 (R50-03 export measure)`). Rowing keeps `boat_row`.
7. `rotland_ui/src/hud/boat_motor.rs` (new): while seated in the motor boat, show the fuel and health bars with `VehicleHudInfo` fields (`fuel_litres`, `fuel_fraction`, `health`, `max_health`, `is_empty`, `is_wrecked`) and the existing bar helper in `rotland_ui/src/hud/vehicle.rs`. Export it in `hud/mod.rs` (one line) and mount it in `hud/manager.rs` only for the motor seat. Rowing boats show no bars.
8. `boat_trip.rs`: `--boat=motortrip` (the R50-04 flag): from the island beach, the motor boat drives to dock 0's end (`trip_target` pattern), gets out at the dock, logs `boat trip: out` and exits (same log line style as `trip`). Headless: `ROTLAND_REPO=$PWD flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r50-saves --boat=motortrip --seconds=120`.

## Tests (names contain `motor_ride`; file `game/tests/all/motor_ride_tests.rs`)
- Noise wakes a zombie INSIDE the radius and not OUTSIDE, through the real pure function `game::zombie::hears`: full throttle (radius `noiseRadiusFullM`): zombie at radius minus 1 m is heard, radius plus 1 m is not; idle: the same at `noiseRadiusIdleM`. Name the test with `motor_ride`.
- Car noise: a test that the car's `noise_made` radius (40 m idle, `vehicles.json`) wakes a zombie inside and not outside, through `to_zombie_noise` (the conversion of `frame_cars.rs:62-63`), so the car link has a test. If you cannot build a `Cars` in a test, test `to_zombie_noise` with a car-sized radius and say so in Worker notes.
- Engine off: no noise (no fuel, wreck, broken).
- Damage: a zombie within 1.5 m on land lowers health by `zombieDamagePerSec * dt`; a zombie 4 m away does nothing; at 0 health the engine is broken (paddling, no fuel use) and the boat is not removed.
- Bump: a hard bump at `bumpSpeedMps` or more does `bumpDamage`; a soft bump does nothing.
- Out of fuel: the notice is raised once; the player can still get out (the exit spot function returns a spot).
- Repair path: a seated rider with the engine broken is not ejected.

## Numbers
From `data/motor_boat.json` and `data/boats.json` (`zombieWade.grabReachM`). Rust numbers: `// data:` tags or `// new: DECISIONS 2026-11-30`. The seat point constant: tagged as above.

## Done when
- `tools/gate.sh --task tasks/R50-06b-motor-ride.md` ends `GATE: PASS`.
- Pictures (play build, `--save-dir=/tmp/r50-saves`, into `/tmp/r50-pics/`): `--boat=motor --shot=/tmp/r50-pics/06b_motor.png` (seated, bars visible), `--boat=motorout --shot=/tmp/r50-pics/06b_motorout.png` (no fuel: bar empty), and the `motortrip` run log (`boat trip: out` printed). LOOK at every picture.
- Worker notes: the seat constant used; the noise numbers; whether the car test used `Cars`; the picture paths; any difference from R50-01's `repair_needs` order.

## Worker notes
