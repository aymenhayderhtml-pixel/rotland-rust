# R70-07: docs and ALL round checks (wave 3)

Wave 3 (after waves 1-2 are merged by the lead). Read first: `tasks/R70-round.md` (Round checks; Done when), `tasks/R70-common.md` (Verified facts: Saves; Rules), `tasks/R61-12-docs-checks.md` (the pattern for a checks task), `tools/perf_scenes.sh` (not needed unless a visual change appears), `docs/JESTER.md` (format of the log).

Test: r70_

Files: rotland/src/r70_checks_tests.rs (NEW, `#[cfg(test)]`), docs/CODEMAP.md (regenerate only), docs/JESTER.md, tools/README_TOOLS.md, tasks/R70-07-docs-checks.md

Lead-only line (write it in Worker notes): `rotland/src/main.rs`: `#[cfg(test)] mod r70_checks_tests;`.

## Goal
Prove the round works end to end, with real runs in SCRATCH folders only: a forced crash writes a folder, a corrupted scratch save falls back to a backup, an old save COPY loads, clippy is clean, all tests pass, the play build works. Then the docs.

## Do
1. `rotland/src/r70_checks_tests.rs` (NEW, under 150 lines): pure checks, prefix `r70_`:
   - `r70_all_new_data_files_load`: `data/save_backup.json`, `data/crash.json` load with their parsers.
   - `r70_save_backup_config_matches_round_default`: keep count 3 (state it in Worker notes as the lead's default).
   - `r70_codemap_is_under_300_lines`: `docs/CODEMAP.md` has at most 300 lines (use `paths::repo_path`).
   - `r70_crash_flag_is_registered`: `crate::app::test_flags::crash_test_requested` exists (compile check via a call with `EngineArgs::parse`; rotland is a binary, so use `crate::`, not `rotland::`).
2. Checks, in this order, each under `flock /tmp/rotland-heavy.lock`:
   a. `cargo clippy --all-targets` = 0 warnings (report the count).
   b. `cargo test` = 0 failed (report the count).
   c. `cargo build --profile play` (the owner's binary, `target/play/rotland`).
   d. Forced crash in a scratch folder: `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=<scratch>/r70/crash --crash-test --seconds=5` (muted scripted run). Expect: the process ends (no hang), stderr has `crash report written to`, and exactly one `<scratch>/r70/crash/crashes/<stamp>/` folder exists with `crash.txt`, `backtrace.txt`, `log_tail.txt`. Read `crash.txt` and say whether the message, location and git hash are right. Look inside `log_tail.txt` (has lines).
   e. Old save COPY: copy the owner's save folder `~/.local/share/rotland-rust` into `<scratch>/r70/saves-copy` (READ ONLY on the source). Record `ls -l --time-style=full-iso` and `sha256sum` of the real folder BEFORE and AFTER. Run `flock ... target/play/rotland --save-dir=<scratch>/r70/saves-copy --load=1 --seconds=5`. Expect no panic and no `not loaded` warning in the log. If the owner has no save in that folder, say so and use `game/tests/fixtures`-style fixture copied from `save/tests/fixtures/pre_r46a_save.json` as `slot1.json` instead.
   f. Corrupted scratch save: in the COPY from (e) only (never the real folder), copy the good `slot1.json` to `slot1.json.bak1`, then break the main file (`printf '{ not json' > slot1.json`). Run `--load=1 --seconds=5`. Expect the log line `slot 1: main save broken or missing, loaded backup .bak1` and no panic.
   g. Fast check that the real folder did not change: the `sha256sum` and `ls` from (e) must match the AFTER values.
3. Pictures: none expected (no visual change). State that. If a picture or FPS is needed for a reason you find, STOP and say so in Worker notes.
4. Docs:
   - `python3 -I tools/gen_codemap.py` regenerates `docs/CODEMAP.md`. Check `wc -l` (max 300).
   - `docs/JESTER.md`: add rows for any helper mistake named in the other R70 task notes (date, task, mistake, how found, fix, lesson). If there are none, say so in Worker notes; do not invent one.
   - `tools/README_TOOLS.md`: one line each for the crash folder (`--crash-test`), save backups (`data/save_backup.json`), `tools/gen_codemap.py`, and the shader and data link tests (`cargo test shader_check_`, `cargo test data_link_`).
5. Leave `docs/STATUS.md`, `docs/DECISIONS.md` to the lead (the lead writes the round's status row).

## Do not
- Never write to `~/.local/share/rotland-rust` or the Godot saves. Only copy from them (read only). The scratch folder is `<scratch>` = the session scratchpad (`/tmp/claude-1000/-home-aymen-Documents-rotland-rust/0eec5b25-ff9d-44f5-a122-11cb79765949/scratchpad`) or `/tmp/r70-saves` if the scratchpad is not writable.
- Never `pkill -f`. Use the PID you started, or let the run end (`--seconds=5`).
- Do not commit. Do not change any code except `rotland/src/r70_checks_tests.rs`.
- Do not run long scripted runs (over ~3 min): owner rule.

## Worker notes
- (fill: the three command results (clippy, test, play build) with counts; the crash folder listing; the old-save COPY result with before/after hash match; the corrupted-save log line; the codemap line count; JESTER rows added or none; the lead line for `main.rs`)

## Gate report
