# R50-04: test flags for the island and the motor boat

Wave 1. Read first: `tasks/R50-common.md` (LEAD FIXES). Style: `tasks/R49-01-boat-flags.md` and the existing `test_flags/boat.rs`.

Test: boat

Files: rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/boat_tests.rs, rotland/src/app/test_flags/motor_flags.rs, rotland/src/app/test_flags/motor_flags_tests.rs, rotland/src/dev_panel/boat_spots.rs, tasks/R50-04-flags-poses.md

## Goal
Every helper can stand in the right place for pictures from wave 2 on. Player positions only: this task compiles WITHOUT the R50-01 and R50-02 types. R50-06b adds the seating, fuel and trip.

## Do
1. `boat.rs`: add `MotorWreck`, `Motor`, `MotorOut`, `Island`, `Wreck`, `MotorTrip` to `BoatFlag` (parse `motorwreck|motor|motorout|island|wreck|motortrip`, and `key`). The six old flags do not change. Update the warning text and every `match` (`apply.rs`, `mod.rs`, `boat_spots.rs`).
2. `motor_flags.rs`: pure poses computed only from `LakeLayout`'s existing functions (`center`, `shore_distance`, `ground_height`, `docks`). The island is at `lake.center + (90, -40)`: copy that offset as ONE tagged const for now (`// data: lake.json island.islandOffsetM`; R50-06b replaces it with `lake.island`). Find its waterline by marching outward from that point until `shore_distance < 0` (pure helper, tested with a fake distance closure). If the point is not land (the island is not merged yet) use the dock pose and log a warning.
   - `motorwreck`: on the beach 4 m inland from the waterline on the side facing dock 0, looking along the waterline at the wreck spot. The wreck spot (shared with R50-06a) is the waterline point toward dock 0, 1.5 m inland.
   - `motor`, `motorout`, `motortrip`: beside the float spot, for now the same standing pose as `motorwreck`, looking at the water. Float spot (shared with R50-06a) = 6 m out from that waterline point.
   - `island`: 14 m from the island centre on the dock 0 side, looking at the centre (the cabin will stand there).
   - `wreck`: on the island beach on the side AWAY from dock 0, 2 m inland, looking out at the fishing wreck (R50-05 puts it about 9 m out there).
3. `boat_spots.rs`: one F1 button per new flag except `motortrip`, in the lake row or a new row below it, using the same poses.

## Tests (names contain `boat`)
- All 12 names round-trip, an unknown name is None, and the warning text lists all of them.
- The marching helper finds a circle's edge (fake closure) in 8 directions within 0.1 m, and reports "no island" when the start is water.
- Each pose with a fake island: it is on land, at the stated distance, and the yaw faces its target (dot > 0.99, forward = (-sin yaw, -cos yaw)).
- The F1 row has the five new spots.

## Numbers
Picture distances are named consts: `// new: DECISIONS 2026-11-30 (R50-04 picture spot)`.

## Done when
`tools/gate.sh --task tasks/R50-04-flags-poses.md` ends `GATE: PASS`. Worker notes: the function names R50-06b will change.

## Worker notes
