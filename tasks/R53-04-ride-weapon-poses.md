# R53-04: upper-body clips for shooting and swinging from the saddle (Blender + names)

Wave 1 (Blender + Rust names; compiles alone). Read first: `tasks/R53-common.md` (Upper-body pose), `tasks/R52-04-rider-clips.md` (Worker notes: how the R52 ride clips were built and checked), `tools/blender/characters/poses_ride.py` (the seated clips; copy its helpers and structure), `tools/blender/characters/poses_car.py` header (sign rules: thigh X positive = forward; shin X negative = knee back; forearm X positive = elbow forward), `tools/blender/characters/build_characters.py` (registration; the clip table near line 43 sets `FPS = 30` for characters: the riding clips must be 60 fps like R52, check how R52-04 set it), `humanoid/src/ride_anim.rs`, `humanoid/src/mask.rs` (lines 25-27: arm bone lists), `humanoid/src/posture.rs` (line 315 `apply_upper_body`: how a masked Aim layer is used).

Test: ride_weapon_clips

Files: tools/blender/characters/poses_ride_weapon.py (new), tools/blender/characters/preview_ride_weapon.py (new, picture script), tools/blender/characters/build_characters.py (registration lines only), humanoid/src/ride_anim.rs, game/tests/all/ride_weapon_clip_tests.rs (new), tasks/R53-04-ride-weapon-poses.md

## Goal
Two upper-body clips, played on the Upper mask over the seated riding pose, so the rider can shoot a pistol or swing a one-handed weapon while the horse moves: `ride_aim_pistol` (loop, 1.0 s) and `ride_swing_1h` (one shot, 0.6 s). Legs, hips and the reins stay with the riding clip.

## Do
1. `poses_ride_weapon.py`: two clip functions, joint keys on the UPPER body only (spine chest, neck, head, shoulders, arms, hands). Hips and legs are NOT keyed (the mask keeps them on the riding clip). Rules:
   - `ride_aim_pistol`: right arm raised forward to a one-hand pistol aim (right upper arm forward about 60 deg, elbow about 20 deg bent, wrist level); left arm held forward-low as a steady support, 1.0 s loop with a 0.04 s breathing sway. The torso stays upright. Write the exact degrees in the file header.
   - `ride_swing_1h`: a one-handed right-arm swing: windup 0.2 s with the arm back 50 deg, strike 0.2 s forward to 40 deg (the impact time at 0.3 s is noted in the file for R53-08), recover 0.2 s to rest. Left arm holds the reins. No leg change.
2. Frame rate 60, lengths measured in the baked output (the R52-04 check: count the frames in the baked clip and compare with `length_s * 60`).
3. `build_characters.py`: add the two clips to the registration list (the same way the R52 ride clips are added). Lines only; no other change to that file.
4. `humanoid/src/ride_anim.rs`: `pub const RIDE_AIM_PISTOL: &str = "ride_aim_pistol";`, `pub const RIDE_SWING_1H: &str = "ride_swing_1h";`, `pub enum RideUpperAction { None, AimPistol, Swing1h }` (Copy, PartialEq, Debug), `pub fn ride_upper_clip_for(action: RideUpperAction) -> Option<&'static str>` (None -> None; AimPistol -> the aim clip; Swing1h -> the swing clip). Keep the file under 300 lines.
5. `game/tests/all/ride_weapon_clip_tests.rs` (must be able to FAIL):
   - the two names and the `ride_upper_clip_for` mapping;
   - the baked `human_player.glb` (from `assets/models.pack` or the baked glb the R52-04 test reads; copy its loader) has both clips, at 60 fps, with lengths 1.0 s and 0.6 s within 0.02 s (fail on the 1.25x fault: the old player clips were 1.25x long);
   - no leg or hip key in either clip (the test reads the joint list of the clip; a leg key fails it).
6. Pictures (required, the lead looks too): `preview_ride_weapon.py` renders each clip at 4 frames (start, 1/3, 2/3, end) side view and 3/4 view into `/tmp/r53-pics/poses/`. Look at every picture. Report: the elbow and shoulder angles you see, any clipping through the horse body (the rider sits on the saddle; the arm must not pass through the neck), and any faults. Fix the pose and re-render until the arm reads as aimed or swung.
   - Blender only: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/preview_ride_weapon.py`.

## Required checks
- `tools/gate.sh --task tasks/R53-04-ride-weapon-poses.md` in the FOREGROUND until `GATE: PASS`.
- The bake is NOT run by this task (the lead runs bake #1 after wave 1). Tell the lead in Worker notes: the bake command and the two clip names.

## Do NOT touch
`humanoid/src/lib.rs` (lead adds nothing: `ride_anim.rs` already exists), `humanoid/src/posture.rs`, `humanoid/src/mask.rs`, `tools/blender/animals/*`, `assets/`, `data/`, `docs/`, `rotland/`, `game_*/`, `*/src/lib.rs`, `.commandcode/`, `model`.

## Worker notes
(filled by the helper: clip lengths measured, the build_characters.py lines added, the joint angles used in signed degrees, pictures seen, failing case, the bake command for the lead)
