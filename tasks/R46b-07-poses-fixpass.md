# R46b-07: Fix pass for the tunnel picture poses (door, wreck, mouth)

Wave fix, runs AFTER R46b-05 is merged. Read first: `tasks/R46b-common.md`, the Worker notes of `R46b-01` and `R46b-05`. Style: `tasks/R46a-07-fixpass.md`.

Files: rotland/src/app/metro_flags_r46b.rs, rotland/src/app/metro_flags_r46b_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/test_flags/tunnel.rs, world/src/metro/tunnel_path.rs, world/src/metro/tunnel.rs, data/subway.json, tasks/R46b-07-poses-fixpass.md

## Problems (from the lead's pictures, play build, 2026-11-28)
1. `--metro=tunnel` is GOOD (tunnel, rails, a zombie): keep it as it is.
2. `--metro=tunnel_door` and `--metro=tunnel_wreck`: the player is not visible, the camera looks at the outside of the tube ribs with black around. The door and the wreck are not in the picture. Likely cause: `metro_flags_r46b.rs` computes the walkway side with its own perpendicular (01 Worker notes item 4) because `tunnel_path::world` / `locate` are `pub(crate)`. If that sign is the opposite of the real walkway, the pose stands in the wrong place.
3. There is no pose that shows a tunnel mouth from the platform.

## Do
1. Make the tunnel frame helpers in `world/src/metro/tunnel_path.rs` `pub` (the ones that turn (fraction or distance along, lateral, height) into a world point and the path direction), and use THEM in `metro_flags_r46b.rs`. Delete the local perpendicular. One source for the walkway side.
2. Door pose: stand on the track bed (lateral 0, floor height) 5 m before the door along the path, then turn so the camera looks at the door (door roughly in the middle of the picture). Use `--yaw` style facing like R46a's train pose. The third-person camera sits 4 m behind the player and is pulled in by walls: choose the facing so the camera has room (look along the tunnel at a slant toward the door, not straight across).
3. Wreck pose: stand on the track bed 10 m before the wreck, facing along the path toward it, so the wreck and the 1.0 m walkway gap beside it are both in the picture.
4. New flag `--metro=tunnel_mouth`: on the centre station platform, 12 m before the platform end that opens into the `centre_west` tunnel, on the track-side platform edge, facing down the track into the mouth. Hour 12, flashlight on (same as `tunnel`). Add it to the flag list, parse, dispatch and `test_flags/tunnel.rs`.
5. Numbers in `data/subway.json` `flagPoses` (new keys + `_why`), not in Rust. Update tests in `metro_flags_r46b_tests.rs` (door pose within 7 m of the door and facing it within 45 degrees; wreck pose facing along the path; mouth pose inside the station, facing the open end within 15 degrees).

## Check (once, under the flock)
Copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into your worktree's `assets/`. Build the play binary: `flock /tmp/rotland-heavy.lock cargo build --profile play`. Run each flag with `--save-dir=/tmp/r46b-saves --shot=<dir>/<flag>.png` (`tunnel`, `tunnel_door`, `tunnel_wreck`, `tunnel_mouth`, `tunnel_dark`), then `python3 tools/pic_sheet.py <dir>/sheet.jpg <dir>` and LOOK at the sheet. Pass: the player is visible in each lit shot; the door is visible in `tunnel_door`; the wrecked car in `tunnel_wreck`; the open tunnel (no rubble, no wall) in `tunnel_mouth`. Stats JSON: `playerOnFloor` true, `underground` true.

## Done when
`tools/gate.sh --task tasks/R46b-07-poses-fixpass.md` ends `GATE: PASS`. Fill `## Worker notes`: files changed, the sheet path, what each picture shows, open problems.

## Worker notes

## Gate report
