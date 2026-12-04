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
(fill as R58-08 did: changed files, gate and build results, the models check, one line per picture, both `pen run:` outputs, perf line, old-save hashes before and after, FAULT list, NOT SEEN list)
