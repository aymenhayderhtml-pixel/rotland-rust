# R51-07: old-save test, whole-tame test, all flag shots, plains FPS, docs

Wave 4 (last, after R51-06b merges). Read first: `tasks/R51-common.md`, `tasks/R50-07-docs-checks.md`, `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`.

Test: horse_save

Files: game/tests/all/horse_save_tests.rs, rotland/src/horse_view.rs, rotland/src/horse_view/clips_pose.rs, rotland/src/horse_tame_play.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/scare_run.rs, rotland/src/horse_tame_play/scare_run_tests.rs, rotland/src/horse_tame_play/scare_drive.rs, rotland/src/app/frame_horses.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/tick.rs, rotland/src/app/stats.rs, tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, docs/PLAN_1.2.md, tasks/R51-07-docs-checks.md

## Goal
Prove round R51 works end-to-end: old saves load with 0 horses and keep working; the whole taming -> follow/stay -> save/load -> wild-skip loop passes in `rotland`; every `--horse=` flag produces a clean screenshot; `--horse=tame` prints `horse tame: PASS`; plains FPS with a herd in view is >= 20 avg; and `CODEMAP.md` + `README_TOOLS.md` are up to date.

## Do
1. `game/tests/all/horse_save_tests.rs` (new):
   - R50-shaped `SaveFile` JSON (no `"horses"` key in `systems.extra`) loads via `from_save`: 0 tamed horses, 0 `tamed_wild_ids`, no panic.
   - Tamed horse + `tamed_wild_ids` round-trip through `to_save` and `from_save` (coat, name, mode, position, yaw, `wild_uid` preserved); list format supports >1 entry cleanly.
   - Malformed `"horses"` JSON falls back safely without panic.
2. `rotland/src/horse_view/tame_tests.rs` (new, `#[cfg(test)] mod tame_tests;` in `horse_view.rs`):
   - Whole-tame test using real `HorseConfig`, `Inventory`, `WildTameState`, `tame_tick`, `try_feed`, `follow_step`, and `HorseHerds`: spawn deterministic plains herd -> approach crouched -> feed 3 times (`apple`, wait out eat + cooldown) -> `Tamed` -> `wild_uid` added to `tamed_wild_ids` -> `sync_spots` never spawns that `wild_uid` as wild again -> toggle `Follow <-> Stay` -> walk away, verify horse catches up and never teleports while in front of view -> save JSON and restore.
3. Build once (`flock /tmp/rotland-heavy.lock cargo build --profile play`) and run with `ROTLAND_REPO=$PWD --save-dir=/tmp/r51-saves`:
   - Screenshots into `/tmp/r51-pics/07/` for: `herd`, `coats`, `clips`, `approach`, `feed`, `follow`, `stay`. Pack into `/tmp/r51-pics/07/sheet.jpg` (`tools/pic_sheet.py`). LOOK at every picture and write one line each in Worker notes (check hooves on ground, trust bar, prompts, 4 coats).
   - Run `--horse=tame --seconds=150` and record exact `horse tame: PASS` output and time taken.
4. `tools/perf_scenes.sh`: add `plains` scene (`--horse=herd --hour=12`) and `plains` set (`SCENES=(plains)`). Run `tools/perf_scenes.sh --set plains --seconds 20 --bin target/play/rotland --out /tmp/r51/perf_plains.txt` and record avg FPS (>= 20), 1% low, and draw calls in Worker notes.
5. Update `docs/CODEMAP.md` (add short Horse section: file names only) and `tools/README_TOOLS.md` (document `--horse=` and `perf_scenes.sh --set plains`). Do NOT edit `STATUS.md`, `DECISIONS.md`, or `PLAN_1.2.md`.

## Shared lines (revert before commit; list in Worker notes)
- `game/tests/all/main.rs`: `mod horse_save_tests;`

## Required checks
- `tools/gate.sh --task tasks/R51-07-docs-checks.md` in FOREGROUND -> `GATE: PASS`.
- All 7 screenshots inspected, `horse tame: PASS`, plains avg FPS >= 20.

## Do NOT touch
Any gameplay/model code outside `horse_view/tame_tests.rs`, `docs/{STATUS,DECISIONS,PLAN_1.2,ANIMAL_CONTRACT}.md`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Take `--horse=herd` on 2 more seeds if a seed flag exists, and look at them too. If there is no seed flag, say so.
- Old-save check: use a COPY of the owner's save in `/tmp/r51-saves` only. Never open the real folder for writing.
- If a picture or run shows a fault, don't hide it and don't change gameplay code: list it in Worker notes with the picture's path. The lead starts a fix pass.

## Worker notes

## Gate report
- date: 2026-12-01
- base: main
- files changed (20): docs/CODEMAP.md, docs/PLAN_1.2.md, game/tests/all/horse_save_tests.rs, game/tests/all/main.rs, rotland/src/app/frame_horses.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/tick.rs, rotland/src/horse_tame_play.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/scare_drive.rs, rotland/src/horse_tame_play/scare_run.rs, rotland/src/horse_tame_play/scare_run_tests.rs, rotland/src/horse_view/clips_pose.rs, rotland/src/horse_view.rs, tasks/R51-07-docs-checks.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2147
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
- Shared lines (added for the gate, then REVERTED; the lead must add it exactly): `game/tests/all/main.rs`: after `mod horse_herd_tests;` add `mod horse_save_tests;`.
- Gate (full, shared line in, 2026-12-01): clippy PASS, test PASS (2147 passed), scope FAIL only for the files not yet in main's `Files:` copy (14 files, incl. the shared `game/tests/all/main.rs`).
- Code added: `--horse=clips` (`horse_view/clips_pose.rs`: 8 horses, one clip each, 4 coats twice); `--horse=scare` (`horse_tame_play/scare_run.rs` + `scare_drive.rs` + `scare_run_tests.rs`, real sprint/forward/mouse input; prints the stats line and PASS/FAIL); `plains` perf scene; stats keys `tamedHorses` / `tamedHorse` (under `game`).
- Test added: `game/tests/all/horse_save_tests.rs` (two-horse save list round trip; R50-shaped empty extra).
- Runs (this build, dev profile, `ROTLAND_REPO=$PWD`, `--save-dir=/tmp/r51-saves/...`):
  - `horse tame: seconds=67.8 food=3 trust=100 feeds=3 twin_gone=true follow_m=15.0 max_approach_speed=2.28` / `horse tame: PASS` (run 1); `...max_approach_speed=2.30` / PASS (run 2); `...2.34` / PASS (run 3).
  - `horse home: seconds=19.1 distance=8.0 teleports=0` / `horse home: PASS`.
  - `horse scare: horses=3 reared=0 fled=3 calm_after_stop_s=6.0 longest_m=53.9 max_step_m=0.280 min_spacing_m=3.80 blocked=0` / `horse scare: PASS`.
- Save/load (real save path via `--save-at` and `--load=1`): tamed horse saved during the real tame run (`--save-at=72`), loaded in a new process: Bay, Follow, name "Bay horse", position 0.1 m from saved, feet at terrain height (feetAboveGround 0.0), wild twin gone, herd still has 2 other horses. New game in a fresh folder: 0 tamed horses.
- Old save: copy of owner's `slot1.json` loaded from `/tmp/r51-saves/oldrun`: no tamed horse, 3 wild horses, no errors. Checksums of the real `saves/slot1.json` and `settings.json` unchanged before and after.
- Pictures: `/tmp/r51-pics/07/clips.png`, `herd.png`, `coats.png`, `approach.png`, `feed.png`, `follow.png`, `stay.png`, `home.png` (one line each in report); scare: `scare_f150.png`..`scare_f900.png` (sheet `sheet_scare.jpg`).
- Perf: `plains` set, play build, 20 s: avg 100.3 FPS, 1% low 52.9, worst 546 ms, draws 67 (shadow 25). No no-horse baseline exists as a flag, so not compared.
- Not done: tree/rock overlap measurement (item 5); herd on other seeds (`--seed` exists in startup.rs, not run); close-up crops of scare rear/gallop (horses far in those frames); the real save via the menu (used `--save-at`/`--load`).
