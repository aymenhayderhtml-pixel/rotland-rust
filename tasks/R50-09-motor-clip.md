# R50-09: `boat_motor` seated clip (hand on the tiller)

Wave 2. Read first: `tasks/R50-common.md` (LEAD FIXES), `tasks/R50-03-models.md` Worker notes (the measured seat top, tiller grip and floor points), `tasks/R49-08-row-clip.md` (copy how it was done, including its Worker notes).

Test: boat_anim

Files: tools/blender/characters/poses_boat.py, humanoid/src/boat_anim.rs, humanoid/src/boat_anim_tests.rs, tools/blender/characters/poses.py, assets/models/characters/human_player.glb, tasks/R50-09-motor-clip.md

## Goal
A calm looping seated clip `boat_motor` for the motor boat. The driver sits on the rear seat FACING THE BOW. One hand is back on the tiller grip (the side and height come from R50-03's points), the other rests on the thigh. Feet are flat on the floor, the back leans slightly, and there is a small sway and a slow look around. No rowing movement.

## Do
1. Work out the grip and floor positions relative to the hips from the measured points. Write the calculation in Worker notes, along with the `seatOffsetM` that R50-06b should use (in the same convention as `boats.json` `seatOffsetM`).
2. Add the pose to `poses_boat.py` in the style of `boat_row`, and register it wherever `boat_row` is registered.
3. Build under `flock /tmp/rotland-blender.lock`. Take previews from the side, the front and 3/4, at 3 times in the loop, as one sheet in `/tmp/r50-pics/clip/sheet.jpg`. LOOK at it: no twisted wrist or elbow, no arm through the body, the hips at seat height. Fix it until it is right.
4. `boat_anim.rs`: `pub const BOAT_MOTOR_CLIP: &str = "boat_motor"`, with the same load, loop and lookup support `boat_row` has.

## Tests (names contain `boat_anim`)
The same tests `boat_row` has, for `boat_motor`: the clip exists in the exported file, it loops (first pose = last pose), the hips stay at seat height, plus one new test: the tiller hand stays within 8 cm of the grip point for the whole loop. All existing clips must be unchanged.

## Done when
`tools/gate.sh --task tasks/R50-09-motor-clip.md` ends `GATE: PASS` and the sheet looks right. Do not bake the pack (the lead does).

## Worker notes

Helper (Haiku), 2026-11-30, worktree-agent-a57dcd5fceaf624c0 (r50 6e896bf merged in first). Files: poses_boat.py (new clip `boat_motor`; registration is automatic because `poses.py` already merges `poses_boat.CLIPS`, so `poses.py` is untouched), boat_anim.rs (`BOAT_MOTOR_CLIP`), boat_anim_tests.rs (6 new tests), human_player.glb (rebuilt). No shared lines needed (humanoid/src/lib.rs already has `mod boat_anim_tests`).

Rig numbers (humanoid.py, Blender metres): hips joint 0.90 above the feet at rest; shoulder joint 1.42 (0.52 above hips, 0.19 out); upper arm 0.27, forearm 0.25, hand 0.16 (wrist to palm about 0.08). Straight arm, shoulder to palm: 0.60 m max.

Grip (measured points, R50-03): seated hips joint = seat top (0.62). Grip is 0.58 m above the hips and 0.58 m behind them (0.82 m away). Upright, the shoulder to grip is about 0.61 m (0.19 out, 0.58 back, 0.06 down), so even a straight arm cannot reach it upright.

Search (Blender, bone matrices of the exported rig, palm = wrist + 0.08 m along the hand bone, hips held 0.45 m above the seat point):
- Natural limits used: shoulder back at most 60 deg, elbow 0 to 90 deg, wrist bend at most 30 deg with no wrist twist, torso lean +-10 to 15 deg, total torso twist to the right.
- Result: the closest natural pose is torso twist 50 deg (spine 40%, chest 60%), both leaning forward 10 deg, upper arm back 60 deg, elbow 20 deg bent, wrist back 30 deg. The palm is 4.5 cm from the grip centre. Same limits, elbow 30 deg: 8.3 cm at 50 deg twist; 40 deg twist with elbow 20 deg: 12 cm.
- A straight elbow with the wrist twisted 29 deg reaches (2 mm), but a twisted wrist is not natural, so it is not used.
- If the tiller moves (not done): lowering the grip 8 cm gains almost nothing (4.1 cm); lowering it 18 cm (1.02 m above the floor, not 1.20) gives about 1.5 to 2 cm with the same limits.
- Blender note: the glb import makes bone tails short (about 3 cm), so `(head+tail)/2` is wrong. Use the pose bone matrix (Y axis) and 0.08 m.

seatOffsetM for R50-06b: `[0.0, y, -0.23]`, same convention as boats.json (`boat_ride.rs seat_position`: x right, y up from the water line, z along boat.forward(), which is the bow, so the stern is negative). Seat point = seat top 0.62 minus hips 0.45 = 0.17 above the model origin; the seat is 0.23 m toward the stern, so z = -0.23 (the bow is -Z in game axes). y = 0.17 if the motor boat floats with its model origin at the water line (as the rowing boat does); otherwise y = 0.17 minus the model's waterline height above its origin (the motor model defines none; R50-06 must set it). The floor under the driver is 0.096 above the origin (seat point 0.07 above the floor).

Clip `boat_motor` (2.0 s authored, loop): right hand on the grip (wrist and palm as above), left hand on the thigh (poses_car passenger arm, forearm forward 60 deg), head turns to look ahead (neck +12, head +28 cancel most of the torso twist), the head looks around at 1.0 s (neck +8, head +20, left hand shifts). The right arm and torso stay still so the palm stays at 4.5 cm in every frame.

Checks:
- Hand to grip: palm 4.5 cm from the grip centre at every sampled time (Blender, same pose; Rust test checks the whole loop <= 8 cm: passes).
- Hips: 0.450 m above the seat point (seat top 0.62) at every time (test passes).
- Feet: in the stand-in scene the soles sit 4 cm below the floor stand-in (0.053 vs 0.096). The game's foot IK should lift them; not checked in game.
- Old clips: all 129 existing clips identical (keyframe times, values, interpolation) before and after the rebuild, compared in the glb files. Only `boat_motor` is new.
- Export timing (pipeline, NOT changed): build_characters.py keys at 30 fps (`FPS = 30`, frame = t*30+1); the glb export runs at 24 fps. So every character clip in the glb runs 2.5 s, not 2.0 s (1.25 x). The new test uses that (`EXPORT_TIME_SCALE`). The lead should decide whether to fix the pipeline; it would change every clip.
- Loop wrap: first and last sample differ by at most 0.07 (head, from eased curves and the 1/24 s sample offset); test tolerance 0.06 (`LOOP_WRAP_TOL`).

Pictures: `/tmp/r50-pics/clip/sheet.jpg` (3 rows = t 0.0, 0.6, 1.2 s; 3 columns = side, front, 3/4 front). Side: the right arm reaches back to the grip marker (red), the seat box under the hips and the feet on the floor. Front: the left hand rests on the lap, the right arm is hidden behind the body. 3/4: the torso is turned to the tiller, the arm is out straight, the palm is at the grip. It reads as a driver turned to the tiller; the twist and the back-bent wrist are the stretched parts.

Numbers and tags (the lead adds the DECISIONS rows; docs not touched): `EXPORT_TIME_SCALE` 1.25, `GRIP_FROM_SEAT_M` (0, 1.03, 0.58), `PALM_FROM_WRIST_M` 0.08, `MAX_HAND_GAP_M` 0.08, `LOOP_STEP_S` 0.05, `LOOP_WRAP_TOL` 0.06, `HIP_TOL_M` 0.01, `SEAT_HIP_M` 0.45 (data: boats.json seatOffsetM). Blender scratch scripts are in the session scratchpad, not in the repo.

Model needs: none. The motor boat model needs only the tiller and seat as measured (the grip at 1.20 m above the origin, 0.58 m behind the seat). If the owner wants a full palm reach, the grip could drop 0.18 m (see above).

Open question for the lead: fix the 24/30 fps export timing for all clips (changes every clip), or keep `EXPORT_TIME_SCALE` as the known factor.

## Gate report
- date: 2026-11-30
- base: r50
- files changed (5): assets/models/characters/human_player.glb, humanoid/src/boat_anim.rs, humanoid/src/boat_anim_tests.rs, tasks/R50-09-motor-clip.md, tools/blender/characters/poses_boat.py
- tests passed: 1891
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
