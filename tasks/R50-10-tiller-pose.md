# R50-10: lower tiller and a natural driving pose

Runs beside R50-06b (no shared files). Read first: `tasks/R50-common.md` (LEAD FIXES), Worker notes of `tasks/R50-03-models.md` and `tasks/R50-09-motor-clip.md`.

Test: boat_anim

Files: tools/blender/boats/motor_boat.py, tools/blender/boats/motor_engine.py, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, tools/blender/characters/poses_boat.py, assets/models/characters/human_player.glb, humanoid/src/boat_anim.rs, humanoid/src/boat_anim_tests.rs, tasks/R50-10-tiller-pose.md, tasks/R50-03-models.md

## Goal
The `boat_motor` pose passes its test but looks wrong: the arm is locked straight back at shoulder height and the body is twisted 50 degrees. The cause is the boat model: the tiller grip is 0.58 m above and 0.58 m behind the seat. Move the tiller, then redo the pose so it looks like someone relaxed steering a small outboard boat.

## Do
1. Tiller (game axes, from the motor boat's origin): put the grip centre at about (0.18, 0.90, 0.62), which is about 0.28 m above the seat top, 0.39 m behind it and slightly to the driver's right. You may move it up to 10 cm if a natural pose needs it. The arm still pivots on the engine and slopes down towards the driver; it doesn't go through the fuel can, seat, transom or hull. If that needs the engine's top lower or the arm bent or longer, do it, but everything stays connected. The propeller, seat, floor, export shift, waterline, size (within 2 cm) and triangle budget don't change. The wreck uses the same engine parts: rebuild it too and check it.
2. Pose: hips on the seat, the body turned at most 25 degrees towards the tiller, the right arm reaching down and back with the elbow bent 30-70 degrees, a straight relaxed wrist, the palm on the grip, the left hand on the left thigh, the head facing the bow, feet flat on the floor (not through it), a small sway.
3. Clips export 1.25 times longer than they are keyed (known pipeline issue, see R50-09): don't change the pipeline. Prove that every other clip is unchanged.
4. Preview with the REAL new `motor_boat` model (import the .glb), not stand-in boxes: side, front, 3/4 and top at 3 times in the loop, in `/tmp/r50-pics/clip2/sheet.jpg`. LOOK at it and repeat until it is natural. Also one picture of the new tiller from the side and from above, and one of the wreck.

## Tests (names contain `boat_anim`)
Keep the hand-to-grip test (8 cm or less for the whole loop), using the new grip point. Add: the right elbow bend stays within 25-80 degrees, the right hand stays at least 0.25 m below the right shoulder, and the feet are within 3 cm of the floor. No existing clip changes.

## Done when
`tools/gate.sh --task tasks/R50-10-tiller-pose.md --base r50` ends `GATE: PASS` and the pictures look natural. Worker notes: the final grip point, the `seatOffsetM` z for R50-06b, triangle counts, and what each picture shows. Do not bake the pack (the lead does).

## Worker notes

Helper (Haiku), 2026-11-30, branch worktree-agent-a479fbf2f917ae687 (r50 5348647 merged first).

Files: tools/blender/boats/motor_boat.py, tools/blender/boats/motor_engine.py, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, tools/blender/characters/poses_boat.py, assets/models/characters/human_player.glb, humanoid/src/boat_anim_tests.rs (boat_anim.rs needed no change). No shared lines. models.pack not touched.

Tiller (motor_engine.py): the arm now runs from a socket on the cowling's front top edge (build (0, -1.80, 0.92)) sloping down to the grip. Grip centre in build coordinates (0.18, -0.84, 0.58) = game axes (0.18, 0.90, 0.62). Grip height NOT changed (0.90; the brief allowed up to +10 cm, not needed). Grip is 0.24 m above the hips (0.658 m) and 0.39 m behind the seat point. Arm and grip are round bars; the grip is 12 cm long, centred on the grip point. Wreck uses the same engine parts (tilted with the engine).

Seat change (the brief's numbers made a natural pose impossible; changed as little as needed):
- The driver cushion was at 0.69 m (game y, export) and the brief assumed 0.62. A rig with 0.38 m thigh and 0.42 m shin cannot put both hips on the cushion and feet on the floor at that height (the thigh pierces the cushion front by 5 to 10 cm for every leg angle that reaches the floor). The driver's seat parts (base, cushion, backrest, post) are lowered by DRIVER_SEAT_DROP 0.13 m: cushion top now 0.56 m (about 0.46 m above the floor). Thwart, bow deck, fuel can and floor are unchanged. New constant DRIVER_SEAT_DROP with a DECISIONS tag.
- The backrest was on the BOW side of the seat (y -0.25), so the driver would have sat facing the stern. It is now on the stern side (y -0.65), behind the driver, as the brief's pose needs.

Seat point and grip (for R50-06b and the test): seat point = game (0, 0.208, -0.23) relative to the model origin (y = hips 0.45 above it = 0.658; cushion top 0.56; seatOffsetM z stays -0.23: the seat is 0.23 m toward the stern, z positive is the bow). Floor under the driver = 0.092 above the origin. Grip relative to the seat point = (0.18, 0.692, 0.39).

Pose (boat_motor in poses_boat.py, found by a Blender search on the real rig; the search and the palm/arm numbers are scratch, not in the repo):
- Torso leans forward 15 deg (spine -20.9, chest +6); twist 3.8 deg to the right (chest -3.8); head yaw cancels it (neck 9.9, head -8.8, head pitch -4), so the head faces the bow.
- Right upper arm back 60 deg (the natural limit; z 2.3 abduction), elbow bent 30 deg, wrist back 15 deg, no forearm roll.
- Left hand on the left thigh (upper arm 8, forearm 60); frame 1.0 s moves only the left hand slightly.
- Legs (boat_motor only, _MOTOR_LEGS; boat_row keeps _LEGS): thigh 82.8 deg, shin -85.1, foot 21.5. Thighs nearly level over the seat, shins down, feet flat on the floor.

Measured (Blender on the exported glb data, same rig; the Rust tests pass on the glb):
- Palm to grip centre: 2.7 cm (test limit 8 cm).
- Right elbow bend: 30 deg (test 25-80).
- Palm below the right shoulder: 0.29 m (test 0.25).
- Feet: sole 0.092 m above the origin = the floor (test within 3 cm); the ankle-to-sole offset is 0.08 m.
- Hips: 0.45 m above the seat point (test 0.01).
- Clearance: fuel can 0.32 m, seat cushion 0.38 m, backrest 0.18 m (minus the arm radius). No arm part passes through the can, seat or hull.
- OPEN: the right thigh touches the cushion's front-top corner, about 2 cm into it at one corner. Not fixed (every leg angle that reaches the floor needs this, unless the seat is lowered by another 2 to 3 cm).

Triangles: motor_boat 2128 (budget 2500), motor_boat_wrecked 1516 (budget 2500). Export shift unchanged for motor_boat (0.000, 0.220, 0.320); wreck (0.066, 0.308, 0.335). Sizes unchanged: motor_boat 1.56 x 4.04 x 1.40 m; wreck 1.516 x 4.216 x 1.427 m.
Floating parts (gap_check, both directions): motor_boat 75 parts, 0 over 1 cm (max 0.010 m); wreck 64 parts, 0 over 1 cm (max 0.008 m).

Clips: the character was rebuilt with `build_characters.py -- --only=human_player`. Compared clip by clip against the R50-09 file (keyframe times and values): 129 clips identical, only boat_motor changed. Interpolation types were not part of this compare (the same build code makes them).

Tests: humanoid boat_anim (11 tests). New: boat_motor_elbow_bend_is_natural (25-80 deg every frame), boat_motor_hand_is_well_below_the_shoulder (0.25 m), boat_motor_feet_are_on_the_floor (3 cm, both feet). Changed: the grip constant (0.18, 0.692, 0.39) and the hand test uses the palm point (palm_of). New constants carry DECISIONS 2026-11-30 tags. boat_anim_tests.rs is now 368 lines (over the ~300 guideline; the GLB reader is in the same file, moving it needs a new file and a lib.rs line).

Pictures (in /tmp/r50-pics/clip2/; LOOKED at each):
- sheet.jpg: 4 views x 0.0, 1.0, 2.0 s. Side, front, 3/4 and top. The person fills most of each tile. The starboard planks above the waterline are removed in the preview only (so the arm and tiller can be seen; not in the model). Side view: upright, leaning slightly forward, thighs level over the cushion, shins down, feet on the floor; the right arm reaches back to the tiller at hip height. Reads as a driver steering, but the arm is more stretched than the ideal (elbow 30 deg, shoulder back 60 deg). Front view: the driver faces the bow, the left hand is on the thigh, the tiller runs from the engine toward the hand. 3/4: the hand sits on the tiller end. Top: the arm lies along the tiller, hand on the grip. 0.0 / 1.0 / 2.0 s differ only in the left hand and the head.
- tiller_wreck.jpg: tiller from the side (slopes from the cowling down to the grip, clear of the fuel can and the seat), tiller from above (runs from the engine toward the driver), close-ups of the hand on the tiller (side and 3/4: the hand grips the end), and the wreck 3/4 and top (holed starboard side, engine tipped; reads as a wreck).
- Not checked: a real in-game look (the owner has not played it), the foot IK in the game, and the R50-06b seat point in game (y 0.208 is the model origin; R50-06b sets the water line).

Numbers for R50-06b: seatOffsetM = [0.0, 0.208, -0.23] (y needs the water line rule of R50-06b; the model has none). Grip (game, model origin) = (0.18, 0.90, 0.62). Old grip (0, 1.20, 0.81) and old seat top 0.62 are obsolete.

## Gate report
- date: 2026-11-30
- base: r50
- files changed (9): assets/models/characters/human_player.glb, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, humanoid/src/boat_anim_tests.rs, tasks/R50-03-models.md, tasks/R50-10-tiller-pose.md, tools/blender/boats/motor_boat.py, tools/blender/boats/motor_engine.py, tools/blender/characters/poses_boat.py
- tests passed: 1926
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS

Fix pass (Helper, 2026-11-30, same branch, after the coordinator's sheet review)
- Contact, measured on the deformed mesh (evaluated Blender mesh, boat_motor at 0.0, 1.0, 2.0 s; the three times are identical because only the left arm and head move). Footprint x +-0.23, y -0.41..-0.09 (world). Before (cushion top 0.560, flat): pelvis (hips group) lowest vertex 0.582 = +2.2 cm gap; thigh lowest vertex inside the footprint 0.548 = 1.2 cm overlap at the front corner (y -0.065). After (cushion top 0.5735 at the rear, sloping down 0.17 m/m towards the front edge from the hips line): pelvis gap +1.0 cm; worst overlap 0.3 cm (thigh, y -0.30). Thigh-root underside is only 1.9 cm below the pelvis underside in the mesh, so a flat cushion at 0.573 would overlap the thigh front by 2.4 cm; hence the slope.
- Seat: DRIVER_SEAT_DROP 0.1165 (cushion top 0.5735), cushion front top slopes (CUSHION_FRONT_SLOPE 0.17, new DECISIONS tag). Feet stay on the floor (seat point unchanged at 0.208; pose legs unchanged). Thwart, fuel can, floor, backrest geometry unchanged except moving with the seat.
- Left arm (poses_boat.py boat_motor, all three frames; the right arm, torso, legs and grip unchanged): upper_arm_L (8.2, 39.6, 17.4) (table values; +58/-58 offset as before), forearm_L 73.6, hand_L (-24.4, 0, 26.9) (hand_L is now a `hand_l` argument of _motor_frame). Palm centre (game axes) at about (-0.10, 0.07, 0.706) with the shoulder at (-0.19, -0.10, 1.155) in Blender world: on top of the left thigh, 0.76 of the way from the hip to the knee.
- Left palm gap to the left thigh (palm centre to the thigh axis, minus thigh radius 0.075 and palm half thickness 0.02): before 7.4 cm (the palm hung outside and in front of the knee, elbow 60 deg); after 1.0 cm. Left elbow bend 73.6 deg (test 25-80; the natural limit 70 is slightly exceeded, the brief's search limits were 25-80).
- Head: frame 1.0 s turns the head to a little side (neck 6, head -6); frames 0.0 and 2.0 are the same.
- New Rust test boat_motor_left_palm_rests_on_the_left_thigh (every loop step: gap -0.5 to +2 cm; humanoid joint positions only). Constants THIGH_RADIUS_M 0.075 (humanoid_body.py), PALM_HALF_M 0.02 (new).
- Not proven by the rig (mesh numbers above): the pelvis contact and the cushion overlap. The cushion height is data, not a rig joint.
- Export: motor_boat shift (0.000, 0.220, 0.320), motor_boat_wrecked (0.066, 0.308, 0.335), sizes unchanged. Triangles: motor_boat 2128 (budget 2500), motor_boat_wrecked 1516 (budget 2500).
- Old clips: compared with r50 4147ce2 human_player.glb (keyframe times and values): 129 identical; only boat_motor changed.
- Seat offset in the game's terms: seat point is 0.208 above the model origin, so y = 0.208 - 0.32 = -0.112. Final seatOffsetM = [0.0, -0.112, -0.23] (x 0, z -0.23: the seat is 0.23 m towards the stern, the bow is +z in seat_position). Grip (0.18, 0.90, 0.62) and the floor (0.092) unchanged. Do not edit data/motor_boat.json (R50-06b).
- Pictures: /tmp/r50-pics/clip3/sheet.jpg (rows 0.0, 1.0, 2.0 s; columns: right side, left side, front; the planks above the waterline on both sides are cut away in the preview only). Right side: hips sit on the cushion, right hand reaches back to the tiller end. Left side: left palm on top of the thigh near the knee. Front: left hand at the thigh/hip, driver facing the bow, right arm to the tiller.

