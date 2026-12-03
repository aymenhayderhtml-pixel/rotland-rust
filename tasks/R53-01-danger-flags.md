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
(filled by the helper: names added, the hook line, seeds used, failing case, shared lines (none expected), what was not run)
