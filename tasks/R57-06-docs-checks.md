# R57-06: docs, round pictures, FPS, old save copy (wave 3)

Wave 3 (after wave 2 merged). Read first: `tasks/R57-common.md`, `tasks/R56-07-docs-checks.md` (the same kind of task; copy its structure), `tools/perf_scenes.sh` (sets and `scene_args`, around lines 40-170), `tools/README_TOOLS.md` (flags list near line 206), `docs/CODEMAP.md` (camp rows, near lines 60 and 70).

Test: none (checks are the gate, the game runs and the docs).

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R57-06-docs-checks.md

## Goal
Prove the round works: every upgrade line visible and applied at each level, camp FPS at least 20 average, old saves load, docs say where things are. No Rust code change: a bug is a FAULT in Worker notes, not a fix here.

## Do
1. Docs:
   - `tools/README_TOOLS.md`: add `--camp-levels=max` and `--camp-pose=north|east|south|west|inside|overview` (one line each, with what the label shows).
   - `docs/CODEMAP.md`: add rows for `game_camp/src/camp/guard_posts.rs` (tower guards), `world/src/camp_layout/` (new parts: floodlights, trader stalls, gunsmith press/rack/canopy), `rotland/src/app/frame_camp_guards.rs`, `rotland/src/app/test_flags/camp_pose.rs`. Keep it to the camp lines.
2. `tools/perf_scenes.sh`: add set `camp_max` (scene `camp_max` with `--camp-levels=max --hour=12`, same as scene `camp` otherwise), in the usage text and the case list. Check the `camp` scene's args first and copy its pattern.
3. Gate and build (all under `flock /tmp/rotland-heavy.lock`):
   - `tools/merge_wave.sh check`; `cargo clippy --all-targets` must print 0 warnings; `cargo test` must end with 0 failed; `cargo build --profile play`.
   - Blender models: confirm the five new `.glb` exist under `assets/models/buildings/` (`camp_floodlight`, `camp_trader_stall`, `camp_gunsmith_press`, `camp_gunsmith_rack`, `camp_gunsmith_canopy`); if not, the baker step was missed: report.
4. Pictures per level (every run `--save-dir=/tmp/r57-saves`, each run under 3 minutes, `--hour=12`, `--shot=/tmp/r57-pics/<name>.png`, pose from R57-01). Look at EVERY picture. Sets:
   - `none_north` (no flag, `--camp-pose=north`), `walls3_north` (`--camp-levels=3,0,0,0,0`), `guards1_north` (`--camp-levels=0,1,0,0,0`), `guards3_east` (`--camp-levels=0,3,0,0,0`), `workshop3_west` (`--camp-levels=0,0,3,0,0`), `traders1_south` (`--camp-levels=0,0,0,1,0`), `traders4_south` (`--camp-levels=0,0,0,4,0`), `gunsmith3_inside` (`--camp-levels=0,0,0,0,3`), `max_north`, `max_inside`, `max_overview` (`--camp-levels=max`).
   - Use `tools/pic_sheet.py` to make one sheet at `/tmp/r57-pics/sheet.png`.
   - In Worker notes, for each picture write one line: what is visible, is the part solid (walk into it or describe), any floating or sunk part, any part inside another. Say NOT SEEN if a part is missing.
   - Guard check: at `guards3_east` and `max_*`, count the tower guards standing on towers (look for `npc_guard` figures high up). Report the count.
5. Guard applied check (stats): `--camp-levels=max --save-dir=/tmp/r57-saves --frames=60 --stats=/tmp/r57-saves/max.json` then read the JSON: guard count if the stats show it (grep the stats keys in `rotland/src/app/stats.rs`; if none, say so and skip).
6. FPS (changed scene): `tools/perf_scenes.sh --set camp_max --seconds 30` (release build: `cargo build --release` first, under the lock). AVERAGE FPS must be at least 20 at 1080p; report avg and 1% low. Also run `--set camp --seconds 30` once for the old scene. Only these two scenes (no scripted run over 3 minutes).
7. Old save COPY check (read-only on the real folder, like R56-07 step 6):
   - Note `sha256sum` of the real save files in `~/.local/share/rotland-rust` before (if the folder exists).
   - `cp -a` the folder to `/tmp/r57-saves-copy`.
   - `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r57-saves-copy --load=1 --frames=30 --stats=/tmp/r57-saves-copy/load.json`. The loaded camp levels must match the save (and `--camp-levels=max` on top of it must still work).
   - `sha256sum` the real files again: must be unchanged.
   - If the real folder does not exist, say so and skip (a fresh-start check: run with `--save-dir=/tmp/r57-fresh` and no load: must start).
8. `docs/STATUS.md` is the lead's job. Do not edit `docs/JESTER.md`, `docs/DECISIONS.md`, `docs/PLAN_1.3.md` (lead).

## Do not
- No Rust code changes, no data changes. A bug goes into Worker notes as FAULT with the file and line.
- Do not write to the real save folders (`~/.local/share/godot/...`, `~/.local/share/rotland-rust`). Always `--save-dir=<scratch>`.
- Do not commit the baked `assets/models.pack` (gitignored).
- No sounds (runs are muted).

## Worker notes
(fill: gate results (clippy count, test count), the play build result, the 5 model files present or not, one line per picture, tower guard count, the stats result, FPS avg and 1% low for camp_max and camp, old save result with the sha256 before and after, FAULT list, open questions)
