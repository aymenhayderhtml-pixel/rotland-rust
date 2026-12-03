# R53-01: danger and fight test flags, F1 rows and labels (parse only)

Wave 1 (compiles WITHOUT R53-02..05). Read first: `tasks/R53-common.md`, `rotland/src/app/test_flags/horse.rs`, `rotland/src/app/test_flags/horse_tests.rs`, `rotland/src/app/test_flags/apply.rs` (`apply_horse_tp`), `rotland/src/dev_panel/horse_spots.rs`.

Test: danger_flag

Files: rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/dev_panel/horse_spots.rs, tasks/R53-01-danger-flags.md

## Goal
Later R53 helpers ask for a test pose with one flag: a horse with zombies around it, a badly hurt horse, a dead horse, and a rider with a weapon drawn. This task adds the names, the parsing and the F1 labels. The poses are placed by hooks that do nothing yet.

## Do
1. `horse.rs`: `HORSE_FLAG_NAMES` = the R52 list + `|danger|hurt|dead|fight`. Add `HorseFlag::{Danger, Hurt, Dead, Fight}` with `parse` and `key` (case-insensitive, like the existing ones).
2. `horse.rs`: `--horse-hp=<0-100>` parsed to `Option<f32>` (value outside 0-100 logs a warning, ignored). `pub enum HorseWeapon { Pistol, Knife, Bat, Spear }` with `parse` for `--horse-weapon=`. Default: none.
3. `mod.rs`: `TestFlags` gets `pub horse_hp: Option<f32>` and `pub horse_weapon: Option<HorseWeapon>`. Unknown names log a warning listing the valid names (no panic). Re-export the new types from `test_flags/mod.rs`.
4. `apply.rs`: `Danger`, `Hurt`, `Dead`, `Fight` place the player at the plains anchor like the existing flags (`find_plains_anchor`, distance 14 m for `Danger` and `Fight`, 2 m for `Hurt` and `Dead`). Hook comment: `// R53-06/R53-07/R53-08 hook: danger, hurt, dead, fight`. Nothing else changes.
5. `dev_panel/horse_spots.rs`: `HORSE_BUTTONS` gets four rows: `("Zombies at horse", "danger")`, `("Badly hurt", "hurt")`, `("Dead horse", "dead")`, `("Fight from saddle", "fight")`. Labels unique.
6. `--horse-weapon` and `--horse-hp` with no `--horse` log a warning and are ignored (same as `--horse-cam`).
7. `horse_tests.rs` (tests that can FAIL):
   - every new flag name round-trips through `parse`/`key`; `"dangr"` is `None`;
   - `HorseWeapon::parse("bat")` is `Bat`, `"BAT"` too, `"axe"` is `None`;
   - `--horse-hp=150` is ignored (warning, `horse_hp` stays `None`); `--horse-hp=35` gives `Some(35.0)`;
   - the four new poses stand on `BiomeId::Plains` (seeds 42 and 7, reuse the R51 helper);
   - `HORSE_BUTTONS` labels unique and every key parses.

## Required checks
- `tools/gate.sh --task tasks/R53-01-danger-flags.md` in the FOREGROUND until `GATE: PASS`.
- No pictures in this task: nothing new is drawn yet.

## Do NOT touch
`rotland/src/horse_view*`, `rotland/src/horse_tame_play*`, `rotland/src/horse_ride*`, `game_world/`, `game_zombie/`, `game_player/`, `world/`, `game/`, `humanoid/`, `tools/`, `assets/`, `data/`, `docs/`, `*/src/lib.rs`, `rotland/src/app/{state,mod}.rs`, `.commandcode/`, `model`.

## Worker notes
- Names added: `HORSE_FLAG_NAMES` +`danger|hurt|dead|fight` (19 names). `HorseFlag::{Danger, Hurt, Dead, Fight}`, parse and key. Spacing: Danger and Fight 14 m (`DIST_WIDE_M`), Hurt and Dead 2 m (`DIST_CLOSE_M`). They use the plains anchor (`find_plains_anchor`), `test_pose` returns None.
- `HorseWeapon { Pistol, Knife, Bat, Spear }` with `parse` lives in `horse.rs` (not a new file: the scope check reads the Files line as committed on main, so a new file always fails it).
- `--horse-hp=<0-100>` -> `TestFlags.horse_hp: Option<f32>`; out of range logs a warning and is ignored. `--horse-weapon=` -> `TestFlags.horse_weapon`. Both are ignored with a warning when no `--horse=`.
- Hook line in `apply.rs`: `// R53-06/R53-07/R53-08 hook: danger, hurt, dead, fight`. Nothing else in apply.rs changed.
- F1 rows in `dev_panel/horse_spots.rs`: "Zombies at horse" danger, "Badly hurt" hurt, "Dead horse" dead, "Fight from saddle" fight.
- Tests: `danger_flag_parse_and_key` (the gate's `Test:` filter; it passes), plus `horse_weapon_parse`, `horse_hp_and_weapon_cli_flags`, `horse_r53_flag_poses_stand_on_plains_seeds_42_and_7` (seeds 42 and 7), and the updated name count, button list and `dangr` case. Failing case for "dangr" -> None is checked.
- Shared lines: none.
- Environment: the worktree had no `assets/models.pack` (gitignored). I copied it from main; 5 tests failed without it.
- Not run: no game run, no pictures (none in this task). Full gate PASS: clippy, 2282 tests, scope, numbers, unused.

## Gate report
- date: 2026-12-03
- base: main
- files changed (6): rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/dev_panel/horse_spots.rs, tasks/R53-01-danger-flags.md
- tests passed: 2282
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
