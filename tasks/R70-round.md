# R70 round: safety net

Rules: `tasks/LEAD.md`, `tasks/R70-common.md`. Plan: `docs/PLAN_2.0.md` (R70 row). Facts: `docs/LOCKED_AFTER_R61.md`. Decisions: the R70 row in `docs/DECISIONS.md`.

Goal: a save that breaks falls back to a backup; a crash writes a folder; a broken shader or a broken data link fails a test; the code map is generated. Nothing visible changes in the game (no look, no FPS work).

## Waves (no two tasks in one wave share a file)
| Wave | Task | What | Owned files (short) |
|---|---|---|---|
| 1 | R70-01 | Save backups: rotate 3 copies, never over a broken main file, read fallback, delete clears backups | `save/src/{slots,backup,backup_tests}.rs`, `data/save_backup.json` |
| 1 | R70-02 | Crash folder crate (pure): folder writer, log ring, panic message | `crash_report/**` (new), `data/crash.json` |
| 1 | R70-03 | WGSL check: naga parses and validates all 5 `.wgsl` files; a broken string must fail | `rotland/src/shader_check_tests.rs` |
| 1 | R70-04 | Data link check: model names, duplicate keys, prices, craftable recipes | `game/tests/all/data_link_tests.rs`, `data/*.json` (safe fixes only) |
| 1 | R70-05 | Code map generator and the hand-written header | `tools/gen_codemap.py`, `tools/codemap/header.md`, `docs/CODEMAP.md`, `tools/README_TOOLS.md` |
| 2 | R70-06 | Wiring: panic hook, log ring logger, git hash, `--crash-test`, backup config, `--load` fallback log | `rotland/build.rs`, `rotland/src/{crash_hook,crash_log}.rs`, `rotland/src/app/{startup,frame_sim}.rs`, `rotland/src/app/test_flags/{crash_flags,mod}.rs` |
| 3 | R70-07 | Docs and ALL round checks, forced crash and corrupted-save picture run in scratch folders | `docs/CODEMAP.md` (regenerate), `docs/JESTER.md`, `tools/README_TOOLS.md`, `rotland/src/r70_checks_tests.rs`, `tasks/R70-07-docs-checks.md` |

Overlap proof: wave 1 files are disjoint (01 save crate; 02 new crate and data/crash.json; 03 one new rotland test file; 04 game test file and data JSON; 05 tools and docs/CODEMAP.md). Wave 2 touches rotland only. Lead-only shared lines are listed in `tasks/R70-common.md`.

Note on 04: it may edit `data/*.json`. Those files are not owned by anyone else in R70. 06 and 07 do not touch data files except 07 reading them.

## Lead merge order
1. Wave 1 as each finishes: apply the lead lines from Worker notes, `tools/merge_wave.sh check` (clippy + tests), then `tools/merge_wave.sh clean` of that wave's worktrees only when merged.
2. Wave 2 (06): apply its `rotland/src/main.rs` lines by hand. Check with `tools/merge_wave.sh check`.
3. Wave 3 (07): the checks run in the lead's `main`.

## Decisions for the lead (defaults written into the tasks)
- Keep 3 backups (`keepCount` 3 in `data/save_backup.json`). Rotate only from a main file that parses. `delete` removes the backups too (a deleted slot must not come back).
- Read falls back to the newest good backup and logs one line. `info()` (slot picker) also shows the backup, so the picker and the load agree.
- Crash folder: `<save-dir>/crashes/<UTC stamp>/` with `crash.txt`, `backtrace.txt`, `log_tail.txt` (last 100 lines) and a copy of the most recently changed `slot*.json` (there is no autosave in the game). The hook never reads the screen and never touches the GPU.
- The `--crash-test` flag panics on the first frame after start, muted (scripted), and needs a `--save-dir` scratch folder.
- Corrupted-save check: no flag. 07 corrupts a scratch copy with a shell command and runs `--load=1`.

## Round checks (07 runs them, lead reviews)
1. `cargo clippy --all-targets` = 0 warnings.
2. `cargo test` = 0 failed (count reported).
3. `cargo build --profile play` (the owner's binary, `target/play/rotland`).
4. Forced crash: `--crash-test --save-dir=<scratch>/r70/crash` writes one `crashes/<stamp>/` folder with the 3 files and the save copy. Exit happens; no hang.
5. Corrupted scratch save: copy the owner's save folder (read only: `ls -l --time-style=full-iso` and `sha256sum` before and after), break `slot1.json` in the COPY, run `--load=1` on the copy, and check the log line names the backup and the game still starts.
6. Old save COPY loads (`--load=1` on an untouched copy), no error in the log.
7. FPS: not needed (no visual change; state it). If a picture or engine file changes, the lead runs `tools/perf_scenes.sh --set metro` and checks average >= 20.

## Done when
- Each new test passes (prefixes: `save_backup_`, `crash_`, `shader_check_`, `data_link_`, `crash_flag_`, `r70_`).
- A forced crash writes a folder; a corrupted scratch save falls back to a backup; an old save copy loads.
- `docs/CODEMAP.md` regenerates with `python3 -I tools/gen_codemap.py` and stays under ~300 lines.
- Clippy 0, all tests pass, play build works.
