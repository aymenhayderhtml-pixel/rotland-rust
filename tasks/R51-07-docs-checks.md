# R51-07: old-save test, whole-tame test, all flag shots, plains FPS, docs

Wave 4 (last, after R51-06b merges). Read first: `tasks/R51-common.md`, `tasks/R50-07-docs-checks.md`, `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`.

Test: horse_save

Files: game/tests/all/horse_save_tests.rs, rotland/src/horse_view.rs, rotland/src/horse_view/tame_tests.rs, tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R51-07-docs-checks.md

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
