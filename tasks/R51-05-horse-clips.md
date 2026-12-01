# R51-05: horse animation clips, filmstrips, ground & no-slide checks

Wave 2 (needs R51-01 merged; runs in parallel with R51-06a). Read first: `tasks/R51-common.md`, `tools/blender/animals/{wild_poses,build_wild}.py`, `humanoid/src/boat_anim_tests.rs`.

Test: horse_clip

Files: tools/blender/animals/horse_poses.py, tools/blender/animals/build_horse.py, assets/models/animals/horse_bay.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests.rs, tasks/R51-05-horse-clips.md, tools/blender/animals/horse_ik.py, tools/blender/animals/horse_gaits.py, tools/blender/animals/horse_clip_keys.py, game/tests/all/horse_clip_tests/mod.rs, game/tests/all/horse_clip_tests/glb.rs, game/tests/all/horse_clip_tests/graze.rs, game/tests/all/horse_clip_tests/gait.rs, game/tests/all/horse_clip_tests/rear_die.rs, game/tests/all/horse_clip_tests.rs

## Goal
Author the 8 horse clips (`idle`, `graze`, `walk`, `trot`, `gallop`, `rear`, `hurt`, `die`) at 60 fps (proving no 1.25x length bug), keep hooves on the ground without sinking or sliding at each gait's speed in `data/horse.json`, export all 4 coats, render 8-frame filmstrips, and verify in Rust `.glb` tests.

## Do
1. `horse_poses.py` (`FPS = 60`, keyed every frame):
   - `idle` (2.0 s loop): calm breathing, subtle weight shift, ear flick, tail swish.
   - `graze` (3.0 s loop): arched neck & head down to ground (`z >= 0`), soft jaw chew, tail flick.
   - `walk` (1.0 s loop, matches `walkSpeedMps` 1.6 m/s): 4-beat lateral walk; planted hooves stay at `z ~ 0.0` during stance and sweep back by ~1.6 m/s * stance_dt so hooves do not slide.
   - `trot` (0.7 s loop, matches `trotSpeedMps` 4.0 m/s): diagonal pairs (FL+BR, FR+BL); stance hooves at `z ~ 0.0`, stride ~2.8 m.
   - `gallop` (0.5 s loop, matches `gallopSpeedMps` 9.0 m/s): asymmetrical 3-beat/suspension gallop; body lift on suspension, hooves clear `z >= 0`.
   - `rear` (0.9 s once): front hooves lift high, neck arches, body pitches back on hind legs, lands smoothly back on all 4 hooves by 0.9 s.
   - `hurt` (0.5 s once): head flinch, shoulder recoil, returns to rest.
   - `die` (1.2 s once): collapses onto side and holds final pose; lowest vertex `z >= 0.0`.
2. `build_horse.py`: ensure `scene.render.fps = horse_poses.FPS` (60) and `fps_base = 1.0` before exporting all 4 `.glb`s. Run `_ground_check` per clip (`min >= -0.001 m`) and render 8-frame filmstrips (`assets/models/_previews/horse_bay_<clip>.png`). Combine all 8 strips into `/tmp/r51-pics/horse_clips.jpg` via `tools/pic_sheet.py`.
3. `game/tests/all/horse_clip_tests.rs`: parse each `assets/models/animals/horse_*.glb` directly (matching `humanoid/src/boat_anim_tests.rs` GLB reader):
   - All 4 `.glb`s contain all 8 clips and the `saddle` joint.
   - Every clip's GLB duration matches `data/horse.json` / table within `0.02 s` (proves NO 1.25x export scaling).
   - Loop clips (`idle`, `graze`, `walk`, `trot`, `gallop`) close cleanly (first pose vs last pose within tolerance).
   - Stance check: during `walk` and `trot`, `paw_FL` lowest height hits ground (`0.00..0.15 m`, never < `-0.02 m` underground and never floating > `0.15 m` all clip) and moves backward during stance at matching gait speed without sliding.

## Shared lines (revert before commit; list in Worker notes)
- `game/tests/all/main.rs`: `mod horse_clip_tests;`

## Required checks
- Run `flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py`; look at `/tmp/r51-pics/horse_clips.jpg` and write one line per clip in Worker notes.
- `tools/gate.sh --task tasks/R51-05-horse-clips.md` in FOREGROUND -> `GATE: PASS`.

## Do NOT touch
`tools/blender/animals/horse_rig.py`, `horse_mesh.py`, `docs/ANIMAL_CONTRACT.md`, `data/horse.json`, `rotland/`, `world/`, `game_world/`, `assets/models.pack`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Check ALL FOUR hooves in walk and trot, not just `paw_FL`: lowest point of each hoof's mesh (not only its bone) within -0.02..0.03 m while planted, and less than 0.10 m slide per stance at the clip's gait speed. Gallop: no hoof below -0.02 m, and every hoof touches the ground once per stride.
- The clip lengths come from the table in `R51-common.md` (they are not in `data/horse.json`); the gait speeds come from `data/horse.json`.
- Look at every filmstrip for torn joints (LEAD FIXES 7), legs bending the wrong way (knees fold the front legs back, hocks point backward), a stiff neck, and grazing that doesn't reach the grass. If the MODEL has to change to fix something, don't edit it: describe it in Worker notes.
- A test that passes doesn't prove the motion looks natural. Your notes need one honest line per clip.
- **Spine limit (measured by R51-01, `/tmp/r51-pics/horse_spine.jpg`):** `spine` and `chest` may each pitch at most 3 degrees from rest in every clip, because bigger bends show ridges along the back. Pitch or roll the whole body (`root`/`hips`) for `rear`, `gallop` and `die`, and use the neck and legs for the rest. Add a test that reads each `.glb` and fails if any keyframe goes past 3 degrees.

## Worker notes

## Gate report
- date: 2026-12-01
- base: main
- files changed (15): assets/models/animals/horse_bay.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests/gait.rs, game/tests/all/horse_clip_tests/glb.rs, game/tests/all/horse_clip_tests/graze.rs, game/tests/all/horse_clip_tests/mod.rs, game/tests/all/horse_clip_tests/rear_die.rs, tasks/R51-05-horse-clips.md, tools/blender/animals/build_horse.py, tools/blender/animals/horse_clip_keys.py, tools/blender/animals/horse_gaits.py, tools/blender/animals/horse_ik.py, tools/blender/animals/horse_poses.py
- tests passed: 2031
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)

## Worker notes (rework 5: knees and hocks bending the wrong way, gallop only, 2026-12-01)
- REAL CAUSE: `GALLOP_KNEE_HINT`. The leg solver picked whichever of the two knee solutions lay nearest a hint point, so in some frames it chose the other branch, and the front cannon turned forward and the hind cannon turned backward (signed bend, side view: FL -56.9..+47.3, FR -58.1..+60.7, BL -70.6..+93.5, BR -57.6..+95.8). With the hints removed, the same frames give FL -57.7..-13.9 / FR -60.7..-2.1 (front, folds back) and BL 35.2..93.5 / BR 21.0..95.8 (hind, cannon forward). Hints removed from `horse_gaits.py` and `horse_ik.py`; the rest-side rule picks the correct branch (its bend sign never changes).
- Signed-bend test (new, `horse_clip_knees_fold_back_and_hocks_fold_forward_in_every_frame`): every clip except die, every coat, every frame: front <= +2 deg, hind >= -2 deg (rest: front -2.7, hind +24.7). Before: gallop failed on all four coats with the numbers above; the other six clips pass on all four coats.
- Gallop, after: FL -2.4 (frame 5), FR -7.1 (frame 16), BL +3.5 (frame 0), BR +6.1 (frame 2) (min/max over all frames, all coats). The other six clips unchanged.
- Die (new test `horse_clip_die_knees_fold_back_and_hocks_fold_forward`, using the lower bone's rotation relative to rest about its own X axis; calibrated against the side view: the local value equals the side bend minus each leg's rest offset): front knee max +0.0, hock min +0.0 (never wrong way). Die passes; die unchanged.
- Gallop geometry (swing paths): front lift 0.20 m (peak phase 0.20), hind lift 0.25 m (peak phase 0.60), cosine tilt 0.4, front sweep centre +0.06 m, hind sweep centre +0.145 m (was -0.12). Hind reach now 0.45-0.5 m (was 0.65 m; the thigh tilt is set by the back reach). Hind stance moved forward so the post-lift overshoot stays near 0.45-0.50 m.
- Limits (after, gallop): front upper bone FL 57.0 / FR 57.6 deg (limit 55: FAIL, frame 2 / frame 5). Hind upper BL 55.5 / BR 54.1 deg (limit 55: BL FAIL by 0.5). Front reach FL 0.681, FR 0.657 m (>= 0.60, pass). Hind reach BL 0.453, BR 0.504 m (>= 0.45, pass). Knee/hock angle (min) FL 100.9, FR 99.4, BL 83.x, BR (>= 75, pass). Hoof below knee: max -0.181 m (pass). Trailing hoof 0.291 m (<= 0.45, pass); highest hoof (<= 0.65, pass). Hoof speed change max 2.60 m/s per frame (2.7, pass). Chest up-and-down 0.091 m, hips 0.149 m (0.16, pass). Root range 0.096 m (0.12, pass); mean root in the air +0.018 m vs on the ground -0.026 m (pass). Rock +-5.00 deg, neck swing 10 deg (pass). Tuck (all four in one air frame, forward/back from each joint): best 0.540 m (<= 0.50: FAIL, frame 21, front right 0.54 m while the other three hooves are in the air).
- Root height by phase (glb, 0.00 / 0.20 / 0.27 / 0.40 / 0.50 / 0.60 / 0.70 / 0.80 / 0.90): +0.000 / -0.038 / -0.040 / -0.024 / 0.000 / +0.024 / +0.038 / +0.038 / +0.024 (identical to 7dc988c, the accepted body curve).
- Pictures: `clip_gallop.jpg` and `clip3q_gallop.jpg` (12 frames each, same camera for every frame, whole horse in frame); `gallop_bones.jpg` (the same 12 side frames, bone lines per leg: upper, cannon, hoof tip; FL red, FR orange, BL blue, BR green). Bend direction checked by eye in all 12 frames and by the test in every frame.
- Other seven clips: keys identical to 7dc988c on all four coats (max value difference 0.000000). (The comparison script's text says f4d1c8f; the base file was 7dc988c.) Die: no change.
- Gate: with shared line, clippy PASS; only 2 tests fail in the whole suite (the two gallop limits above). Without the line: clippy PASS, 2031 pass, scope FAILS only on the new files.
- Not done / weak: the front upper bone and the all-four tuck are geometric conflicts with the reach limits (the front stretch needs a near-straight leg, which raises the knee's forward bulge; the tuck needs the front hoof within 0.50 m of its shoulder while the hind legs are far back). Left failing as asked.

