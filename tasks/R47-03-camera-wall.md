# R47-03: Third-person camera goes inside the player's head at a wall

Owner play test (2026-11-29): stand with your back close to a wall and the third-person camera is pulled in until it sits inside the player's head. Fix it so the camera never sits inside the body or a wall, and add a picture pose to check it.

Read first: `tasks/R47-common.md`. WAVE 2: start only after `tasks/R47-05-split-frames.md` is merged, because the body draw code is in `rotland/src/app/render_frame.rs`, which 05 splits. Use the file that holds the on-foot body draw after 05 (the path may now be inside `rotland/src/app/render_frame/`).
Lead (after 05 merged): the on-foot body draw stays in `rotland/src/app/render_frame.rs` (roughly lines 336-488); edit that root file.

Test: wall

Files: game/src/camera_rig.rs, game/tests/all/camera_wall_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/metro_flags_r47.rs, rotland/src/app/metro_flags_r47_tests.rs, data/subway.json, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/, tasks/R47-03-camera-wall.md

## What is true today (scout 2026-11-29)
- Rig: `game/src/camera_rig.rs`. Constants at lines 9-31 (`DEFAULT_ZOOM` 4.0 at line 11, `SHOULDER_OFFSET` 0.55, `SHOULDER_RAISE` 0.2, `SPRING_MARGIN` 0.1 at line 31). Field `current_spring_length` (line 43).
- `CameraRig::camera(&self, player_position, physics) -> Camera` (about lines 159-190). The pivot is eye height plus the shoulder offset. The spring pull is at about lines 170-178:
  `physics.raycast(pivot, back_dir, self.current_spring_length)`, then `pulled = (hit.distance - SPRING_MARGIN).max(0.0)`, `actual_len = actual_len.min(pulled)`.
  There is NO lower limit. A wall 0.5 m behind the pivot puts the camera 0.4 m behind the pivot, i.e. inside the head. That is the bug.
- Nothing else limits it. The player is not in physics: `physics/src/mover.rs` has no collider handle, so the raycast never hits the player's own body.
- Caller: `rotland/src/app/frame_actors_move.rs` `update_camera_and_aim` (about line 249) calls `rig.camera(&actors.player, &world.physics)` (about line 270). The aim/first-person paths also call `camera(...)` (`camera_with_kick`).
- On-foot body draw: `rotland/src/app/render_frame.rs`, the `else if let (Some(pv), Some(pose)) = (actors.player_visual.as_mut(), player_pose)` branch (about line 360 before 05), which pushes the body into `main` and `shadow`. The car branch above it is separate.
- Pose code: `rotland/src/app/metro_flags.rs` (`MetroSpot` enum about lines 55-100, parse arms about lines 170-220, dispatch in `metro_pose` about line 393). `MetroPose { pos, yaw, top, y }` at about line 236. `yaw_facing(dir)` at about line 244.
- Hall pose to copy: `rotland/src/app/metro_flags_r46a.rs` `hall_pose` (about lines 71-84). `far_wall_z` is `hall_centre_m[1] + hall_m[1] * 0.5` (about line 74) = the far hall wall, solid between the two kiosk shafts (x = 0 is solid, the shafts are at x -10..-6 and 6..10). The existing hall pose faces that wall; the new one faces away from it.
- Flag numbers live in `data/subway.json` `flagPoses` (read through the R46b struct; see `rotland/src/app/metro_flags_r46b.rs` for how `flag_poses` is read).

## Decision (Claude, 2026-11-29; row added to `docs/DECISIONS.md`)
Keep the camera outside the wall: the pull-in stays (no clipping through walls). When the wall pulls the camera closer than `CAMERA_BODY_HIDE_M` = 1.0 m from the pivot, the on-foot player BODY is not drawn (the camera is then at the head, where the body would fill the view). Nothing else changes: no new camera offset, no fade, no over-the-shoulder switch. Simplest fix, one file, no new geometry. The owner may ask for a fade later.

## Do
1. `game/src/camera_rig.rs`:
   - Add `pub const CAMERA_BODY_HIDE_M: f32 = 1.0; // new: DECISIONS 2026-11-29 (camera behind a wall: body hidden under this pull, see R47-03)`.
   - Add a pure function `pub fn pulled_spring_length(full: f32, wall_distance: Option<f32>) -> f32`: `None` -> `full`; `Some(d)` -> `(d - SPRING_MARGIN).max(0.0).min(full)`. Use it inside `camera()` (same result as now).
   - Add `pub fn body_hidden(spring_length: f32) -> bool { spring_length < CAMERA_BODY_HIDE_M }`.
   - Add a method `pub fn spring_length_at(&self, player_position: &Vec3, physics: &PhysicsWorld) -> f32` that does the same raycast as `camera()` and returns the pulled length (`camera()` may call it; keep `camera()` behaviour identical).
   - Keep the file under about 300 lines (it is 227 now).
2. `render_frame.rs` (or the file that holds the on-foot body draw after 05): when `!pose.first_person` and the body is not in the car branch, skip ONLY the `main.push` of the on-foot body (keep `shadow.push`: the shadow stays on the ground) if `camera_rig.body_hidden(camera_rig.spring_length_at(&actors.player, &world.physics))` is true. Only the draw is skipped: the animation still runs. Do not touch the car branch.
3. The wall pose `--metro=wallback` (new variant `WallBack` in `MetroSpot`, parse arm `"wallback"`, dispatch arm in `metro_pose`):
   - NEW `rotland/src/app/metro_flags_r47.rs`: `pub(super) fn wallback_pose(st: &SubwayStation) -> MetroPose`. Stand in the centre station's hall at `x = hall_centre_m[0]`, z = `far_wall_z - wallBackFromWallM` (station frame), with `y = Some(hall_floor_y)`. Face the stair edge (decrease z): `yaw = yaw_facing(st.to_world(stair_point) - pos)` where `stair_point` = `(hall_centre_m[0], stair_edge_z)` (same as `hall_pose`). The wall is then 0.6 m behind the player. Use `top: None`.
   - Copy the `r46a_pose` dispatch pattern (`metro_flags_r46a.rs` line 47) or add the arm to `metro_pose` directly; pick the simpler one.
   - `data/subway.json` `flagPoses`: add `wallBackFromWallM` = 0.6 with a `_why` line ("Claude default 2026-11-29 (R47-03): the wallback picture stands this far in front of the far hall wall, camera pulled by that wall"). Read it through the same struct that `hall_turnstile_m` uses.
   - `rotland/src/app/metro_flags_r47_tests.rs`: (a) parse `"wallback"` gives `WallBack`; (b) the pose is 0.6 m (+/- 0.01) from the far hall wall line, inside the hall footprint, and its yaw faces the stair edge within 5 degrees.
4. `game/tests/all/camera_wall_tests.rs` (NEW): tests for `pulled_spring_length` and `body_hidden`:
   - no wall: returns `full` (4.0).
   - wall at 3.0 m: returns 2.9 (margin 0.1).
   - wall at 0.3 m: returns 0.2.
   - wall at 0.05 m: returns 0.0 (never negative).
   - wall beyond `full` (6.0 m with full 4.0): returns 4.0.
   - `body_hidden(0.9)` true, `body_hidden(1.0)` false, `body_hidden(4.0)` false.

## Do NOT
- Do not change `SPRING_MARGIN`, `DEFAULT_ZOOM`, the shoulder numbers or the first-person path.
- Do not touch `frame_actors.rs` `camera_follow` (a separate 4 m follow used by old tests).
- Do not add a camera offset or a fade.

## Picture check (after the gate)
- `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r47-saves --metro=wallback --shot=/tmp/r47-pics/03-wallback.png` (models.pack copied, `cargo build --profile play` first).
- Pass: the wall is close behind the camera (no wall-clipping, no head in the view), the player body is NOT drawn, the hall and the stair edge are in view. Stats: `underground` true, `playerOnFloor` true.
- Also take `--metro=core` once to check the street camera still shows the body (nothing changed there).
- Look at both pictures before you report.

## Done when
Gate prints `GATE: PASS`. `## Worker notes` lists: files changed; the shared lines the lead must add (`game/tests/all/main.rs`: `mod camera_wall_tests;`; `rotland/src/app/mod.rs`: `mod metro_flags_r47;` and `mod metro_flags_r47_tests;`); the DECISIONS row text (already in `docs/DECISIONS.md`); both picture paths; the file you put the body skip in.

## Worker notes

## Gate report
- date: 2026-11-29
- base: main
- files changed (9): data/subway.json, game/src/camera_rig.rs, game/tests/all/camera_wall_tests.rs, game/tests/all/main.rs, rotland/src/app/metro_flags_r47.rs, rotland/src/app/metro_flags_r47_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/mod.rs, rotland/src/app/render_frame.rs
- tests passed: 1761
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)

- Files changed: `game/src/camera_rig.rs` (new `CAMERA_BODY_HIDE_M`, `pulled_spring_length`, `body_hidden` (a free fn, also exported from the crate root), `spring_length_at` method; `camera()` now uses the same pull code, same result), `game/tests/all/camera_wall_tests.rs` (new, 6 tests), `rotland/src/app/metro_flags.rs` (variant `WallBack`, parse `"wallback"`, dispatch to `r47_pose`), `rotland/src/app/metro_flags_r47.rs` (new: `wallback_pose`, reads `wallBackFromWallM`), `rotland/src/app/metro_flags_r47_tests.rs` (new, 3 tests), `data/subway.json` (`flagPoses.wallBackFromWallM` 0.6 + `wallBackWhy`), `rotland/src/app/render_frame.rs` (on-foot body `main.push` skipped when `body_hidden(spring_length_at(...))`; shadow kept; car branch untouched). The body skip is in `render_frame.rs` (the root file, not the `render_frame/` folder).
- Shared lines the lead must add (I added them only for the gate and have reverted them before commit):
  - `game/tests/all/main.rs`: `mod camera_wall_tests;`
  - `rotland/src/app/mod.rs`: `mod metro_flags_r47;` (after `mod metro_flags_r46b;`) and `#[cfg(test)] #[path = "metro_flags_r47_tests.rs"] mod metro_flags_r47_tests;` (after the r46b tests mod). Without the first line `metro_flags.rs` does not compile.
- Gate: `--quick` PASS (clippy, 38 tests with filter `wall`). Full run: clippy PASS, 1761 tests PASS, numbers PASS, unused PASS. The ONLY failure is `scope: FAIL (2 outside task Files:)`: `game/tests/all/main.rs` and `rotland/src/app/mod.rs`, which are exactly the two shared lines above. So the gate cannot print `GATE: PASS` while those lines are in the tree; the lead should add them after merge and expect the same result from the scope check.
- Numbers: `CAMERA_BODY_HIDE_M` is `// new: DECISIONS 2026-11-29 (camera behind a wall: body hidden under this pull, see R47-03)`. `wallBackFromWallM` is in `data/subway.json` with its `wallBackWhy` line. DECISIONS row text (lead adds to `docs/DECISIONS.md` if not already there): `2026-11-29 | R47-03 | CAMERA_BODY_HIDE_M = 1.0 m: when a wall pulls the third-person spring under this, the on-foot body is not drawn (shadow stays). wallBackFromWallM = 0.6 m: the --metro=wallback picture stands this far in front of the far hall wall.`
- Pictures (models.pack copied into worktree `assets/`, not committed):
  - `/tmp/r47-pics/03-wallback.png`: the hall is almost black. The flashlight is OFF for this spot because `is_subway_spot` (`metro_flags_r46a.rs`) and `test_flags/subway.rs` do not know `WallBack`, and those files are not in this task's Files. Stats: `underground` true, `playerOnFloor` true, `subwayStation` centre. The body-hidden result cannot be judged from this image. OPEN QUESTION for the lead: add `WallBack` to `is_subway_spot` and to the lit list in `spot_flashlight` (r46a file), then re-take the shot.
  - `/tmp/r47-pics/03-core.png`: street view at `--metro=core`, body drawn as before (no change). Sheet: `/tmp/r47-pics/sheet.jpg`.
  - Perf of the wallback shot: avg 41.6 FPS (2.9 s run, 120 frames, UHD).
- Hour: the wallback spot does not set an hour (the default is used).
- Open question: the body is hidden only for the body mesh; the held weapon and backpack still draw (task said body only). The owner may want those hidden too.
