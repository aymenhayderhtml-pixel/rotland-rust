# R58-08: docs, wall-look pictures, scripted siege runs, FPS, old save copy (wave 4)

Wave 4 (after R58-07 merged). Read first: `tasks/R58-common.md`, `tasks/R57-06-docs-checks.md` (same kind of task: copy its structure and its Worker notes style), `tools/perf_scenes.sh` (sets near lines 4-85, `scene_args` near 145), `tools/README_TOOLS.md` (camp test flags section), `docs/CODEMAP.md` (camp rows).

Test: none (checks are the gate, the game runs and the docs).

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R58-08-docs-checks.md

## Goal
Prove camp nights work: 3 wall looks per tier, red smoke + warning, a scripted siege / probe / breach each PASS under 3 minutes, siege FPS at least 20 average, old saves load. No Rust code change: a bug is a FAULT in Worker notes, not a fix here.

## Do
1. Docs:
   - `tools/README_TOOLS.md` camp section: `--camp-night=warn|probe|siege|breach|siege_view` (warn = red smoke + countdown, probe/siege/breach = scripted runs that print `camp night: PASS|FAIL` and quit, siege_view = a siege that keeps running for pictures/FPS) and `--wall-hp=<0..1>` (start wall HP as a share of max). Add `siege` to the perf set list.
   - `docs/CODEMAP.md`: rows for `game_camp/src/camp_nights/` (rhythm, wall damage, breach, warning, repair maths), `data/camp_nights.json`, `rotland/src/camp/nights.rs`, `rotland/src/app/frame_camp_nights.rs`, `rotland/src/app/frame_world/wall_repair_prompt.rs`, `rotland/src/camp_night_view.rs`, `rotland/src/app/test_flags/camp_night.rs`, `game_camp/src/guild/companion/guard_post.rs`. Keep it to these lines.
2. `tools/perf_scenes.sh`: new set `siege` (scene `siege`: `--camp-levels=1,0,0,0,0 --camp-night=siege_view --hour=21 --camp-pose=overview`) in the usage line, the error lines, the case list (comment `# R58-08: a camp siege at night, attackers at the walls`) and `scene_args`. Copy the `camp_max` pattern.
3. Gate and build (all under `flock /tmp/rotland-heavy.lock`): `tools/merge_wave.sh check`; `cargo clippy --all-targets` 0 warnings; `cargo test` 0 failed; `cargo build --profile play`; `cargo build --release`. Confirm the 4 new `.glb` exist under `assets/models/buildings/` (`camp_wall_wood_damaged`, `camp_wall_metal_damaged`, `camp_wall_concrete_damaged`, `camp_red_smoke`) and that `cargo run --release -p baker` was run after them (else report).
4. Wall-look pictures (`target/play/rotland`, every run `--save-dir=/tmp/r58-saves`, `--hour=12 --camp-pose=north`, `--shot=/tmp/r58-pics/<name>.png`). Look at EVERY picture.
   - `walls<T>_<look>` for T = 1, 2, 3 (`--camp-levels=T,0,0,0,0`) and look `whole` (`--wall-hp=1`), `damaged` (`--wall-hp=0.4`), `breached` (`--wall-hp=0`): 9 pictures.
   - `warn_overview`: `--camp-levels=1,0,0,0,0 --camp-night=warn --camp-pose=overview` (red smoke over the wall, HUD line "Siege at nightfall in N h").
   - `siege_view`: `--camp-levels=1,0,0,0,0 --camp-night=siege_view --hour=21 --camp-pose=overview --shot-frame=1500` (zombies at the walls, HUD siege line with the wall bar).
   - One sheet: `tools/pic_sheet.py` -> `/tmp/r58-pics/sheet.png`.
   - Worker notes, one line per picture: what is visible; damaged = broken logs / bent sheets / cracked blocks on every 2nd section; breached = 2 sections missing beside the gate; smoke seen over the wall; anything floating, sunk or inside another part. Say NOT SEEN when missing.
5. Scripted runs (`target/play/rotland`, each must end by itself in under 3 minutes and print `camp night: PASS`; paste both `camp night:` lines for each):
   - siege: `--camp-levels=1,0,0,0,0 --camp-night=siege --hour=21 --camp-pose=inside --give=wood:20 --seconds=170 --save-dir=/tmp/r58-saves`.
   - probe: same with `--camp-night=probe`.
   - breach: same with `--camp-night=breach` (starts at 5% walls).
   - If a run prints FAIL, or ends only at `--seconds=170` with no `camp night:` line, write FAULT with the output. Do not re-run more than twice.
6. FPS (changed scene): `tools/perf_scenes.sh --bin target/release/rotland --set siege --seconds 30`. AVERAGE FPS must be at least 20 at 1080p; report avg and 1% low (1% low is for information only). Only this scene.
7. Old save COPY check (like R57-06 step 7; read-only on the real folder):
   - `sha256sum` the real files in `~/.local/share/rotland-rust` before (if it exists); `cp -a` to `/tmp/r58-saves-copy`.
   - `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r58-saves-copy/saves --load=1 --frames=30 --stats=/tmp/r58-saves-copy/load.json`: must load with no error (an old save has no `camp_nights` key).
   - `sha256sum` the real files again: unchanged. No real folder: fresh start `--save-dir=/tmp/r58-fresh --frames=30` must start.

## Do not
- No Rust or data changes. A bug goes into Worker notes as FAULT with file and line.
- Never write to `~/.local/share/godot/...` or `~/.local/share/rotland-rust`. Always `--save-dir=<scratch>`.
- Do not commit `assets/models.pack`. Do not edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/JESTER.md`, `docs/PLAN_1.3.md` (lead). No sounds.

## Worker notes
(fill: changed files, gate/build results, picture lines, run outputs, FPS, save check, FAULT list, open questions)
