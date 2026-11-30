# R50-09: `boat_motor` seated clip (hand on the tiller)

Wave 2. Read first: `tasks/R50-common.md` (LEAD FIXES), `tasks/R50-03-models.md` Worker notes (the measured seat top, tiller grip and floor points), `tasks/R49-08-row-clip.md` (copy how it was done, including its Worker notes).

Test: boat_anim

Files: tools/blender/characters/poses_boat.py, humanoid/src/boat_anim.rs, humanoid/src/boat_anim_tests.rs, tasks/R50-09-motor-clip.md, plus the exported character file(s) that R49-08 changed (find them with `git show --stat` on its commit; list them here before you build)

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
