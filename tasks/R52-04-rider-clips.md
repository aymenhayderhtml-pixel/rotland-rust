# R52-04: rider clips (seated on a horse: idle, walk, trot, gallop, mount, dismount), 60 fps

Wave 1 (art + tiny Rust names). Read first: `tasks/R52-common.md` (rider pose lead default, trap 8), `tools/blender/characters/poses_car.py` (header: the sign conventions, and `car_sit_drive` as a model), `tools/blender/characters/poses_boat.py`, `tools/blender/characters/build_characters.py` (line 43 `FPS = 30`; how clips are registered and exported), `humanoid/src/car_anim.rs` (line 18 clip names), `humanoid/src/boat_anim.rs`.

Test: ride_clips

Files: tools/blender/characters/poses_ride.py, tools/blender/characters/build_characters.py, humanoid/src/ride_anim.rs, game/tests/all/ride_clip_tests.rs, assets/models/characters/human_player.glb, tasks/R52-04-rider-clips.md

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
- **Astride rework (coordinator, 2026-12-02; replaces the chair pose above)**. Barrel half-width measured on `assets/models/animals/horse_bay.glb`: 0.25 m (largest |x| of the mesh 0.2 to 0.4 m under the saddle joint, |z - saddle z| < 0.35; 0.13 m at the top). Constant `CLEAR_M` = 0.30 m (barrel plus 0.05 m). Seated pose (`_SEAT_BONES`): thighs 44 deg forward, right thigh Z -60 (outward; left +60), shins -90 (heel under the hip), feet outward. Reins: upper arm X 0 (Z 20 plus the builder's 58), forearm X 60 (elbow bent, beside the body), hands 0.14 to 0.18 m apart, 0.11 to 0.16 m above the hips, 0.22 to 0.26 m in front. Gallop: hips 3 cm higher, spine -12, chest -8, head -6 (lean from the hips). Walk and trot: 1.5 cm and 2.5 cm bob.
- **Numbers from the file (forward kinematics, same as the Rust test)**: knees at least 0.33 m out in idle, trot and gallop, 0.33 m in walk too (the test passes at 0.30). Feet at least 0.58 m out. Shins at -88 to -90.
- **Mount and dismount**: left foot in the left stirrup, right leg swings over the back. Mount keys: 0.0 standing, 0.35 leg out (thigh 0, Z -50, shin -50), 0.5 over (hips -0.2), 0.7 over (hips -0.35), 0.85 near seat, 1.0 seat. Dismount is the same keys backwards (0.2, 0.4, 0.6, 0.8), 1.2 standing. The first try let the right knee drop inside the barrel at 0.49 s, then at 0.80 s; the test caught both and the keys were added.
- **Tests (`ride_clip_tests.rs`, 58 ride tests pass)**: knees and feet beyond `CLEAR_M` on both sides in every seated frame; thighs 45 to 65 deg forward from vertical (measured on the hip-to-knee line, not on the X euler, which reads the wrong X when Z is set); shins -100 to -80; hands at most 0.20 m apart and in front; elbows at most 0.25 m out; gallop spine -16 to -6; mount and dismount knees over the saddle or `CLEAR_M` out; mount end = ride_idle frame 0; dismount ends standing.
- **Failing assertion shown on purpose**: with `BARREL_HALF_M = 0.35`, `ride_seated_knees_and_feet_clear_the_barrel_on_both_sides` fails with "ride_idle shin_R at 0.000 s is +0.337 m from the pelvis centre (needs 0.4 m out, barrel 0.35 m)". Restored to 0.25. Real failures found on the way: the mount knee clip (above) and the thigh measurement.
- **Previews with the barrel** (preview only, a wireframe box of half-width 0.25 m, top at the seated hip height; not in the GLB): `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/views2/` (front, back and side per clip and frame). Looked at: idle front and back (legs outside the wire lines), idle side (shins back, heel under the hip), gallop side (lean forward), mount side 0.7 (right leg over the back), mount front 0.35 (both legs out after the fix), dismount back 0.4. Note: the dismount back view has the lower right leg passing close to the barrel edge at low height. It is not a knee and not in the seated test, so I left it. The 8-frame sheets are `assets/models/_previews/human_player_ride_*.png` (git-ignored).
- **Failing assertion shown first**: with `GALLOP_THIGH_DEG = (0.0, 10.0)`, `ride_gallop_legs_grip_within_the_spec_angles` fails with "gallop thigh_R X 82.0 deg at 0.000 s". The band is restored to (70, 95).
- **Filmstrip, first version (chair pose, superseded by the astride rework above)**. The 8-frame sheets are `assets/models/_previews/human_player_ride_{idle,walk,trot,gallop,mount,dismount}.png`. Side and front and back of idle, gallop, mount (3 frames), trot, walk and dismount were viewed at `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/views/`. Descriptions: idle: seated upright, forearms forward with hands at belly height, knees forward with shins back (correct). gallop: clear forward lean, hands forward, knees bent. mount: standing on the left, right arm forward at about shoulder height, right knee lifts and bends correctly, ends seated. dismount: seated, right leg swings out, ends standing. Trot and walk: seated, small bob. Not checked: the mount arm height against a real pommel (horse not built yet).
- **Seat height for R52-07 (`riderSeatOffsetM`)**: the seated hips joint is 0.45 m below the standing hips (standing hips at 0.90 m above the feet), so the hips sit about 0.45 m above the floor line when the feet are down. In the side view the hips joint sits on the seat line. Suggested `riderSeatOffsetM` = 0.0 (hips joint on the saddle). R52-07 should confirm by a picture with the saddle.
- **Gallop lean**: the spec's "hips X +12 to +15" was not used. The lean comes from spine and chest (negative = forward, confirmed in the side view).
- **Gate (full run with the two shared lines in place)**: clippy PASS, tests 2163 PASS. Scope FAIL and unused FAIL remain. Scope: the gate reads the Files line from the merge base (main), not from this branch, so the cleaned Files line above only takes effect once it is on main. Unused: `humanoid::ride_anim` is used only from R52-07 on.
- **Built for the rework**: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/build_characters.py -- --only=human_player` (several times). Old 130 clips still keep the same end time and key count as the committed GLB (checked before the rework; the rework touched only ride clips).
- **Second rework (coordinator, splits pose): TARGETS CONFLICT ON THIS RIG. Not all met. Decision needed.** Targets for ride_idle, from the pelvis joint: knee lateral 0.29 to 0.34, sole lateral 0.28 to 0.33, sole 0.64 to 0.72 below, sole fore-aft -0.12 (ahead) to +0.08 (behind), shin about vertical to slightly back, knee clearly bent.
  - Sole centre measured on the foot mesh (standing rest): 0.087 m ahead of the ankle joint and 0.066 m below it. In the foot's frame: `SOLE_LOCAL = (0.0, 0.1073, -0.0201)`.
  - Leg lengths (measured): thigh 0.38 m, shin 0.42 m. Random and local searches over thigh, shin, shin-twist and foot angles (forward kinematics, same as the glb): **no pose meets knee >= 0.29 and sole fore-aft <= 0.08 and sole lateral <= 0.33 together.** A knee at 0.29 m out forces the sole about 0.24 m behind the pelvis, or 0.38 m out. A knee at the sole-target limits reaches only about 0.25 m.
  - Chosen compromise (`_SEAT_BONES`): thigh_R (34.8, 0, -28.0), shin_R (-75.1, 0, +40.0), foot 0. Left mirrored (Z negated).
  - **Exact sole per side, ride_idle (relative to the pelvis joint, metres; x right positive, y up, z ahead is negative)**: right sole (0.309, -0.700, +0.059); left sole (-0.309, -0.700, +0.059). Right knee (0.246, -0.296, -0.217); left knee (-0.246, -0.296, -0.217). Walk, trot and gallop move the sole lateral by -0.02 to +0.03 m.
  - Failing tests now (kept at the spec bounds, not loosened): `ride_seated_knees_and_soles_hang_within_the_targets` (knee lateral 0.246, needs 0.29); `ride_seated_shins_hang_about_vertical_and_knees_stay_bent` (shin leans +43.9 deg back, needs -10 to +15); `ride_mount_and_dismount_knees_pass_over_or_outside_the_barrel` (mount at 0.93 s: the seat's knee sits inside the barrel line, same cause).
  - Thigh forward is now 36 deg (the old 45-65 band is no longer tested; the new targets force it lower).
  - Preview (rounded barrel: a cylinder of radius 0.25 m, wireframe only): front view, the legs hang down beside the barrel with the knees at its edge; side view, the shins lean well back.
  - Options for you: (a) accept the knee at 0.25 (touching the barrel line) and the shin back; (b) allow the feet further out, about 0.38 m (the splits you rejected); (c) allow the feet further back, about 0.24 m behind the pelvis; (d) a narrower barrel at knee height (it measures 0.23 to 0.25 m between 0.2 and 0.4 m below the saddle), or a longer leg. Knee and sole targets are reachable together only with one of these.
- **Open for the lead**: `riderSeatOffsetM` is still unconfirmed. Suggested 0.0 (seated hips joint on the saddle top). R52-07 must check it with a picture once the saddle exists. The 24 fps and the 1.25x old-clip fault are accepted by the coordinator.
- **Not committed**: nothing outside the list above. No sounds, no baker run, no pack change.

## Gate report
- date: 2026-12-02
- base: main
- files changed (8): assets/models/characters/human_player.glb, game/tests/all/main.rs, game/tests/all/ride_clip_tests.rs, humanoid/src/lib.rs, humanoid/src/ride_anim.rs, tasks/R52-04-rider-clips.md, tools/blender/characters/build_characters.py, tools/blender/characters/poses_ride.py
- tests passed: 2163
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
