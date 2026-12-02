# R52-01: ride test flags, F1 rows and labels (parse only, no riding yet)

Wave 1 (compiles WITHOUT R52-02..05). Read first: `tasks/R52-common.md`, `rotland/src/app/test_flags/horse.rs`, `rotland/src/app/test_flags/horse_tests.rs`, `rotland/src/app/test_flags/apply.rs` (`apply_horse_tp`), `rotland/src/dev_panel/horse_spots.rs`.

Test: ride_flag

Files: rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/dev_panel/horse_spots.rs, tasks/R52-01-ride-flags.md

## Goal
Every later R52 helper can ask for a test pose with one flag. This task adds the names, the parsing and the F1 labels. The poses themselves are placed by a hook that does nothing yet (the riding code comes in R52-07 and R52-08).

## Do
1. `horse.rs`: extend `HORSE_FLAG_NAMES` to `"herd|coats|clips|approach|feed|follow|stay|tame|home|scare|ride|mount|gaits|solid|care"`. Add `HorseFlag::{Ride, Mount, Gaits, Solid, Care}` with `parse` and `key` (case-insensitive, same as the existing ones).
2. `horse.rs`: add `pub enum HorseGait { Idle, Walk, Trot, Gallop }` with `parse` (for `--horse-gait=`) and `pub enum HorseCam { Side, Front, Back }` with `parse` (for `--horse-cam=`). Default gait `Walk`, default cam `Side`.
3. `mod.rs`: `TestFlags` gets `pub horse_gait: Option<HorseGait>` and `pub horse_cam: Option<HorseCam>`. Unknown values log a warning that lists the valid names (no panic).
4. `apply.rs`: for `Ride`, `Mount`, `Gaits`, `Solid`, `Care` the player goes to the same pose spot as the existing flags, facing the anchor, with a hook comment: `// R52-07/R52-08 hook: ride, mount, gaits, solid, care`. Nothing else changes; the existing flags behave exactly as before.
5. `dev_panel/horse_spots.rs`: `HORSE_BUTTONS` gets three rows with labels: `("Ride pose", "gaits")`, `("Mount", "mount")`, `("Solid", "solid")`. Labels are unique. `draw_row` already uses `DevAction::TeleportPose`.
6. `horse_tests.rs`: tests that can FAIL:
   - every new name round-trips through `parse`/`key`; an unknown name gives `None` (use `"ridd"` as the unknown);
   - `HorseGait::parse("gallop")` is `Gallop`, `"GALLOP"` too, `"run"` is `None`;
   - `HorseCam::parse("back")` is `Back`, `"top"` is `None`;
   - every new `HorseFlag` pose stands on `BiomeId::Plains` at its stated distance (reuse the R51 helper, with seeds 42 and 7);
   - `HORSE_BUTTONS` labels are unique and every key parses as a `HorseFlag`.

## Required checks
- `tools/gate.sh --task tasks/R52-01-ride-flags.md` in the FOREGROUND, until `GATE: PASS`.
- No pictures in this task: nothing is drawn that is new yet.

## Do NOT touch
`rotland/src/horse_view*`, `rotland/src/horse_tame_play*`, `game_world/`, `world/`, `game/`, `humanoid/`, `tools/`, `assets/`, `data/`, `docs/`, `*/src/lib.rs`, `rotland/src/app/{state,mod}.rs`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- `--horse=solid` and `--horse=gaits` are used later for pictures. For that reason they must stand on an open plains spot, not in a town (reuse `find_plains_anchor`).
- If `--horse-cam` is given with no horse flag, log a warning and ignore it.

## Worker notes
- Names added: `HorseFlag::{Ride, Mount, Gaits, Solid, Care}` (keys `ride|mount|gaits|solid|care`), `HorseGait {Idle, Walk (default), Trot, Gallop}` with `parse`, `HorseCam {Side (default), Front, Back}` with `parse`. Both re-exported from `test_flags/mod.rs`; `TestFlags` has `horse_gait` and `horse_cam`.
- Stand distances: Ride, Gaits, Solid 14 m (`DIST_WIDE_M`); Mount, Care 2 m (`DIST_CLOSE_M`). All five use `find_plains_anchor` (the `_` arm), so none stands in a town. No new numbers.
- `--horse-cam` with no `--horse` logs a warning and is ignored (lead fix). `--horse-gait` with no `--horse` is accepted silently: the lead fix named only the cam, so I did not add a warning for the gait. Ask if wanted.
- Hook: `rotland/src/app/test_flags/apply.rs`, in `apply_horse_tp`, line `// R52-07/R52-08 hook: ride, mount, gaits, solid, care`. `test_pose` returns `None` for the five new flags, so the pose is the plain spot.
- F1 rows: `HORSE_BUTTONS` = Wild herd/herd, Ride pose/gaits, Mount/mount, Solid/solid. `horse_spots` is cached once per panel open, so the extra anchor scans cost nothing per frame.
- Seeds: 42 and 7 in `horse_ride_flag_new_poses_stand_on_plains_seeds_42_and_7`, the only test matching `ride_flag`. Other new tests: gait/cam parse and default, CLI gait/cam flags (including cam ignored without a spot).
- Failing case: the updated names test (count 15, `ridd` unknown) and the button test (four rows) would fail on the R51 code (count 10, `ride` valid, one button). This is by inspection; I did not run the old code.
- Shared files: none touched, no lines added or reverted.
- Not run: no game run and no pictures (the task says none). `gate.sh --quick` then the full gate: PASS (2151 tests).

## Gate report
- date: 2026-12-02
- base: main
- files changed (5): rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/dev_panel/horse_spots.rs
- tests passed: 2151
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
