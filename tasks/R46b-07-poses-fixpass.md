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

**Result:** quick gate PASS, the 9 `r46b` flag tests PASS, play build OK. Pictures checked on the sheet (one try, no iteration needed).

**Sheet:** `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ccd591a9-b90d-4a34-a687-03142cab19b5/scratchpad/r46b07/sheet.jpg` (single shots next to it: `tunnel.png`, `tunnel_door.png`, `tunnel_wreck.png`, `tunnel_mouth.png`, `tunnel_dark.png`, with `.json` stats).

**What each picture shows (play build, `--save-dir=/tmp/r46b-saves`):**
- `tunnel`: tunnel, both rails, a zombie, player visible. Kept as it was (lead said GOOD).
- `tunnel_door`: player visible on the track bed; the service door on the far (right) wall with its red sign, in frame. Stats: `playerOnFloor` true, `underground` true, `subwayTunnel` centre_west.
- `tunnel_wreck`: player visible on the track bed; the derailed blue car body and its debris at the far end, in frame. Stats: `playerOnFloor` true, `underground` true. `groundCheck` reads the street (97.85) above, as before: the floor under the player is the tunnel floor (`playerOnFloor` true).
- `tunnel_mouth`: centre platform, player visible with a zombie, 12 m in from the open end; the open tunnel arch (dark bore, no rubble, no wall) is at the far end in the middle of the picture. The parked train covers the left third. Stats: `playerOnFloor` true, `underground` true, `subwayStation` centre.
- `tunnel_dark`: pitch dark, hint "Too dark. Press F for the flashlight." Unchanged.

**Files changed (mine):**
- `world/src/metro/tunnel_path.rs`: `Run` (struct), `runs`, `total_len`, `world` made `pub` (were `pub(crate)`). No logic change.
- `rotland/src/app/metro_flags_r46b.rs`: the local walkway perpendicular is GONE. Every tunnel spot stands on the track bed through `tunnel_path::runs` + `tunnel_path::world` (one source). New `TunnelMouth` pose (`mouth_pose`). `tunnel_pose_numbers` gains `tunnelMouthViewM`, `tunnelMouthInM`.
- `rotland/src/app/metro_flags_r46b_tests.rs`: pose tests updated (track bed; door 5 m; wreck 10 m; door facing within 45 degrees; new mouth test: 12 m along the tunnel axis, facing the mouth). Parse test for `tunnel_mouth`.
- `rotland/src/app/metro_flags.rs`: variant `TunnelMouth`, parse arm `"tunnel_mouth"`, dispatch arm. Doc lines of `TunnelDoor` / `TunnelWreck` now say "track bed".
- `data/subway.json` `flagPoses`: `tunnelDoorViewM` 4.0 -> 5.0, `tunnelWreckViewM` 8.0 -> 10.0, new `tunnelMouthViewM` 12.0, `tunnelMouthInM` 0.5, `tunnelPoseWhy` text.
- `rotland/src/app/test_flags/tunnel.rs`: not changed (the mouth uses the same flashlight and hour rule).

**Deviations from the brief:**
1. The door and wreck poses are on the TRACK BED (lateral 0, floor height), as the brief now says. The old walkway feet height (floor + 0.3) is no longer used, so `walkwayRaiseM` is not read by the flags. The old test on walkway height was replaced by a floor test.
2. The mouth view sits on the track-side platform edge + `tunnelMouthInM` (0.5 m). Its edge z comes from `plan.platform_centre_m[1] - platform_m[1]*0.5` (same as the R46a train pose), so no private `platform_track_z` is needed.
3. The mouth end is picked as the platform end nearest the tunnel's first point (`centreline[0]`), the same rule as `open_ends_for`.

**Shared lines:** none changed. `rotland/src/app/mod.rs`, `test_flags/mod.rs`, `apply.rs`, `main.rs`, `world/src/metro/mod.rs` untouched (the R46b-01 and R46b-05 wiring is already on main).

**Scratch:** `assets/models.pack` copied into this worktree for the play run (not committed; a worktree copy of the lead's pack).

**Open problems:** the `tunnel_mouth` view has the parked train on the left third of the frame. That is the picture the brief asked for (the track-side edge), not a pose error, but the owner may want the view a little further from the train. Not changed.

## Gate report
- date: 2026-11-28
- base: main
- files changed (6): data/subway.json, rotland/src/app/metro_flags_r46b.rs, rotland/src/app/metro_flags_r46b_tests.rs, rotland/src/app/metro_flags.rs, tasks/R46b-07-poses-fixpass.md, world/src/metro/tunnel_path.rs
- tests passed: 1739
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
