# R47-07: wallback picture fix-pass

Read first: `tasks/R47-common.md`, `tasks/R47-03-camera-wall.md` (Worker notes).

Files: rotland/src/app/metro_flags_r47.rs, rotland/src/app/metro_flags_r47_tests.rs, data/subway.json, tasks/R47-07-wallback-fixpass.md

## Problem (lead, pictures /tmp/r47-pics/lead/)
`--metro=wallback` (default camera, `--cam-yaw=0`) shows only a big bright flashlight disc on black: the camera
looks straight into a lit surface right in front of it. `--cam-yaw=90` shows the hall with a lit wall close on the left.
The spot should be: player in the centre station ticket hall, BACK to a wall 0.6 m behind, facing into the open hall
(toward the stairs/turnstiles), so the default camera is pulled in by the wall BEHIND it and looks forward over the
hidden player at the open hall.

## Do
1. Find out why. Check in `wallback_pose` (`metro_flags_r47.rs`): which hall end is `far_wall_z` really (compare with
   the hall shell walls in `world/src/metro/subway*.rs`; is `hall_centre_m`/`hall_m` the hall the shell builds?),
   and whether `yaw_facing(stair_point - pos)` gives a yaw that faces the stairs under the Godot rule
   (forward = (-sin yaw, -cos yaw)). Use `--stats=<file>` (player pos, yaw) if it helps. Write the cause in Worker notes.
2. Fix the pose so the player's back is to a real wall and they face the open hall. Keep `wallBackFromWallM` 0.6.
3. Pictures, `--save-dir=/tmp/r47-saves`, under `flock /tmp/rotland-heavy.lock`, copy main's `assets/models.pack`
   into your worktree first: `--metro=wallback` with `--cam-yaw=0` and `--cam-yaw=90`, to /tmp/r47-pics/r07/.
   Pass: yaw 0 shows the open hall ahead (floor, far walls, stairs side), no body, no weapon, no full-screen disc;
   yaw 90 shows the wall right behind the player's spot. Sheet with `tools/pic_sheet.py`, LOOK at it.
4. Update the r47 pose test if the numbers change.

## Worker notes
