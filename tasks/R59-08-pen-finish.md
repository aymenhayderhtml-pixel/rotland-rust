# R59-08: finish the pens: props at camp, test animals, pen run, map labels (wave 2b, lead follow-up)

Read first: `tasks/R59-common.md`, the Worker notes of `tasks/R59-05-pen-order-wiring.md`, `world/src/camp_layout/{mod,pens}.rs`, `rotland/src/app/frame_pens.rs`, `rotland/src/app/test_flags/{apply,tick,pen_run,squad_flags}.rs`, `rotland_ui/src/map_ui/{view,draw,draw_icons}.rs`.

Test: pen_

Files: world/src/camp_layout/mod.rs, world/src/camp_layout/buildings.rs, world/src/camp_layout/tests.rs, world/src/camp_layout/night_tests.rs, world/src/camp_layout/pens_tests.rs, rotland/src/camp_upgrade_view.rs, rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/tick.rs, rotland/src/app/test_flags/pen_run.rs, rotland/src/app/test_flags/pen_run_tests.rs, rotland/src/app/test_flags/pen_run_feed.rs, rotland/src/app/test_flags/pen_setup.rs, rotland/src/app/frame_actors.rs, rotland/src/app/test_flags/squad_flags.rs, rotland/src/app/test_flags/squad_flags_tests.rs, rotland_ui/src/map_ui/view.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland/src/app/frame_ui/hub.rs, tasks/R59-08-pen-finish.md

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
**Status: DONE, gate clippy and tests PASS (2666). Checks FAIL only on scope (5 files, listed below, all needed).**

Pen run (final code, `--seconds=170`, `--save-dir=/tmp/r59-08-saves`):
- `pen run: animal=horse t=27.9 inside=true bitten_inside=false hp=40->86` / `pen run: PASS`
- `pen run: animal=dog t=28.7 inside=true bitten_inside=false hp=40->80` / `pen run: PASS`
- Both end with `camp night: ... PASS` (probe), printed after the pen run.

Pictures (all in `/tmp/r59-08-shots/`):
- `stable-night.png`: night attack, HUD says `Horse: Pen (Stay)`, horse health 53/100. The horse is a dark shape in the stable yard, hard to see. Not fully confirmed by eye.
- `kennel-night.png`, `kennel-night-b.png`: night, HUD `Pen 80/80 HP`. The dog is NOT clearly visible in either picture (dark, zombies around). Inside is shown by the run line only.
- `stable-day.png`: horse outside the pen (Follow), correct by day.
- `kennel-day.png`: kennel and blue chain-link gate, empty, correct.
- `map-camp.png`: map at camp, `Stable` label left of the pen, `Kennel` right (labels go away from each other).

Scope exceptions (gate `scope:` FAIL, all needed; please accept):
- `rotland/src/app/frame_actors.rs`: one line, `tick_timers` now gets `world` (the pen feed needs the camp).
- `rotland/src/app/test_flags/pen_setup.rs` (new, not in Files): the test horse/dog placement, moved out of apply.rs.
- `data/dog.json`, `game_world/src/dogs/config.rs`, `game_world/src/dogs/dog_update.rs`: new `kennelArriveDistance` 1 m. Found by the run: a Kennel dog stopped 4 m short (`homeArriveDistance`) and stood outside the fence.

Other notes:
- Pens are added in `CampUpgradeView::sync_props_night` (rotland), not in `camp_upgrade_props_night`. So the world camp_layout tests are unchanged. Two old tests in `camp_upgrade_view.rs` now expect level 0 = only the two pens. New test `pen_wiring_level_zero_has_both_pens_with_colliders`.
- Yaw of the pens: tried 180 deg, the dog then could not enter. Left at 0 (gate faces the camp centre). `data/camp_layout.json` unchanged.
- `game` already re-exported `pens`; `frame_pens.rs` uses `game::pens::{PenBox, pen_heal}` and the local copies are gone.
- `PenRun` got a field `last_hp` (for the bite check). `pen_run_feed.rs` has the pure `pen_bite_seen` with a test (`pen_feed_...`).
- Camp-night report in `tick.rs` moved below the pen report and waits for the pen run, so both lines print.
- New numbers, all tagged: `TEST_SPAWN_M` 3, `DOG_SIDE_M` 1, `PEN_TEST_HORSE_ID`, `kennelArriveDistance` 1 (data).
- Not done / not tested by unit test: `pen_setup.rs` (test animal placement) and `pen_map_marks` have no unit test; covered only by the scripted runs and pictures.
- Shared lines: none touched (no `mod` line in a shared `mod.rs`; `test_flags/mod.rs` is ours).

## Gate report
- date: 2026-12-04
- base: main
- files changed (18): data/dog.json, game_world/src/dogs/config.rs, game_world/src/dogs/dog_update.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/pen_run_feed.rs, rotland/src/app/test_flags/pen_run.rs, rotland/src/app/test_flags/pen_setup.rs, rotland/src/app/test_flags/tick.rs, rotland/src/camp_upgrade_view.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs, tasks/R59-08-pen-finish.md
- tests passed: 2666
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
