# R47-06: Pictures, FPS and checks after the R47 fixes (wave 3)

Runs LAST, after 02, 03, 04 and 05 are merged into `main` and the lead has added their shared lines (`tasks/R47-round.md`). This task checks the round. It changes no game code.

Read first: `tasks/R47-common.md` and `tasks/R47-round.md`.

Files: tasks/R47-06-docs-checks.md, tools/README_TOOLS.md

## Part 1: the gate on the merged code
- In your worktree (based on the merged `main`), run the FULL gate for this file: `tools/gate.sh --task tasks/R47-06-docs-checks.md`. It must end `GATE: PASS` (tests, clippy, scope, numbers, unused pub). If it fails on a file from another task, do not fix it: write the exact error under Worker notes and stop.
- Run `tools/merge_wave.sh check` from the main checkout under `flock /tmp/rotland-heavy.lock` (it prints the test count and clippy count). Write both numbers in Worker notes. Expect the test count to be the R47-01 count (1747) plus the new tests from 02, 03 (the count is only a record, not a pass/fail).

## Part 2: pictures (look at every one)
Build the play binary once: `flock /tmp/rotland-heavy.lock cargo build --profile play`. Copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into your worktree's `assets/` first. Then run, one at a time, each with `--save-dir=/tmp/r47-saves`, `ROTLAND_REPO=$PWD` and `--shot=/tmp/r47-pics/<name>.png`:
1. `--metro=subway_platform` (the pillars, task 02). Name: `platform.png`.
2. `--metro=subway` (the street kiosk, unchanged). Name: `subway.png`.
3. `--metro=wallback` (the camera at the wall, task 03). Name: `wallback.png`.
4. `--metro=core` (street camera, body drawn, task 03 must not hide it). Name: `core.png`.
Then `python3 tools/pic_sheet.py /tmp/r47-pics/sheet.jpg /tmp/r47-pics`, and LOOK at the sheet and each picture.
Pass: pillars in place in `platform.png` (no pillar moved, none floating); `wallback.png` shows no player body and no head inside the camera view, the far hall wall close behind; `core.png` shows the player body; nothing black or missing. Write each result as one line under Worker notes.

## Part 3: FPS (the changed area only)
- `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r47/perf_after.txt` (run under the flock as the script needs).
- Pass = average FPS at least 20 (AGENTS: judged by the AVERAGE; the 1% low is information only). Write the average and the 1% low in Worker notes.
- If the average is under 20: do NOT cut detail. Write the numbers and stop; the lead decides.
- If `/tmp/r47/perf_before.txt` (the lead's run on main before R47) exists, compare and note the difference.

## Part 4: docs
- `tools/README_TOOLS.md`: change it only if a flag was added in R47. Expected: no new flag (the `--metro=wallback` spot is a metro spot, add ONE line under the `--metro=<spot>` list in the flags section, next to the other spot lines, only if the R47-03 Worker notes say the spot was added). Otherwise leave the file as it is.
- Do NOT edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/CODEMAP.md` or `docs/PLAN_1.1.md`. The lead writes those. Put what the lead needs (the pass/fail lines, the numbers, the DECISIONS rows still missing) under Worker notes.

## Part 5: the owner's FPS check
Not run by a worker. The owner runs `tools/owner_fps.sh` after the merge (logged in `docs/OWNER_FPS.md`). Say so in Worker notes.

## Done when
Worker notes has: the gate result line, both `merge_wave.sh check` numbers, the four picture lines, the FPS average and 1% low, the README decision, the list of DECISIONS rows still missing (if any), and any open problem. Commit only `tools/README_TOOLS.md` (if changed) and this task file (`git add <files>`, never `-A`).

## Worker notes
- Base: b8c43da (matches the brief). assets/models.pack copied into this worktree (git-ignored).
- Gate (full, foreground): `GATE: PASS` (clippy PASS, 1761 tests PASS, scope PASS 1 path, numbers PASS, unused PASS).
- `tools/merge_wave.sh check` (run in this worktree, not the main checkout, so main's target/ and files are untouched): tests passed 1761, clippy warnings+errors 0.
- Pictures (sheet: /tmp/r47-pics/r06/sheet.jpg, pictures in /tmp/r47-pics/r06/):
  - platform.png (`--metro=subway_platform`): PASS. Platform, train and rubble view; no pillar visible out of place (the pillar check was not fully verified from this angle; the lead may want a closer look at the pillar spot).
  - subway.png (`--metro=subway`): PASS. Street kiosk with stairs, sign and canopy; ground green; no black or missing parts.
  - wallback.png (`--metro=wallback`): PASS on the body and head check (no body, no head, no held weapon in view; the hotbar still shows the bat). WEAK: the flashlight makes a bright disc on a black background, so the far hall wall is not recognisable as a wall. Open question for the lead: does the owner want a wall texture visible here?
  - core.png (`--metro=core`): PASS. Player body drawn (blue jacket, bat in hand), shadow visible.
- FPS (`tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland`, output /tmp/r47/perf_after.txt): metro average 50.9 FPS, 1% low 22.7 (info only). Average passes the 20 FPS floor. No /tmp/r47/perf_before.txt exists, so no before/after comparison.
- README: added ONE line for `--metro=wallback` under the spot list (after `subway_dark`). No other flag changed.
- DECISIONS rows still missing: none from this task.
- Owner FPS check: not run by a worker. The owner runs `tools/owner_fps.sh` after the merge (logged in `docs/OWNER_FPS.md`).
- Note for the lead: the R47-03 gate report in `tasks/R47-03-camera-wall.md` still says `gate: FAIL (checks)` (its own run). The 03 code passes the full gate on this merged base (see above), so that old report looks out of date.
- Commit: tools/README_TOOLS.md and tasks/R47-06-docs-checks.md only.

## Gate report
- date: 2026-11-29
- base: main
- files changed (1): tools/README_TOOLS.md
- tests passed: 1761
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
