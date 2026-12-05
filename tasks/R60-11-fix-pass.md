# R60-11: fix pass after the pictures

Read first: `tasks/R60-common.md`, Worker notes in `tasks/R60-09-docs-checks.md` and `tasks/R60-10-map-screen-pins.md`. Pictures: `/tmp/r60-pics/`.

Test: job_fix

Files: rotland/src/app/startup.rs, rotland/src/app/test_flags/job_flags.rs, rotland/src/app/test_flags/job_flags_tests.rs, rotland/src/app/test_flags/job_apply.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/job_view.rs, rotland_ui/src/hub_ui/draw_bounties.rs, rotland_ui/src/hub_ui/tests.rs, rotland_ui/src/hub_ui/state.rs, rotland_ui/src/camp_ui/jobs/mod.rs, rotland_ui/src/camp_ui/guild/tasks_ui.rs, rotland_ui/src/map_ui/draw.rs, game_camp/src/map/job_pins.rs, rotland/src/app/minimap_draw.rs, game/tests/all/job_pin_tests.rs, tools/README_TOOLS.md, tasks/R60-11-fix-pass.md
(If a fix needs another file, edit it and say why in Worker notes.)

## Do (numbered; show each is fixed with a NEW picture)
1. `--job-tab=` is ignored with `--hub=`: make it pick the hub Jobs sub-tab too. Picture of hub Radio.
2. Field Contracts (camp board): cards are narrow and the last Accept button is cut off. Cards use the column width, and the list uses the real free height and scrolls. Picture.
3. Map job pins were not visible in any picture. First find out why with a failing test or logged numbers (pin positions vs. view), do not guess. `--job-demo` should also accept one Explore and one Clear guild task when offered (test only). Pictures: big map with the Radio pin and an Explore pin visible, and the "No known ... yet" note if a Clear job has no known building. Pins must look different from bounty rings and other discs, and the map legend gets an entry for them.
4. Hub map page: top tab row and bottom "Close (Esc)" are cut off. Check whether R60 caused it (compare with `git log` before commit d0b02095, reading the code). If R60 caused it (e.g. a new legend/note line), fix; else fix it only if it is a small change, otherwise note it.
5. Hub Quick Bounties subtitle: say "job board" instead of "bounty board".
6. Stale comment near `test_flags/mod.rs:160` about `--job-demo`: make it true.

## Tests (prefix `job_fix_`)

## Worker notes

Changes (by item):
1. `--job-tab` with `--hub=`: the hub Jobs sub-tab was kept in egui memory, so the flag could not reach it. Now `HubUiState.job_tab` (rotland_ui/src/hub_ui/state.rs, added to Files: the fix needed it) holds it; `hub_ui/draw_bounties.rs` reads/writes it; `frame_ui/job_view.rs::apply_job_tab_flag` sets it (startup.rs calls it, and no longer opens the camp board when a hub is open). Picture: hub_jobs_radio.png.
2. Field Contracts: cards were content-sized (narrow). `camp_ui/guild/tasks_ui.rs` sets card width to the column width. List height = screen height - 300 (`camp_ui/jobs/mod.rs::field_list_height`, min 380); the list scrolls. Pictures: sheet_field.jpg.
3. Map pins: cause found with logged numbers, not guessed. Radio call and Survey-the-lake pins were correct positions, but the calls are ~5.5 km from camp (96,-35); at 100% zoom the map shows about 2.7 km across, so they are off-screen from camp. Second cause, found in the logs: the Explore pin used the FIRST place named "the lake" (a dock ~2.7 km away), not the nearest. Fixed: `game_camp/src/map/job_pins.rs` uses the nearest place of that name (test job_fix_explore_pin_uses_the_nearest_place_of_that_name). Job pins are now blue squares (`map_ui/draw.rs::draw_job_icon`, `minimap_draw.rs` Job arm), legend entry "Blue square: job". `--job-demo` now also accepts the first offered Explore and Clear guild task (`test_flags/job_apply.rs`). Clear shows the notice "No known gas station on the map yet" (seed 3).
4. Hub map cut-off: NOT caused by R60 (the map viewport code and hub map call are unchanged since R30.5). Cause: the map viewport took all space left in an unbounded Area, so the panel grew past the window. Small fix: `map_ui/draw.rs` sets `set_max_height(560)` (MAP_MAX_HEIGHT) and reserves 44 px for the legend. Picture: map_radio_pin.png shows the tab row and Close (Esc) now.
5. Subtitle: "Take and claim bounties at the job board, here or at camp."
6. Stale comment in test_flags/mod.rs fixed to describe the real --job-demo.

Numbers (new, with DECISIONS tags): MAP_MAX_HEIGHT 560, LEGEND_RESERVE 44, JOB_PIN_RGB, FIELD_CHROME_HEIGHT 300, FIELD_MIN_HEIGHT 380 (existing).

Shared lines: none added (no lib.rs / main.rs / Cargo.toml / tests main.rs edits).

Files outside Files: list: rotland_ui/src/hub_ui/state.rs (needed for item 1).

Pictures (/tmp/r60-fix-pics): field_seed{42,1,2,3}.png (sheet_field.jpg), map_radio_pin.png, map_explore_clear.png, hub_jobs_radio.png, hub_jobs_quick.png, minimap_radio.png (sheet_map.jpg).

Known problems (short): calls and far pins are kilometres from camp; the map only shows them after panning or zooming out, and there is no 'show on map' button. Minimap shows no job pin near camp (the calls are far). The guild Explore/Clear demo pins need the seed that offers them (seed 3 for Clear).

## Gate report
- date: 2026-12-05
- base: main
- files changed (14): game_camp/src/map/job_pins.rs, game/tests/all/job_pin_tests.rs, rotland/src/app/frame_ui/job_view.rs, rotland/src/app/minimap_draw.rs, rotland/src/app/startup.rs, rotland/src/app/test_flags/job_apply.rs, rotland/src/app/test_flags/mod.rs, rotland_ui/src/camp_ui/guild/tasks_ui.rs, rotland_ui/src/camp_ui/jobs/mod.rs, rotland_ui/src/hub_ui/draw_bounties.rs, rotland_ui/src/hub_ui/state.rs, rotland_ui/src/hub_ui/tests.rs, rotland_ui/src/map_ui/draw.rs, tasks/R60-11-fix-pass.md
- tests passed: 2743
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
