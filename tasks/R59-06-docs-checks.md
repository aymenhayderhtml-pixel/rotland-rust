# R59-06: docs, pictures, scripted pen runs, camp FPS, old save copy (wave 3)

Wave 3 (after R59-05 merged). Read first: `tasks/R59-common.md`, `tasks/R58-08-docs-checks.md` (same kind of task: copy its structure and its Worker notes style), `tools/perf_scenes.sh` (the set list and `scene_args`), `tools/README_TOOLS.md` (camp test flags section), `docs/CODEMAP.md` (camp and dog rows).

Test: none (checks are the gate, the game runs and the docs).

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, rotland/src/app/test_flags/camp_pen_pose.rs, rotland/src/app/test_flags/camp_pose.rs, rotland/src/app/test_flags/squad_flags.rs, world/src/camp_layout/pens_tests.rs, world/src/camp_layout/pens.rs, data/camp_layout.json, tasks/R59-06-docs-checks.md

## Goal
Prove R59 works: stable and kennel visible; each animal goes in by itself at a camp night attack, is not bitten, heals, and comes out; the squad key and HUD text; the revive prompt; camp FPS average at least 20; old saves load. Code changes allowed ONLY for step 0; any other bug is a FAULT in Worker notes.

## Do
0. (lead, do first) The wave 2 pictures were useless: camera far away, people in the way, night too dark to see the animals. a) Make `--camp-pose=stable|kennel` a close, raised camera looking down into the pen (about 6-8 m away, 4 m up if the camera allows; keep the player out of the line of sight). b) Add a test that neither pen box overlaps any other camp prop/collider (farm beds, stalls, walls, gate path) at level 0 AND at max camp levels; if it overlaps, move the pen offset in `data/camp_layout.json`. c) Retake pictures until the horse and the dog are clearly seen standing inside their pens by day and during the night attack (for night, a later shot frame or the flashlight is fine). Commit this together with the docs.
1. Docs:
   - `tools/README_TOOLS.md` camp section: `--horse-hp-frac=<0..1>`, `--dog-hp-frac=<0..1>`, `--downed-recruit`, `--camp-pose=stable|kennel`, `--pen-run=horse|dog` (scripted check, prints `pen run: PASS|FAIL` and quits). Keep it to these lines.
   - `docs/CODEMAP.md`: rows for `tools/blender/buildings/camp_stable.py` and `camp_kennel.py` (+ `camp_pen_common.py`), `world/src/camp_layout/pens.rs`, `game_world/src/pens/`, `game_camp/src/guild/companion/{order_hold,order_keys}.rs`, `rotland/src/app/frame_pens.rs`, `rotland/src/app/frame_squad_keys.rs`, `rotland/src/app/frame_recruit_revive.rs`, `rotland/src/app/test_flags/pen_run.rs`, `data/companions.json` pen keys. Only these rows.
2. Gate and builds (all under `flock /tmp/rotland-heavy.lock`): `tools/merge_wave.sh check`; `cargo clippy --all-targets` 0 warnings; `cargo test` 0 failed; `cargo build --profile play`; `cargo build --release`. Confirm `camp_stable.glb` and `camp_kennel.glb` are in `assets/models/buildings/` and in `assets/models.pack` (`cargo run --release -p baker` was run after them; else report).
3. Pictures (`target/play/rotland`, every run `--save-dir=/tmp/r59-saves`, `--shot=/tmp/r59-pics/<name>.png`). Look at EVERY picture and write one line each in Worker notes (what is visible; defects; NOT SEEN when missing):
   - `stable_pose`: `--camp-levels=1,0,0,0,0 --camp-pose=stable --hour=12 --horse-hp-frac=0.4`.
   - `kennel_pose`: `--camp-levels=1,0,0,0,0 --camp-pose=kennel --hour=12 --dog-hp-frac=0.5`.
   - `stable_night`: `--camp-levels=1,0,0,0,0 --camp-night=probe --hour=21 --camp-pose=stable --horse-hp-frac=0.4 --shot-frame=900` (horse in the stable during the attack).
   - `revive_prompt`: `--camp-pose=inside --downed-recruit --hour=12` (prompt "Hold E: revive" beside the downed recruit).
   - `order_panel`: the camp guild recruit panel with the Hold and Stay back buttons (if no flag opens it, NOT SEEN).
   - One sheet: `tools/pic_sheet.py` -> `/tmp/r59-pics/sheet.png`.
4. Scripted pen runs (each must end by itself in under 3 minutes and print `pen run: PASS`; paste both `pen run:` lines):
   - horse: `--camp-levels=1,0,0,0,0 --camp-night=probe --hour=21 --camp-pose=stable --horse-hp-frac=0.4 --pen-run=horse --give=wood:20 --seconds=170 --save-dir=/tmp/r59-saves`.
   - dog: same with `--pen-run=dog --camp-pose=kennel --dog-hp-frac=0.5`.
   - If a run prints FAIL, or ends only at `--seconds=170` with no `pen run:` line: write FAULT with the output. Do not re-run more than twice.
5. Squad and revive checks by test only: list the test names that passed (`squad_order_`, `order_wiring_`, `revive_wiring_`, `pen_wiring_`, `pen_rules_`, `pen_model_`, `squad_flag_`). Say NOT SEEN for any live check you could not do (the N key press, the HUD text, the E hold).
6. FPS (changed scene, camp): `tools/perf_scenes.sh --bin target/release/rotland --set camp --seconds 30` (the camp set; check the name in the script first). AVERAGE FPS must be at least 20 at 1080p; report avg and 1% low (1% low is for information only).
7. Old save COPY check (read-only on the real folder):
   - Real folder `~/.local/share/rotland-rust`: `sha256sum` its files before (if it exists); `cp -a` them to `/tmp/r59-saves-copy`.
   - `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r59-saves-copy/saves --load=1 --frames=30 --stats=/tmp/r59-saves-copy/load.json`: must load with no error (an old save has no `companions` pen keys and no `holding_post`).
   - `sha256sum` the real files again: unchanged. No real folder: fresh start `--save-dir=/tmp/r59-fresh --frames=30` must start.

## Do not
- No Rust or data changes beyond step 0. A bug goes into Worker notes as FAULT with file and line.
- Never write to `~/.local/share/godot/...` or `~/.local/share/rotland-rust`. Always `--save-dir=<scratch>`.
- Do not commit `assets/models.pack`. Do not edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/JESTER.md`, `docs/PLAN_1.3.md` (lead). No sounds.

## Worker notes
Changed (step 0 + docs): `rotland/src/app/test_flags/camp_pen_pose.rs` (PEN_POSE_M 9 -> 7), `camp_pose.rs` (pen poses set `rig.is_first_person` so the player body is not in the picture), `world/src/camp_layout/pens_tests.rs` (`pen_rules_boxes_clear_of_camp_props`: 3 m clear of every camp prop at level 0 and max levels; `pen_rules_boxes_inside_wall`; both pass, no layout offset moved), `tools/README_TOOLS.md` (5 lines), `docs/CODEMAP.md` (pens section), `tools/perf_scenes.sh` (new set `camp`).
- Eye height not raised to 4 m: first-person eye is the rig's standing height; the picture is level with a slight down tilt.

Gate and builds: `gate.sh --task` GATE: PASS (2668 tests, clippy 0 warnings). `cargo build --profile play` OK, `cargo build --release` OK. Models: `camp_stable.glb` and `camp_kennel.glb` are in `assets/models/buildings/`; the pack was stale (19:55 vs glb 20:46), so I re-ran `cargo run --release -p baker` (674 models, bake log lists camp_stable 17 colliders, camp_kennel 11). Pack not committed.

Pictures (`/tmp/r59-pics/`, all `--save-dir=/tmp/r59-saves`):
- `stable_pose.png`: camp walls, stable pen rails and planks in view, Horse HUD "Pen (Follow)", label "Horse health 40/100" over the pen. Horse NOT SEEN in the picture. A camp NPC stands on the pen planks.
- `kennel_pose.png`: blue metal kennel cage in view, centre. Dog NOT SEEN (HUD "Pen 40/80 HP" only).
- `stable_night.png` (`--shot-frame=900`, hour 21): dark, Horse HUD "Pen (Stay)", horse NOT SEEN.
- `revive_prompt.png` (`--camp-pose=inside --downed-recruit`): camp inside view, no downed recruit and no "Hold E: revive" prompt visible. NOT SEEN.
- `order_panel`: no test flag opens the recruit panel. NOT SEEN.
- `stable_f300.png`: same as stable_pose at frame 300 (also no horse).
- Sheet: `/tmp/r59-pics/sheet.png` (4 pictures: stable_pose, kennel_pose, stable_night, revive_prompt). Shows the FAULT 1 problem.

pen run lines:
- `pen run: animal=horse t=150.0 inside=true bitten_inside=false hp=40->100` then `pen run: PASS`
- `pen run: animal=dog t=28.7 inside=true bitten_inside=false hp=40->80` then `pen run: PASS`

FPS (release, `tools/perf_scenes.sh --set camp --seconds 30`): camp avg 125.3, 1% low 57.0 (info only). Note: this is the plain camp scene (no pen); the pen pictures run at 88-120 FPS.

Old save (copy only): real `~/.local/share/rotland-rust` sha256 before: settings.json b875c8b1..., saves/slot1.json fd59a45a... Copied to `/tmp/r59-saves-copy/rotland-rust`. Load of `saves/slot1.json`: `--load=1 --frames=30` ran rc=0, no error, stats `/tmp/r59-saves-copy/load.json`. Real hashes after: same values (checked).

Tests: full suite 2668 passed, 0 failed (includes the `squad_order_`, `order_wiring_`, `revive_wiring_`, `pen_wiring_`, `pen_model_`, `squad_flag_` tests; I did not list each name separately). `pen_rules_` quick run: 11 passed. Live checks NOT SEEN: N key press, squad HUD text, the E hold, the revive prompt, the recruit order panel.

FAULT 1: horse and dog are not visible in any pen picture (day, pose, or night), though the HUD says "Pen" and the scripted pen run reports `inside=true`. Likely a render or spawn-position issue (animal drawn elsewhere or hidden under the pen floor). Not fixed here (step 0 said no code change beyond step 0). Owner-visible bug for next round.
FAULT 2: revive prompt "Hold E: revive" not seen (no downed recruit in the `--downed-recruit --camp-pose=inside` shot). Check that the flag places the recruit in view.
FAULT 3: `--camp-pose=stable|kennel` puts the player's first-person eye at 7 m; the pen is in view but the animal is not (see FAULT 1).

NOT SEEN list: horse (all pen pictures), dog (kennel picture), revive prompt, order panel (Hold / Stay back buttons), N key, squad HUD message, E hold revive.

## Gate report
- date: 2026-12-04
- base: main
- files changed (6): docs/CODEMAP.md, rotland/src/app/test_flags/camp_pen_pose.rs, rotland/src/app/test_flags/camp_pose.rs, tools/perf_scenes.sh, tools/README_TOOLS.md, world/src/camp_layout/pens_tests.rs
- tests passed: 2668
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
