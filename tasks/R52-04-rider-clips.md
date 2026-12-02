# R52-04: rider clips (seated on a horse: idle, walk, trot, gallop, mount, dismount), 60 fps

Wave 1 (art + tiny Rust names). Read first: `tasks/R52-common.md` (rider pose lead default, trap 8), `tools/blender/characters/poses_car.py` (header: the sign conventions, and `car_sit_drive` as a model), `tools/blender/characters/poses_boat.py`, `tools/blender/characters/build_characters.py` (line 43 `FPS = 30`; how clips are registered and exported), `humanoid/src/car_anim.rs` (line 18 clip names), `humanoid/src/boat_anim.rs`.

Test: ride_clips

Files: tools/blender/characters/poses_ride.py (new), tools/blender/characters/build_characters.py (ONLY the clip registration lines), humanoid/src/ride_anim.rs (new), game/tests/all/ride_clip_tests.rs (new), tasks/R52-04-rider-clips.md

## Goal
Six seated-rider clips for the player's body on a horse. The saddle is at the horse's `saddle` joint; the rider's pelvis sits at that point. The clips are authored with the rider's hips at a fixed height above the saddle so the body does not slide when the horse moves.

## Do
1. `poses_ride.py` (new, under ~300 lines): clips in the same dictionary form as `poses_car.py` (`length`, `loop`, `frames`). Specs:
   - `ride_idle`: 2.0 s loop. Seated upright, hands low in front of the belly holding two reins (forearm X +40 to +55 each: elbow bends forward), a small breathing sway (spine X +-1.5).
   - `ride_walk`: 1.0 s loop (matches the horse walk, `horse_gaits.py`). Hips rock side to side +-2 deg (hips Z), head level. One body bounce of 1.5 cm per loop.
   - `ride_trot`: 0.7 s loop (matches the horse trot). Sitting trot (no posting): up-down 2.5 cm, 2 bounces per loop, spine X -2 at the top of the bounce.
   - `ride_gallop`: 0.5 s loop (matches the horse gallop). Forward lean: hips X +12 to +15 (torso leans forward), spine X +10, head X +8; hands low, forearm X +60; stirrup legs gripping: thigh X +75 to +90, shin X -85 to -100.
   - `ride_mount`: 1.0 s, no loop. Starts standing beside the horse on its LEFT side, right hand on the pommel (hand_R at the pommel height about 1.25 m), the right leg swings over the back (thigh_R X going from about -5 to +80, forward), then the body sits down into `ride_idle`'s pose by the end. The final frame must equal `ride_idle` frame 0 within 2 deg on every bone.
   - `ride_dismount`: 1.2 s, no loop. The reverse of mount: right leg swings back over the horse's back to stand on the LEFT side. Ends standing with feet on the ground (`hips` Y at standing height).
2. Knee and hip signs (the lead wants them written): thigh X positive = leg forward; shin X negative = knee bends backward. A seated knee is thigh X +75 to +90 with shin X -80 to -100. A knee bending the WRONG way shows as shin X positive: the test must catch that (see tests).
3. Frame rate: 60 fps. `build_characters.py:43` sets `FPS = 30` for the characters. Do NOT change that for the old clips. Export the ride clips at 60 fps (for example a second FPS constant only for ride clips, or a separate call). Measure each baked clip's length in the baked data and compare to the spec. Report any 1.25x fault (a clip 1.25 times its spec length).
4. `build_characters.py`: add ONLY the lines that register the six clips (and any FPS hook). Revert nothing else. Other characters must be unchanged: say in Worker notes which other clip files changed (should be none, or only the rebuilt player).
5. `humanoid/src/ride_anim.rs` (new): the constants and `ride_clip_for` from `R52-common.md`, a unit test for each name and the mapping (`walk` -> `RIDE_WALK`, `gallop` -> `RIDE_GALLOP`, `idle` and unknown -> `RIDE_IDLE_CLIP`).
6. `game/tests/all/ride_clip_tests.rs` (new; lead adds `mod ride_clip_tests;`): reads the baked human clips and checks:
   - all six names exist on the player model;
   - each loop clip's first and last frame match within 2 deg (no pop) and each one-shot clip ends in the `ride_idle` pose (mount) or standing (dismount);
   - ride_gallop: thigh_R X in [70, 95] degrees and shin_R X in [-105, -80] on every frame (signed: a knee that bends the wrong way fails here);
   - ride_idle: forearm_R X in [35, 60] (elbow flexes forward, not backward);
   - clip length within one frame at 60 fps of the spec length (ride_idle 2.0 s = 120 frames, ride_mount 1.0 s = 60 frames, ride_dismount 1.2 s = 72 frames).
   - Show one assertion FAILING on purpose first (for example, set the gallop thigh range to [0, 10]) and say which one in Worker notes.

## Required checks
- `flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/build_characters.py` (only the ride clips need to be rebuilt; say how you limited it). Never run two Blender jobs at once.
- `tools/gate.sh --task tasks/R52-04-rider-clips.md --quick`, then the full gate in the FOREGROUND until `GATE: PASS`.
- Filmstrip: one picture per clip, 6 frames each (`assets/models/_previews/ride_*.png` or a sheet). LOOK at each and describe in one line: seat, knee and elbow direction, hands.

## Do NOT touch
`humanoid/src/{car_anim,boat_anim,lib}.rs` (lead adds the `pub mod ride_anim;` line), `tools/blender/animals/*`, `rotland/`, `game_world/`, `data/`, `docs/`, `*/src/lib.rs` (except the lead line), `.commandcode/`, `model`. Do not run the baker: the lead bakes.

## LEAD FIXES (these win over the rest of this file)
- The `human_player` model is baked from the same builder; keep NPC variants unchanged. If the builder rebuilds all characters, check that the other clip sets are byte-identical or say what changed.
- Give the seat height as a number: the rider's hips at standing sitting height above the saddle joint. Measure it in the picture (side view) and write it in Worker notes; R52-07 uses it as `riderSeatOffsetM`.
- A pose that passes the angle tests but looks wrong in the filmstrip is a FAIL. Say so and fix it.

## Worker notes
(clip names with lengths measured, the fps mechanism, the signed-angle values at the key frames, the failing assertion you showed, the filmstrip descriptions, the other characters' status)

## Gate report
