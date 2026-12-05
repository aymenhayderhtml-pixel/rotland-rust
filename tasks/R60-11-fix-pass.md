# R60-11: fix pass after the pictures

Read first: `tasks/R60-common.md`, Worker notes in `tasks/R60-09-docs-checks.md` and `tasks/R60-10-map-screen-pins.md`. Pictures: `/tmp/r60-pics/`.

Test: job_fix

Files: rotland/src/app/startup.rs, rotland/src/app/test_flags/job_flags.rs, rotland/src/app/test_flags/job_flags_tests.rs, rotland/src/app/test_flags/job_apply.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/job_view.rs, rotland_ui/src/hub_ui/draw_bounties.rs, rotland_ui/src/hub_ui/tests.rs, rotland_ui/src/camp_ui/jobs/mod.rs, rotland_ui/src/camp_ui/guild/tasks_ui.rs, rotland_ui/src/map_ui/draw.rs, game_camp/src/map/job_pins.rs, rotland/src/app/minimap_draw.rs, game/tests/all/job_pin_tests.rs, tools/README_TOOLS.md, tasks/R60-11-fix-pass.md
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

## Gate report
(the gate writes this)
