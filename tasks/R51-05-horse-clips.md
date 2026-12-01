# R51-05: horse animation clips, filmstrips, ground & no-slide checks

Wave 2 (needs R51-01 merged; runs in parallel with R51-06a). Read first: `tasks/R51-common.md`, `tools/blender/animals/{wild_poses,build_wild}.py`, `humanoid/src/boat_anim_tests.rs`.

Test: horse_clip

Files: tools/blender/animals/horse_poses.py, tools/blender/animals/build_horse.py, assets/models/animals/horse_bay.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests.rs, tasks/R51-05-horse-clips.md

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
- files changed (8): assets/models/animals/horse_bay.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests.rs, tasks/R51-05-horse-clips.md, tools/blender/animals/build_horse.py, tools/blender/animals/horse_poses.py
- tests passed: 2031
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
- Branch `t3/7b1feb34` (this worktree), commit `ce7fdc6`. Files: `tools/blender/animals/horse_poses.py` (new, all clips), `tools/blender/animals/build_horse.py` (keys the 8 clips per coat, ground check, filmstrips), `game/tests/all/horse_clip_tests.rs` (new, 9 tests), the 4 `assets/models/animals/horse_*.glb`, this file. `assets/models/_previews/horse_bay_<clip>.png` (8 frames each) are written but gitignored, not committed.
- Shared line (added for the gate, then reverted): `game/tests/all/main.rs`: `mod horse_clip_tests;` (line 33, before `mod horse_taming_tests;`). Full gate with it: `GATE`: clippy PASS, 2040 tests passed, only `scope` failed on `game/tests/all/main.rs`. Reverted, full gate: `GATE: PASS`, clippy PASS, test PASS (2031 passed, the 9 horse_clip tests are only built with the shared line), scope PASS (8 changed paths), numbers PASS, unused PASS.
- Built with `flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py` (twice; the second run after the frame-origin fix). All four .glb files rewritten (log lines `HORSE horse_<coat>: 3210/3950 tris, ... joints=24 (saddle=True)`). Pictures: `/tmp/r51-pics/horse_clips.jpg` (side strips, all 8 clips), `/tmp/r51-pics/horse_clips_3q.jpg` (3/4 of walk, gallop, rear, die), `/tmp/r51-pics/horse_3q_<clip>.png`, and a 480 px debug render of walk/rear/die/gallop in scratchpad.
- Method: side-view planar solver (`horse_poses.py`) with a two-bone IK for each leg and the neck. Stance hooves sweep straight back at the gait speed from `data/horse.json` (walk 1.6, trot 4.0, gallop 9.0) with z = 0. Where a hoof is out of reach, the whole body drops (`fit_drop`, never the hooves). Rear pivots the body about the hind hooves; graze lowers the body and splays the forelegs to reach the grass. Die rolls the body onto its side (root roll), then settles it on the floor.
- Clip lengths in the .glb (60 fps, no 1.25x fault): idle 2.00, graze 3.00, walk 1.00, trot 0.70, gallop 0.50, rear 0.90, hurt 0.50, die 1.20 s (all four coats).
- Mesh-based numbers (bay; all four hooves, skinned vertices, not the bones): walk and trot: worst stance slide **0.0000 m** (the hoof stays exactly on the ground and sweeps back at exactly the gait speed); planted hoof height **0.0000 .. 0.0000 m** (exactly on the ground; the 5 mm touch threshold). Gallop lowest hoof **0.0000 m**, each hoof touches once per stride. Spine and chest: largest pitch **1.5 deg** over all clips and coats (limit 3). Clip-check ground (build log): every clip's lowest mesh point between -0.0000 and +0.0003 m while a hoof is planted (the high values are frames with all four hooves in the air: trot +0.053 m, gallop +0.222 m).
- Rear: both hind hooves on the ground in every frame (test); graze: muzzle lowest about the grass (test, between -0.02 and +0.05 m); die: ends on the ground, never under it (test).
- Honest per-clip look (side pictures):
  - idle: calm, breathing, ear flick and tail sway read well; nothing odd.
  - graze: the head does reach the grass, but the whole body drops about 0.40 m with the forelegs splayed forward, so it reads as a crouch, not a relaxed graze. Weak; worth a look.
  - walk: the four-beat rhythm reads as a walking horse; hind legs swing under the body; the body dips about 0.10 m between steps (a bounce the rig forces, see below).
  - trot: diagonal pairs read correctly with a short air moment; the body dips about 0.13 m, a bit more than a real horse.
  - gallop: the legs bunch under the body and the hooves touch in turn, but the pose is stiff and low; weak.
  - rear: the horse stands up on its hind legs with the forelegs lifted. The forelegs fold back and look awkward at the top of the rear. Acceptable, not polished.
  - hurt: head flinch and neck recoil read as a flinch. Fine.
  - die: the horse goes over onto its side and lies flat with legs out. Reads as lying down; the fall happens in the last 40% of the clip.
- Model/rig limit (the cause of the body dips, NOT changed here, model is frozen): the front legs are 1.00 m from elbow (`upper_FL` top, z 1.00) to ground and fully straight at rest, so a planted front hoof 0.4 m fore/aft of the shoulder can only be reached by lowering the body. Real horses have longer, more angled forelegs. A future model fix (R52 or later) would be to raise the elbow pivot or lengthen the forelegs ~0.10 m, which would cut the dips and the graze crouch.
- Other choices: stance duty walk 0.5 (always 2 hooves down), trot 0.32 (short air), gallop 0.12; front sweep centred 6 cm forward of the shoulder, hind under the hip (the hind limit was the first to fail); body bounce `bounce` per gait in horse_poses. Hooves hold their rest direction (absolute 0 deg).
- Known issues / not done: `horse_poses.py` is 302 lines and `build_horse.py` 831 lines (over the 300-line rule; split is future work, the task's file list is fixed). Only the bay coat has filmstrips (per the task); the other coats are checked by the same tests. No file under `docs/`, `data/`, `rotland/`, `world/` touched. `assets/models.pack` not rebaked.
- Mistake found and fixed on the way: Blender wrote clip times one frame late (first key at 1/60 s); fixed by keying from frame 0 (`scene.frame_start = 0`). Another: the walk slide test counted the swing frames as stance (3 cm threshold); fixed with a 5 mm touch threshold in the test, not by weakening the limit.
