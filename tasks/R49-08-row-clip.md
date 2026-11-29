# R49-08: rowing clip for the seated player (Blender pose), baked

Wave 1. Read first: `tasks/R49-common.md`, `AGENTS.md`, the `blender-art` skill rules. Blender only via `flock /tmp/rotland-blender.lock blender -b --python <script>`.

Files: tools/blender/characters/poses_boat.py (new), the ONE place that lists pose files for the character build (find it; add one line), humanoid/src/boat_anim.rs (new), humanoid/src/boat_anim_tests.rs (new), tasks/R49-08-row-clip.md

## Goal
The owner asked for a real "sit + row" animation (not the car steering pose). Make one looping clip `boat_row` that R49-06b plays while rowing.

## Read first
- `tools/blender/characters/poses_car.py` (clip dict format: `length`, `loop`, `frames` {time: {bone: rot or {rot, loc}}}); copy `car_sit_drive` hips/legs (seated, hips -0.45) as the base.
- Find how pose files become clips in the character `.glb` / models.pack (grep `poses_car` in `tools/blender/` and `baker/`). Register `poses_boat.py` the same way. Write the path in Worker notes.
- `humanoid/src/car_anim.rs:17-18` and `humanoid/src/car_anim_tests.rs:33-47` (the clip-name test pattern).

## The clip `boat_row` (2.0 s loop, `// new: DECISIONS 2026-11-29 (R49-08 row clip)`)
Seated facing the stern (rowers face backwards; the code will place the player that way), legs bent, feet braced.
- 0.0 s catch: torso leans forward ~25 deg, arms straight forward at chest height, hands together as if gripping two oar handles ~0.5 m in front.
- 0.8 s drive end: torso leans back ~15 deg, elbows bent and pulled back past the ribs, hands at the lower chest.
- 1.0-2.0 s recovery: hands drop slightly and push forward, torso returns to the catch (back at 2.0 = same as 0.0).
- Small head nod with the stroke. Both arms mirror each other.

## Code
`humanoid/src/boat_anim.rs`: `pub const BOAT_ROW_CLIP: &str = "boat_row";` plus doc comment. Test in `boat_anim_tests.rs`: the clip name exists in `poses_boat.py` (copy the car test). Lib line `pub mod boat_anim;` in `humanoid/src/lib.rs`: add for the gate, revert, list in Worker notes.

## Build and check
1. Rebuild the character model(s) with the existing build script that runs the pose files (find it). Render 3 pictures of the character at 0.0, 0.8, 1.4 s of `boat_row` (side view) to `/tmp/r49-row/`. LOOK at them with Read; one line each in Worker notes. Arms must not go through the body.
2. Bake check: `flock /tmp/rotland-heavy.lock cargo run --release -p baker`; confirm the clip is in the output (paste the line). Do not commit `assets/models.pack`.
3. `tools/gate.sh --task tasks/R49-08-row-clip.md` until `GATE: PASS`. Commit only your files.

## Worker notes
- Branch: worktree-agent-abd2aa9c6b289cc84. Picture folder: `/tmp/r49-row/` (row_0.0.png, row_0.8.png, row_1.4.png, side view, 640 px). Contact sheet: `assets/models/_previews/human_player_boat_row.png` (ignored by git).
- Pose file: `tools/blender/characters/poses_boat.py` (new, clip `boat_row`, 2.0 s loop, keys 0.0 / 0.8 / 1.0 / 1.4 / 2.0; 2.0 = 0.0).
- Registration: `tools/blender/characters/poses.py` (the one index): added `from poses_boat import CLIPS as _BOAT` and `**_BOAT` in `PLAYER_ONLY_CLIPS` (player only, like `_CAR`). NOT in the Files line above: gate scope FAILs on it. Lead: add `tools/blender/characters/poses.py` to Files, or accept it.
- Build: `blender -b --python tools/blender/characters/build_characters.py -- --only=human_player` (under the blender lock). Rebuilt `assets/models/characters/human_player.glb` (tracked, 3050 tris, budget 5000 OK). Not in Files line: scope FAIL. Commit it so the game gets the clip (lead: say if you want it rebuilt on main instead).
- Pictures, my reading (LOOK done): 0.0 catch: torso leans forward, both arms straight out in front at chest height, clear of the body. 0.8 drive end: torso upright/slightly back, elbows at the flanks, hands at the lower chest, no arm through the body. 1.4 recovery: arms forward and low, torso almost upright (lean is less than the brief's -12 deg reads). The contact sheet at 200 px was too small to judge the arms, so the 640 px side pictures were made with a one-off script (scratch only, not in the repo).
- Bake: `flock /tmp/rotland-heavy.lock cargo run --release -p baker` finished OK, `wrote 652 models to assets/models.pack`. The baker prints only clip counts, so the line reads `human_player ... 129 clips` (it includes boat_row; the side-view script loaded the `boat_row` action from the glb and failed if it was missing). `assets/models.pack` not committed (git-ignored).
- Code: `humanoid/src/boat_anim.rs` (`BOAT_ROW_CLIP`), `humanoid/src/boat_anim_tests.rs` (2 tests: clip name in poses_boat.py, 2.0 s loop). Gate test run: `test: PASS (1770 passed)`, `clippy: PASS`.
- Shared line for the gate, now reverted: `humanoid/src/lib.rs` `pub mod boat_anim;` and `#[cfg(test)] mod boat_anim_tests;` (before `pub mod car_anim;`). Lead adds these two lines at merge (the tests do not run without them).
- Gate result: `GATE: FAIL (checks)`, only the scope check fails. Its 7 items: the glb, poses.py, and humanoid/src/lib.rs (the shared line, reverted) are outside Files:; render_boat_row_side.py was removed from the repo after the report and is the only other extra file. Test and clippy both pass. I did not widen Files: myself.
- Open question: should the Files: line name `tools/blender/characters/poses.py` and `assets/models/characters/human_player.glb`? I left the task's Files: line unchanged.
- `poses.py` also gets a line that the R49-08 brief calls the "ONE place"; that matches the grep for `poses_car` (only `poses.py` imports it).

## Gate report
- date: 2026-11-29
- base: main
- files changed (7): assets/models/characters/human_player.glb, humanoid/src/boat_anim.rs, humanoid/src/boat_anim_tests.rs, humanoid/src/lib.rs, tools/blender/characters/poses_boat.py, tools/blender/characters/poses.py, tools/blender/characters/render_boat_row_side.py
- tests passed: 1770
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
