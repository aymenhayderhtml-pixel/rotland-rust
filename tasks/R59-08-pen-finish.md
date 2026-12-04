# R59-08: finish the pens: props at camp, test animals, pen run, map labels (wave 2b, lead follow-up)

Read first: `tasks/R59-common.md`, the Worker notes of `tasks/R59-05-pen-order-wiring.md`, `world/src/camp_layout/{mod,pens}.rs`, `rotland/src/app/frame_pens.rs`, `rotland/src/app/test_flags/{apply,tick,pen_run,squad_flags}.rs`, `rotland_ui/src/map_ui/{view,draw,draw_icons}.rs`.

Test: pen_

Files: world/src/camp_layout/mod.rs, world/src/camp_layout/buildings.rs, world/src/camp_layout/tests.rs, world/src/camp_layout/night_tests.rs, world/src/camp_layout/pens_tests.rs, rotland/src/camp_upgrade_view.rs, rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/tick.rs, rotland/src/app/test_flags/pen_run.rs, rotland/src/app/test_flags/pen_run_tests.rs, rotland/src/app/test_flags/pen_run_feed.rs, rotland/src/app/test_flags/squad_flags.rs, rotland/src/app/test_flags/squad_flags_tests.rs, rotland_ui/src/map_ui/view.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland/src/app/frame_ui/hub.rs, tasks/R59-08-pen-finish.md

## Do
1. Place the stable and kennel at camp, always present (not level-gated), WITH their colliders (same list as the models) and drawn in game. Pick the cleanest place (the base camp prop list, or `camp_upgrade_props_night`). Update the old tests that assumed "level 0 = no props": they must still check upgrade props only (filter out the two pen models), never delete a check. Add a test that both pens are present with colliders at level 0.
2. `game/src/lib.rs` now re-exports `pens`: delete the local copies `pen_contains` / `heal_in_pen` in `frame_pens.rs` and use `game::pens`.
3. Flags `--horse-hp-frac` and `--dog-hp-frac`: if the test session has no tamed horse / no dog, create a tamed, unridden horse (or a dog on Follow) near the player inside camp, then set its HP. Only under these flags.
4. Pen run: write `pen_run_feed.rs` and call it from `test_flags/tick.rs` (next to the `camp_night_run` step) so `--pen-run=horse|dog` prints `pen run:` lines and quits.
5. Map: "Stable" and "Kennel" labels at the pen centres when the map shows camp (~30 lines).
6. Gate: `tools/gate.sh --task tasks/R59-08-pen-finish.md --quick` while fixing, then full until GATE: PASS.
7. Run both (each under 3 min), `flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r59-08-saves --camp-levels=1,0,0,0,0 --camp-night=probe --hour=21 --camp-pose=stable --horse-hp-frac=0.4 --pen-run=horse --seconds=170` and `... --camp-pose=kennel --dog-hp-frac=0.5 --pen-run=dog ...`. Take pictures (`--shot`) of: stable with the horse inside at night, kennel with the dog inside at night, stable by day, kennel by day, map at camp. LOOK at each: animals stand inside, not through walls or floating. FAIL: fix; second failure: write FAULT with the lines.

## Do not
No sounds, no light sources, never real save folders, no enum renames, do not commit `assets/models.pack`.

## Worker notes
(fill: pen run lines, picture paths, anything not seen)
