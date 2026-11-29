# R47-04: Split rotland/src/camp.rs into small files (pure move)

`rotland/src/camp.rs` is 717 lines (AGENTS rule: files about 300 lines, one topic per module). Split it into a folder of files, each under about 300 lines. Behaviour does not change. Nothing outside the camp module changes.

Read first: `tasks/R47-common.md`. Wave 1 (runs in parallel with 02 and 05: no shared files).

Test: camp

Files: rotland/src/camp.rs, rotland/src/camp/, tasks/R47-04-split-camp.md

## What is true today (scout 2026-11-29)
- `rotland/src/camp.rs` (717 lines). Layout by line:
  - 1-13: imports; `const BED_REACH` at line 9.
  - 15-17: `#[path = "guild_play.rs"] pub mod guild_play;` and `pub use guild_play::GuildPlay;`.
  - 19-21: `#[path = "camp_upgrade_view.rs"] pub mod camp_upgrade_view;` and `pub use camp_upgrade_view::CampUpgradeView;`.
  - 23-51: `pub struct Camp` (all fields private except `pub` ones; the fields are used by the child files, so keep them where they are).
  - 53-600: one `impl Camp` block with: `new` 54, `tick` 94, `on_zombie_killed` 108, `on_death` 115, `apply` 123, `craft_tick` 199, `bed_in_front` 214, `farm_interact` 231, `save_into` 274, `load_from` 303, `effects` 371, `tick_upgrades` 375, `apply_guild` 380 (private), `levels` 429, `upgrade_name` 439, `upgrades_to_save` 449, `load_upgrades_from_save` 465, `upgrades_view` 489.
  - 603-614: free fns `done_line` and `label`.
  - 616-717: `#[cfg(test)] mod tests` (helper `flat` at 620; tests at about 625, 664, 698).
- The only users of the crate path `crate::camp::` are in `rotland/src/play.rs` (lines 80 and 150: `crate::camp::Camp`, `crate::camp::Camp::new`). Keep `crate::camp::Camp`, `crate::camp::GuildPlay` and `crate::camp::CampUpgradeView` working.
- `game_camp/` is a different crate with its own `camp` module. Do not touch it.

## Layout to use (recommended, keeps the `#[path]` lines valid)
Keep `rotland/src/camp.rs` as the module root (NOT `camp/mod.rs`). Child files go in the `rotland/src/camp/` folder, declared from `camp.rs` as `mod actions;` etc. This way `#[path = "guild_play.rs"]` and `#[path = "camp_upgrade_view.rs"]` still resolve to `rotland/src/`. (If you choose `camp/mod.rs` instead, those two paths must become `../guild_play.rs` and `../camp_upgrade_view.rs`. The root-file layout avoids that.)

Suggested files (check the line counts after the move; move lines, do not rewrite them):
- `camp.rs` (root): imports, the `#[path]` modules and re-exports (15-21), `const BED_REACH`, `struct Camp` (23-51), `new`, `tick`, `on_zombie_killed`, `on_death` (54-122), `done_line` and `label` (603-614), and `mod actions; mod save; mod upgrades; #[cfg(test)] mod tests;`. About 150 lines.
- `camp/actions.rs`: `apply` (123-198), `craft_tick` (199-213), `bed_in_front` (214-230), `farm_interact` (231-273), `apply_guild` (380-428). About 200 lines.
- `camp/save.rs`: `save_into` (274-302), `load_from` (303-370). About 100 lines.
- `camp/upgrades.rs`: `effects` (371-374), `tick_upgrades` (375-379), `levels` (429-448), `upgrade_name` (439-448), `upgrades_to_save` (449-464), `load_upgrades_from_save` (465-488), `upgrades_view` (489-600). About 200 lines.
- `camp/tests.rs`: the test module body (616-717) with `use super::*;`. About 100 lines.
Each child file starts with its own `use` lines (copy only what that file needs; the compiler tells you what is missing or unused).

## Rules
1. Pure move. Same function bodies, same signatures, same visibility. Do not rename, do not change logic, do not add features.
2. Each `impl Camp { ... }` block in a child file is allowed: a child module can use the private fields of `Camp` because it is a descendant of `camp`.
3. A method that is private (`fn`, no `pub`) and is called from ANOTHER child file must become `pub(super)`. In the suggested layout `apply` (actions) calls `apply_guild` (actions too), so no change is needed there. Check the other calls with the compiler, and change only what the compiler asks for.
4. Keep `pub` items `pub`. `Camp` and its methods keep their visibility, so `play.rs` is untouched.
5. No `unwrap`/`expect` added. No new numbers.
6. Check no `#[path]` line changes. If the compiler says a module is not found, fix the path, do not move files.
7. Delete nothing else. `rotland/src/camp.rs` stays (it is the root).

## Checks
- `tools/gate.sh --task tasks/R47-04-split-camp.md --quick` (clippy and the `Test:` tests). Full gate before committing.
- The `Test: camp` filter runs the 3 camp tests (`camp_levels_matches_upgrades`, `upgrades_start_tick_save_roundtrip`, `hoe_tills_then_e_plants_waters_and_spacing_holds`). They must pass with the same names.
- Every file you create or touch is under 300 lines: `wc -l rotland/src/camp.rs rotland/src/camp/*.rs`.
- Scope: only the files in `Files:`. Do NOT edit `rotland/src/play.rs` or `rotland/src/main.rs` (main.rs already has `mod camp;`).

## Picture or game run
Not needed: pure move with the same tests. (The lead's final round check runs the game once.)

## Worker notes
- Done: pure move of `rotland/src/camp.rs` (717 -> 144 lines) into children declared from `camp.rs`:
  - `camp/actions.rs` (206): apply, craft_tick, bed_in_front, farm_interact, apply_guild.
  - `camp/persist.rs` (103): save_into, load_from. Named `persist`, NOT `save`: a module called `save` shadowed the `save` crate and broke the build.
  - `camp/upgrades.rs` (185): effects, tick_upgrades, levels, upgrade_name, upgrades_to_save, load_upgrades_from_save, upgrades_view.
  - `camp/tests.rs` (99): the 3 camp tests (body dedented, same names).
  - `camp.rs` root keeps imports, `#[path]` modules, re-exports, struct Camp, new/tick/on_zombie_killed/on_death, done_line, label, and the `mod` lines.
- Each child file uses `use super::*;` and one `impl Camp { ... }` block. No signature, visibility or body changed. No `pub(super)` was needed.
- Shared lines: none added (camp.rs stays the module root, so `rotland/src/main.rs` and `play.rs` are untouched).
- Gate: the first full run failed 8 `subway_*` tests with a panic from a stale world build (panic line 182 does not exist in current source or main). `touch world/src/lib.rs world/src/metro/subway.rs` forced a rebuild; the full gate then passed (1747 tests). No source changed by that touch. Lead: if the stale build comes back on merge, the same touch fixes it.
- Open questions: none.

## Gate report
- date: 2026-11-29
- base: main
- files changed (6): rotland/src/camp/actions.rs, rotland/src/camp/persist.rs, rotland/src/camp.rs, rotland/src/camp/tests.rs, rotland/src/camp/upgrades.rs, tasks/R47-04-split-camp.md
- tests passed: 1747
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
