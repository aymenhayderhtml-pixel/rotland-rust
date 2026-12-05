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
   - `r61_all_new_data_files_load` (read `paths::repo_path` for: carry.json, noise_rings.json, stalker.json, horse_care.json (saddlebag keys), motor_boat.json (hold keys), zombies.json (stalker row), spawning.json (stalker in night only), items.json (heavy on car_parts and fuel_can)). Each loads with its loader.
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

## Worker notes
- **Files:** `tools/perf_scenes.sh` (stalker scene `--at=-384,1792 --hour=23 --spawn-zombie=stalker`, `--set stalker`, usage and error text), `docs/CODEMAP.md` (section 3c, R61), `docs/JESTER.md` (8 rows for helper mistakes of waves 1-3 and the pictures; 2 of them are still open: the "In the trunk" label and the car demo), `rotland/src/r61_checks_tests.rs` (NEW, 4 tests: `r61_all_new_data_files_load`, `r61_old_horse_save_without_bags_loads`, `r61_old_boat_save_without_hold_loads`, `r61_old_save_file_loads_with_empty_storage`), this task file.
- **LEAD LINE (added for the checks, reverted, NOT committed):** `rotland/src/main.rs`: after `mod job_save_tests;` (with its `#[cfg(test)]`), add `#[cfg(test)]` and `mod r61_checks_tests;`. The file is not compiled without it.
- **Binary:** `tools/perf_scenes.sh` defaults `--bin` to the MAIN checkout's `target/release/rotland`. In a worktree pass `--bin <worktree>/target/play/rotland` (done here).
- **Numbers:** no new numbers in Rust; the stalker scene uses the city night coordinates from the `night` scene.
- **Environment:** `assets/models.pack` copied from the main checkout (gitignored, not committed). Seed target done (`tools/seed_target.sh`). Commit at `935a6d2d` before this task.

1. **Checks:** `tools/merge_wave.sh check`: tests passed 2850, clippy warnings+errors 0. Full `cargo test --no-fail-fast`: 2850 passed, 0 failed (exit 0). `r61_` filter: 4 passed. `cargo build --profile play`: OK (`target/play/rotland`, 1m21s). Every cargo command under `flock /tmp/rotland-heavy.lock`; `merge_wave.sh` and `perf_scenes.sh` not wrapped.
2. **Old save COPY:** copied `~/.local/share/rotland-rust` (`saves/slot1.json`, `settings.json`) into `/tmp/r61-final/r61/saves-copy`, flattened so the slot file sits in the folder (`--save-dir` is the slot folder). First try failed with `slot 1 not loaded: SlotNotFound(1)` because of my folder layout, not the game. Re-run `target/debug/rotland --save-dir=/tmp/r61-final/r61/saves-copy --load=1 --seconds=5`: loaded, no warnings, start position differs from the no-save run. Load errors: NO. Real folder checksums before/after: EQUAL (`slot1.json` sha256 fd59a45a..., `settings.json` b875c8b1...; `ls -lR --time-style=full-iso` unchanged). Logs: `/tmp/r61-final/r61/oldsave.log`.
3. **Pictures** (`/tmp/r61-final/r61/pics/`, saves in `/tmp/r61-final/r61/saves`, logs `/tmp/r61-final/r61/log-*.txt`), each looked at:
   - `bags.png` (`--storage=saddlebags`): "Saddlebags (1.5 / 30 kg)", your bag Baseball Bat and Pistol, bags Bandage and Canned Beans (third item cut off at the panel bottom). Right column still says "In the trunk" (WRONG).
   - `hold.png` (`--storage=hold`): "Boat hold (1.5 / 60 kg)", same "In the trunk" label (WRONG). The boat is NOT visible in this frame (camp view, panel covers the middle), so the picture does not show the boat.
   - `trunk.png` (`--storage=car`): NO trunk screen. Log: `--storage=car: no parked car within 3.5 m`. `trunk2.png` (`--broken-loops=cars`) and `trunk3.png` (`--at=252.1,29.7`) give the same warning. The car control FAILED.
   - `rings.png` (`--noise-demo`): minimap top-left shows three rings, orange, yellow and violet, over the green map. The yellow ring is cut off along a straight edge near the top of the disc (`/tmp/r61-final/r61/rings_minimap_zoom.png`).
   - `stalker.png` (`--spawn-zombie=stalker --hour=23 --at=-384,1792`): a dark hooded figure in the road about 5 m ahead. Two red eyes glow (zoom: `/tmp/r61-final/r61/stalker_head_zoom.png`). Reads as a person, not boxes, at this size.
   - `mount.png` (`--horse=mount`): player already RIDING a saddled brown horse ("Bramble (Follow)"). No saddlebag prompt (riding).
   - `care.png` (`--horse=care`): ended at a desert town horse dealer ("[E] Horse dealer: horse $250"). No tamed horse. Not useful.
   - `stay.png` (`--horse=stay`): tamed bay horse, Stay, grazing 3 m away, player beside it. NO saddle, so no saddlebag prompt.
   - **Saddlebag prompt picture: NOT TAKEN.** No flag shows a saddled horse standing still with the E prompt.
   - Sheet (all 10 PNGs, 4 columns): `/tmp/r61-final/r61/sheet.jpg`.
4. **Stalker FPS** (`tools/perf_scenes.sh --set stalker --seconds 30 --bin target/play/rotland`, output `/tmp/r61-final/r61/fps.md`): average **138.9 FPS**, 1% low **29.4 FPS** (worst frame 100 ms, p95 8.4 ms, 69 draws). Average is at least 20. BUT the log says `the player bled out` about 20 s into the run: the player stood still with no attack and the stalker reached and killed them. The average covers that stretch.
5. **Looked wrong:**
   - "In the trunk" heading on the saddlebag and boat hold screens (R61-01/08). Open, JESTER row.
   - Saddlebag screen third item clipped at the bottom.
   - Car control picture impossible: `--storage=car` has no car in reach (JESTER row).
   - Boat not visible in the hold picture.
   - Yellow minimap ring cut off by a straight edge near the top.
   - No saddlebag prompt picture (no pose; see 3).
   - Stalker killed the idle player in the FPS run: for the lead to judge (is a bite every 1.5 s after a rush right?).
   - Eyes glow: OK. Stalker model: reads as a dark figure, not boxes (at night and at this size).
   - Not checked this round (from 11): the stalker walks straight at the player past attack range, with no sight check (can stick on fences).
