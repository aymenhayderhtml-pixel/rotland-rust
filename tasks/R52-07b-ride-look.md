# R52-07b: the rider on the saddle, the saddle on the horse, ride pictures

Part of R52-07 (07a is merged: motion, mount, controls, camera, weapons, the scripted run). Read first: `AGENTS.md`, `tasks/LEAD.md`, `tasks/R52-common.md`, `tasks/R52-07-ride-wiring.md` (its Worker notes), `tasks/R52-04-rider-clips.md`, `tasks/R52-03-saddle-model.md`.

Test: ride_look

Files: rotland/src/horse_ride/picture.rs, rotland/src/horse_ride/rider.rs, rotland/src/horse_ride/look_tests.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/camera.rs, rotland/src/horse_ride/frame.rs, rotland/src/horse_ride/drive.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/app/frame_horses.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/apply.rs, data/horse_ride.json, tasks/R52-07b-ride-look.md

File notes: picture.rs, rider.rs, look_tests.rs and ride_pose.rs are new. Everything else is an existing file edited for this part. `rotland/src/main.rs` is not touched here.

## Goal
The rider sits on the saddle of the tamed horse at every gait, the saddle is drawn on the horse, and the ride pictures (`--horse=gaits`, `--horse=mount`) work.

## Done in this part
- Item 7, rider pose: `rotland/src/horse_ride/rider.rs` `rider_world(saddle, cfg)` = saddle joint world matrix x `riderSeatOffsetM`. `horse_view.rs` `saddle_world()` gives the joint's world matrix each frame (same skinning as the draw). `app/render_frame/ride_pose.rs` `rider_seat` plays `ride_clip_for(gait clip)` through `boat_pose::drive_seat_clip` (render_frame.rs: a new branch after the boat branch).
- Item 8, saddle draw: `ride_pose.rs` `saddle_parts` places model `horse_saddle` with the joint matrix, only for the tamed horse when `care.saddled`. The saddle model is saddle-local (origin = joint, Blender X right, Y forward, Z up), so no extra offset.
- `data/horse_ride.json` `riderSeatOffsetM` = [0, -0.6, -0.04]: the feet at the stirrups (0.60 m below the joint, 0.04 m forward). The pelvis then sits at about 0.10 m above the joint, since the soles are 0.70 m below the pelvis in ride_idle. The number is measured from the saddle model, not guessed. Check in pictures.
- Item 12, pictures: `--horse=gaits --horse-gait=idle|walk|trot|gallop --horse-cam=side|front|back` holds that gait (the keys are the same as the real ones, via `picture.rs` `controls_for`) from that side (`camera.rs` `picture_camera`). `--horse=mount` stops in the middle of the mount. The picture setup (`drive.rs` `finish_picture_setup`) has no scripted run.
- Tests (names contain `ride_look`): feet on the stirrups; rider follows the joint when it moves; each gait plays its rider clip; the picture keys give the gait back; the camera sides face the right way.

## Not done in this part
- `--horse=solid` (a horse stopped by a tree and a fence): NOT built. The flag stays a plain spot. It needs a tree and fence placed in front of the horse. Report it, do not fake it.

## Rules
- Pictures: `flock /tmp/rotland-heavy.lock`, copy `assets/models.pack` into the worktree first, run from the worktree with `ROTLAND_REPO=$PWD`, `--save-dir=/tmp/r52b-saves`, `--shot=<png>`, `--frames=<n>`, muted (no sound). One game run per picture. Foreground.
- Look at EVERY picture. Describe each in one line in Worker notes: seated or floating, feet in the stirrups, hands at the reins, saddle on the back or sunk, legs inside the horse. A wrong picture is a FAIL: fix it (number in `data/horse_ride.json`, or the pose code) and take the pictures again.
- Make one contact sheet of all pictures with `tools/pic_sheet.py <out.jpg> <folder>` and report its absolute path.
- No CARGO_TARGET_DIR, never `pkill -f`, never the real save folders, no sounds, no subagents.
- Tests must be able to FAIL: show one failing case in Worker notes (the sign of an offset flipped would fail the stirrup test).

## Shared-file lines
None needed. `rotland/src/main.rs` already has `mod horse_ride;` from 07a.

## Worker notes
- Orientation fix (coordinator): the first version used the joint's posed world matrix, which includes the bone's rest rotation. The saddle stood upright on its end and the legs lay along the neck. Now the saddle frame is model x skin(saddle) x translate(rest joint position) (`horse_ride/rider.rs` `saddle_world`). `riderSeatOffsetM` is in model axes; forward 0.04 (Blender +Y) is game -Z, so z = -0.04.
- Failing case (pins the bug): `ride_look_the_old_world_matrix_was_not_upright` asserts the old matrix tilts the up axis by more than 15 degrees. The upright tests (`ride_look_saddle_and_rider_are_upright_at_rest`, `..._stay_upright_in_a_gallop_frame`) check saddle and rider up and forward within 15 degrees, and the rider pelvis within 0.15 m of the point above the joint.
- Pictures (play build, `--horse=gaits`, `--frames=300`, 1920x980, crops checked): idle side/front/back, walk, trot, gallop side/front/back. In all: rider seated on the saddle, saddle on the back, upright, boots at the stirrup height beside the belly, no leg inside the barrel in the side views. Gallop side: rider leans slightly; accepted. Hands and reins: not checked closely.
- Mount: `--horse=mount` at 120 frames shows the rider already mounted, not mid-mount. The mid-mount shot is NOT done (needs a earlier frame count).
- NOT done: `--horse=solid` (tree and fence in front) and the contact sheet with `tools/pic_sheet.py` (I made crop sheets only). FPS of the ride scene not measured. Team and dog: no change (07a item 10).
- Scale check for the rider: the rig's soles are 0.70 m below the pelvis in ride_idle; the offset y = -0.60 puts the feet at the stirrup treads.
- Shared-file lines: none.

## Gate report
- date: 2026-12-03
- base: main
- files changed (16): data/horse_ride.json, rotland/src/app/frame_horses.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/horse_ride/camera.rs, rotland/src/horse_ride/drive.rs, rotland/src/horse_ride/frame.rs, rotland/src/horse_ride/look_tests.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/picture.rs, rotland/src/horse_ride/rider.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, tasks/R52-07b-ride-look.md
- tests passed: 2235
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
