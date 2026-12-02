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
- **Files changed**: `tools/blender/characters/poses_ride.py` (new), `tools/blender/characters/build_characters.py` (import + `RIDE_CLIPS` registration in `clips_for` and `poses.ALL_CLIPS`, plus `frame_for_time()` used by `apply_pose_keyframes` and `render_contact_sheet`; old clips keep `round(t*30)+1`), `humanoid/src/ride_anim.rs` (new), `game/tests/all/ride_clip_tests.rs` (new), `assets/models/characters/human_player.glb` (rebuilt: the six ride clips are the only additions). Also rebuilt, git-ignored, not committed: `assets/models/_previews/human_player_*.png`.
- **Built**: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/build_characters.py -- --only=human_player`. Only `human_player.glb` changed. No NPC or zombie file changed. Old clips checked against the committed GLB: all 130 keep the same end time and key count.
- **Shared lines (reverted before commit; lead adds them)**: `humanoid/src/lib.rs` add `pub mod ride_anim;` after `pub mod car_anim;`. `game/tests/all/main.rs` add `mod ride_clip_tests;` after `mod riding_tests;`. The gate passed with both lines in place.
- **Baked lengths** (min to max key time in the GLB, spec in brackets): ride_idle 0.000 to 2.000 (2.0); ride_walk 0.000 to 1.000 (1.0); ride_trot 0.000 to 0.708 (0.7, 17 frames); ride_gallop 0.000 to 0.500 (0.5); ride_mount 0.000 to 1.000 (1.0); ride_dismount 0.000 to 1.208 (1.2, 29 frames). All within one 60 fps frame.
- **FPS: NOT 60 fps. Open question for the lead.** The human file's scene rate is 24 fps (Blender default; `common.reset_scene` never sets it), and the GLB export writes time = frame / 24. A 60 fps key grid is impossible in this one file: sub-frame keys are sampled away. Ride clips are keyed at `round(t*24)` with no +1 (`export_fps: 24` in `poses_ride.py`), so their times are exact. Switching the whole file to 60 fps would change every player clip (130 clips) and needs your decision.
- **Existing 1.25x fault (not changed, report only)**: old player clips are longer than spec. idle 0.042 to 2.542 s (spec 2.0, so 2.5 s of motion); car_sit_drive, walk (1.292 s for 1.0) and the rest are the same. Cause: 30 fps keys (+1 frame) exported at 24 fps. Walk and run speeds may be tuned to this. Fixing it changes the player's speed and is the owner's call.
- **Signed angles at key frames** (relative to rest; X positive = forward, shin negative = knee back; confirmed in side views): ride_idle thigh_R 84, shin_R -88, forearm_R 50 (elbow flexes forward), upper_arm_R 40 (+58 added by the builder). ride_gallop thigh_R 82 (80 at 0.25 s), shin_R -90 (-92), forearm_R 60, spine -10, chest -8, head -6 (forward lean). ride_mount: thigh_R 0 to 40 to 75 to 84, shin_R 0 to -45 to -80 to -88; right upper arm 70 at the start (hand on the pommel). ride_dismount: thigh_R 84 to 60 (0.4 s) to 20 (0.8 s) to 0 (1.2 s); legs at 0 when standing. Mount end equals ride_idle frame 0 on every bone (test).
- **Failing assertion shown first**: with `GALLOP_THIGH_DEG = (0.0, 10.0)`, `ride_gallop_legs_grip_within_the_spec_angles` fails with "gallop thigh_R X 82.0 deg at 0.000 s". The band is restored to (70, 95).
- **Filmstrip (side, front and back views rendered at 480 by 560)**. The 8-frame sheets are `assets/models/_previews/human_player_ride_{idle,walk,trot,gallop,mount,dismount}.png`. Side and front and back of idle, gallop, mount (3 frames), trot, walk and dismount were viewed at `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/views/`. Descriptions: idle: seated upright, forearms forward with hands at belly height, knees forward with shins back (correct). gallop: clear forward lean, hands forward, knees bent. mount: standing on the left, right arm forward at about shoulder height, right knee lifts and bends correctly, ends seated. dismount: seated, right leg swings out, ends standing. Trot and walk: seated, small bob. Not checked: the mount arm height against a real pommel (horse not built yet).
- **Seat height for R52-07 (`riderSeatOffsetM`)**: the seated hips joint is 0.45 m below the standing hips (standing hips at 0.90 m above the feet), so the hips sit about 0.45 m above the floor line when the feet are down. In the side view the hips joint sits on the seat line. Suggested `riderSeatOffsetM` = 0.0 (hips joint on the saddle). R52-07 should confirm by a picture with the saddle.
- **Gallop lean**: the spec's "hips X +12 to +15" was not used. The lean comes from spine and chest (negative = forward, confirmed in the side view).
- **Gate (full run, final)**: clippy PASS, tests 2160 PASS (with the two shared lines). Scope FAIL: 7 paths outside `Files:`. The scope check reads the Files line from main and compares it literally, so the `(new)` and `(ONLY ...)` notes do not match any path. `human_player.glb` is not in the list. Unused FAIL: `humanoid::ride_anim` is not used until R52-07 wires it.
- **Not committed**: nothing outside the list above. No sounds, no baker run, no pack change.

## Gate report
- date: 2026-12-02
- base: main
- files changed (7): assets/models/characters/human_player.glb, game/tests/all/main.rs, game/tests/all/ride_clip_tests.rs, humanoid/src/lib.rs, humanoid/src/ride_anim.rs, tools/blender/characters/build_characters.py, tools/blender/characters/poses_ride.py
- tests passed: 2160
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
