# R49-07: headless checks, pictures for every `--boat=` flag, FPS at the lake, docs (wave 4)

Wave 4 (after R49-06b is merged and the lead has added the shared lines). Read first: `tasks/R49-common.md` and `tasks/R49-round.md`. This task checks the round; it changes game code only where a test needs a fixture.

Test: boat_save

Files: tools/README_TOOLS.md, tools/perf_scenes.sh, docs/CODEMAP.md, game/tests/all/boat_save_tests.rs, tasks/R49-07-docs-checks.md

## Part 1: old saves and the save fixture
- Find an existing old-save fixture (the R46a note says there is a "pre-R46a fixture": `grep -rln "fixture" game/tests | head`, and look for a save JSON in `game/tests/` or `save/tests/`). Copy NOTHING from the owner's real saves folder.
- Add `game/tests/all/boat_save_tests.rs`: load the old fixture (no `"boats"` key) through the same loader the game uses; `game_player::boats::save::restore(None, ...)` gives 3 dock boats. A save written with `"boats"` round-trips.
- Shared line: the lead adds `mod boat_save_tests;` to `game/tests/all/main.rs`. Write it in Worker notes.

## Part 2: headless run, dock -> row -> other shore -> get out
Build the play binary once (`flock /tmp/rotland-heavy.lock cargo build --profile play`), copy `assets/models.pack` into the worktree, then:
`flock /tmp/rotland-heavy.lock env ROTLAND_REPO=$PWD target/play/rotland --save-dir=/tmp/r49-saves --boat=trip --seconds=60 --stats=/tmp/r49-pics/trip-stats.json`
- Pass: the stats show the stage `out` reached (the trip stages `dock -> seated -> rowing -> shore -> out`), no panic, no NaN in the player position, and `playerOnFloor` true at the end.
- If the stage is not reached, write the last stage and the stats numbers in Worker notes and stop. Do not change game code in this task.

## Part 3: trap 2 proof (runs, not reading)
Run with a car (see R49-02 Worker notes for the start condition) and record: fire and melee from the driver seat. Two short runs under the flock, `--save-dir=/tmp/r49-saves`, `--stats=/tmp/r49-pics/car-*.json`. Write the answer: "the gun fires from the seat: yes/no", "the melee swings from the seat: yes/no". If R49-02 could not start a car, say so and give the reason.

## Part 4: pictures for every `--boat=` flag (look at every one)
Each under `flock`, `--save-dir=/tmp/r49-saves`, `--shot=/tmp/r49-pics/07-<flag>.png`:
`dock`, `rowing`, `shore`, `getout`, `wade`, `trip` (end of the trip).
Pack: `python3 tools/pic_sheet.py /tmp/r49-pics/sheet.jpg /tmp/r49-pics`. LOOK at the sheet and every picture. One line each in Worker notes. Pass: the flag shows what it says (dock: on the deck; rowing: seated in the boat on the water; shore: dry beach; getout: on the dock beside the boat with the prompt; wade: knee-deep water; trip: far shore, boat beside it). Ground stays green (`AGENTS.md`).

## Part 5: FPS at the lake (average is the pass rule)
- Add a `lake` set to `tools/perf_scenes.sh`: the set case (`:71-77`) gets `lake) SCENES=(lake) ;;`, and the scene case (`:136-144`) gets `lake) scene_args=(--boat=rowing --hour=12) ;;`. Add `lake` to the usage line. Keep the file's style.
- Run: `tools/perf_scenes.sh --set lake --seconds 20 --bin target/play/rotland --out /tmp/r49/perf_after.txt` under the flock.
- Pass = average FPS at least 20 (AGENTS). The 1% low is information only. If the average is under 20: do NOT cut detail. Write the numbers and stop.
- Also record the metro average for comparison (`--set metro`, 20 s) so the lead sees the boat code did not slow the city.

## Part 6: docs and tools
- `tools/README_TOOLS.md`: one line for `--boat=dock|rowing|shore|getout|wade|trip` next to the other test flags, and one line for the `lake` perf set.
- `docs/CODEMAP.md`: add `game_player/src/riding.rs`, `riding_water.rs`, `boats/` (in the game_player row), `game_zombie/src/zombie/water_rule.rs`, `rotland/src/boat_world.rs`, `boat_save.rs`, `boat_ride.rs`, `app/frame_boats.rs`, `app/render_frame/boats.rs`, `boat_pose.rs`, `app/test_flags/boat.rs`, and `data/boats.json` (in the data list). Keep the file's table style.
- Do NOT edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/PLAN_1.2.md`, or `docs/PERFORMANCE.md`. The lead does those. Put what the lead needs in Worker notes: the pass/fail lines, the numbers, and the DECISIONS rows still missing (one per Claude default in `data/boats.json`).

## Part 7: the gate and the round check
- Full gate for this task: `tools/gate.sh --task tasks/R49-07-docs-checks.md` (must end `GATE: PASS`). If it fails in another task's file, do not fix it: write the exact error and stop.
- `tools/merge_wave.sh check` under the flock: write the test count and the clippy count.
- The owner's FPS check is NOT run by a worker: say so in Worker notes (`tools/owner_fps.sh`, logged in `docs/OWNER_FPS.md`).

## Done when
Worker notes has: the gate line, the `merge_wave.sh check` numbers, the trip result (stages reached), the trap 2 answer, the four-to-six picture lines, the lake FPS average and 1% low, the metro average, the README and CODEMAP lines changed, the DECISIONS rows still missing, and any open problem. Commit only the files in your Files line (`git add <files>`, never `-A`).

## Worker notes
