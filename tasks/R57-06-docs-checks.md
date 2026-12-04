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
- Changed: `tools/README_TOOLS.md` (camp test flags section, `camp_max` in the perf list), `docs/CODEMAP.md` (game_camp, world camp_layout, rotland app rows), `tools/perf_scenes.sh` (`camp_max` set: `--camp-levels=max --hour=12`), this file. No Rust, no data changes.
- Shared lines: none.
- Gate: `tools/merge_wave.sh check`: tests 2523 passed, 0 failed, clippy 0 warnings. `cargo build --profile play` PASS (target/play/rotland). `cargo build --release` PASS. `tools/gate.sh --task tasks/R57-06-docs-checks.md`: GATE PASS.
- Models: all five present in `assets/models/buildings/` (camp_floodlight, camp_trader_stall, camp_gunsmith_press, camp_gunsmith_rack, camp_gunsmith_canopy).
- Pictures (`target/play/rotland`, `--hour=12`, `--save-dir=/tmp/r57-saves`), folder `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/a7f2c396-e9ab-4814-b3c4-172ede8cd43d/scratchpad/r57-pics/`, sheet `.../r57-pics/sheet.jpg`. Label checked on every picture; all labels match their levels.
  - `none_north` (L0): wood spike fence, gate area. Two guards stand high above the fence on each side. At level 0 no tower should exist (`world/src/camp_layout/buildings.rs`), so this is FAULT 1.
  - `walls3_north`: concrete ring and gate, red-white barrier. Seen in max_north too. Solid.
  - `guards1_north`: not closely checked; label G1. Sheet only.
  - `guards3_east`: label G3. Wood spike fence (L0 walls), a wood tower on the right with no guard visible on it, one guard on the wall-top at the right. Guard count not confirmed. FAULT 2 (tower guard not seen on the wood tower).
  - `workshop3_west`: workbench and shed visible inside the fence (K3). Workshop parts seen; not a closeup.
  - `traders1_south`: label T1. A grey stall-like shape right of centre; not clearly a new stall. NOT SEEN as a close part.
  - `traders4_south`: label T4. Same view as T1; grey shape looks the same. Second stall NOT clearly SEEN. FAULT 3.
  - `gunsmith3_inside`: label S3. Red-roofed canopy with two posts beside the bench, visible. Canopy SEEN (distant). Press and rack NOT SEEN as separate parts.
  - `max_north`: label W3 G3 K3 T4 S3. Concrete ring, two-leaf gate, red-white barrier; two guards above the wall at each side; a metal tower with a guard on top at the far right corner. Solid.
  - `max_inside`: label matches. Trader stalls, gunsmith canopy, workbench and a floodlight mast (left, with lamp heads) visible. Floodlight lamp heads SEEN at distance, not closeup.
  - `max_overview`: label matches. Metal tower with a guard on its platform (left), floodlight mast on the right. Stands on the ground; no float seen.
  - `max_east`, `max_south`, `max_west`: labels match. Mostly wall; metal and wood towers at the edges, guard figures on some. Not closer than this.
  - `max_night` (hour 23, east pose): the lens glow is NOT clearly visible in the dark frame; floodlight mast only as a silhouette. Floodlight glow NOT SEEN; open question for the owner's night check.
  - Trader stall, press and rack: no close-up picture was possible with the fixed poses. Stall and press NOT SEEN as close parts.
- Tower guard count: not confirmed from the pictures. The stats file has no guard count (only `guardShots`), so the stats step is skipped in effect.
- Stats: `/tmp/r57-saves/max.json` has no camp-level or guard-count key. `guardShots: 0`. Not a guard count.
- FPS (release, `tools/perf_scenes.sh --bin target/release/rotland`, 30 s):
  - `camp_max`: avg 82.9 FPS, 1% low 21.0, p95 18.4 ms, worst frame 152.2 ms, draws 79 (39 shadow). Avg is above the 20 FPS floor.
  - `camp` (old scene, run with `--set default`, the camp row): avg 94.9, 1% low 33.1, p95 17.6 ms, draws 68 (29).
  - Window size not checked against 1080p in this run.
- Old save copy:
  - Real folder `~/.local/share/rotland-rust` exists: `settings.json` sha256 `b875c8b1...f772f2`, `saves/slot1.json` sha256 `fd59a45a...ea`. Same after the run.
  - Copy in `/tmp/r57-saves-copy`. Load test needs `--save-dir=<folder that holds slot1.json>` (here `/tmp/r57-saves-copy/saves`, not the root). With that: loaded without error, 30 frames, game hour 9.19 from the save. The save's camp levels are all 0 (`walls_level` 0 ... `gunsmith_level` 0), so "loaded levels match" is true but trivially 0. Stats do not report camp levels, so the level match is not read from stats.
  - Same copy with `--camp-levels=max` runs without error (30 frames).
  - Fresh start `--save-dir=/tmp/r57-fresh --frames=30`: starts.
- FAULT list (for the lead; no Rust change in this task):
  1. `none_north` (camp level 0): two guard figures stand above the wood fence on both sides of the gate. Expected: no tower at level 0. Could be the ground guards on the wall line; needs a closer look before the owner's play test.
  2. `guards3_east` (guards 3): the wood tower on the right has no guard visible on its platform. Only the figures on the wall top are seen. The tower-guard count is not confirmed by these pictures.
  3. `traders1_south` vs `traders4_south`: the second stall (L4) is not clearly visible; the two pictures look alike around the stall spot. Needs a close look.
  4. Trader stall, press and rack: no close-up pictures from the fixed poses (NOT SEEN as parts).
  5. Floodlight lens glow at night: not clearly visible in `max_night` (dark frame, east pose). NOT SEEN.
  6. Stats file has no camp-level or guard-count key: the "applied" check can only be done by the pictures.
- Open questions: none for code. The pose camera (`--camp-pose`) frames the wall well at north/south/west/east; "inside" and "overview" frame the camp. Close-ups of single parts would need extra poses (lead's call).

## Gate report
- date: 2026-12-04
- base: main
- files changed (3): docs/CODEMAP.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2523
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
