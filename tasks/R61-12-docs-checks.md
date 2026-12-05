# R61-12: docs, round checks, pictures, stalker FPS, old-save copy (wave 4)

Wave 4 (after waves 1-3 are merged by the lead). Read first: `tasks/R61-common.md` (Rules; Other facts), `tasks/R61-round.md` (Lead checks; Done when), `tools/perf_scenes.sh` (the `--set` list at `:72-85` and the scene `case` at `:146-165`), `tools/pic_sheet.py` (header), `docs/CODEMAP.md` (the section that lists the crates' modules; add only R61 lines), `rotland/src/job_save_tests.rs` (the R60 pattern for an old-save test, if present).

Test: r61_

Files: tools/perf_scenes.sh, docs/CODEMAP.md, rotland/src/r61_checks_tests.rs (NEW, `#[cfg(test)]`), tasks/R61-12-docs-checks.md

(Lead-only line: `rotland/src/main.rs`: `mod r61_checks_tests;`.)

## Goal
Prove the round works end to end: every R61 data file loads together, an old save (no new keys) loads, the scenes and pictures are taken, the stalker night scene averages at least 20 FPS, and the docs list the new modules.

## Do
1. `tools/perf_scenes.sh`: add the scene `stalker)` in the scene `case` with `scene_args=(--at=-384,1792 --hour=23 --spawn-zombie=stalker)` (name and comment: `R61-12: a night stalker in view`); add `stalker` to the `--set` case (`stalker) SCENES=(stalker) ;;`) and to the usage text and the error text that list the set names. Do not change other scenes.
2. `docs/CODEMAP.md`: add one line per new R61 module (`game_player/src/storage.rs`, `heavy_carry.rs`, `boats/hold.rs`, `game_world/src/horses/bags.rs`, `game_camp/src/map/noise_rings.rs`, `game_zombie/src/zombie/stalker.rs`, `game_zombie/src/zombie/brain_stalker.rs`, `rotland/src/storage_play.rs`, `rotland/src/heavy_carry_play.rs`, `rotland/src/app/minimap_noise.rs`, `rotland/src/zombies/stalker_eyes.rs`) in the module list, and the data files (`data/carry.json`, `data/noise_rings.json`). Keep it short. No other docs.
3. `rotland/src/r61_checks_tests.rs` (NEW, `#[cfg(test)]`, prefix `r61_`):
   - `r61_all_new_data_files_load` (read `paths::repo_path` for: carry.json, noise_rings.json, special_zombies.json (stalker block), horse_care.json (saddlebag keys), motor_boat.json (hold keys), zombies.json (stalker row), spawning.json (stalker in night only), items.json (heavy on car_parts and fuel_can)). Each loads with its loader.
   - `r61_old_horse_save_without_bags_loads` and `r61_old_boat_save_without_hold_loads` (a JSON value of the OLD shape, copied from `game/tests/all/horde_tests.rs`-style fixtures or built in the test, through the real `restore` functions).
   - `r61_old_save_file_loads_with_empty_storage` (if a fixture save JSON exists in `game/tests` or `rotland/src/job_save_tests.rs`, reuse it; otherwise build one minimal save JSON with `systems.extra` containing only `horses` and `boats` old shapes).
4. Checks (in this order; every command under `flock /tmp/rotland-heavy.lock`):
   a. `tools/merge_wave.sh check` (lead's script; report its last lines).
   b. `cargo clippy --all-targets` = 0 warnings. Report the count.
   c. `cargo test` = 0 failed (report the count; use the filter only if the full run is too slow, and say so).
   d. `cargo build --profile play` (the owner's binary: `target/play/rotland`).
5. Old-save COPY: copy the owner's real save folder (`~/.local/share/rotland-rust`, read only) into a NEW scratch folder `<scratch>/r61/saves-copy`, record `ls -l --time-style=full-iso` and `sha256sum` of the real folder BEFORE and AFTER. Run `target/debug/rotland --save-dir=<scratch>/r61/saves-copy --seconds=5` (or the flag the R60 round used: read `docs/STATUS.md` R60 line / `tasks/R60-09-*.md` if present). Check the log for load errors and the real folder's checksums are unchanged.
6. Pictures (each under `flock`, each `--save-dir=<scratch>/r61/saves`, each at most a few seconds, muted; look at every one):
   - `--storage=saddlebags --shot=<scratch>/r61/pics/bags.png`
   - `--storage=hold --shot=<scratch>/r61/pics/hold.png`
   - `--storage=car --shot=<scratch>/r61/pics/trunk.png` (the control)
   - `--noise-demo --shot=<scratch>/r61/pics/rings.png`
   - `--spawn-zombie=stalker --hour=23 --at=-384,1792 --shot=<scratch>/r61/pics/stalker.png` (eyes glow)
   Use the exact flags task 08, 10 and 11 wrote in Worker notes if they differ (write the change in your Worker notes).
   Then one sheet: `tools/pic_sheet.py <scratch>/r61/sheet.jpg <scratch>/r61/pics --cols 3 --width 480`. Look at the sheet.
7. Stalker FPS: `tools/perf_scenes.sh --set stalker --seconds 30 --out <scratch>/r61/fps.md` (30 s, under the 3-minute rule). Report the average and the 1% low. The average must be at least 20 (AGENTS). Also run `--set camp --seconds 30` ONLY if the lead asks (not needed for R61).
8. Log helper mistakes from waves 1-3 in `docs/JESTER.md` (date, task, mistake, how found, fix, lesson): read each task's Worker notes first. Only if a helper wrote a mistake there; otherwise write "no mistakes logged" in your notes. (`docs/JESTER.md` is allowed for this task only.)
9. Do NOT edit `docs/STATUS.md` or `docs/DECISIONS.md`: the lead does them.

## Tests
- `r61_` tests in `rotland/src/r61_checks_tests.rs` as above (at least the three named).

## Do not
- No sound. No scripted run over 3 minutes. No write to any real save folder (use the copy). No `pkill`.
- No code change outside the Files list; if a check fails, write the failure in Worker notes and stop (the lead decides the fix pass).

## Report back (Worker notes, in this order)
1. clippy count, test count (passed/failed), play build OK or not.
2. old-save COPY result: load errors yes/no; real folder checksums before/after equal yes/no.
3. the five picture paths and what each shows (one line each, after looking at it), and the sheet path.
4. stalker FPS average and 1% low.
5. anything that looked wrong in the pictures (eyes not glowing, rings off-centre, bags empty, etc.).
