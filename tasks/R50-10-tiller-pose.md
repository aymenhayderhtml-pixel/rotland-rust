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
