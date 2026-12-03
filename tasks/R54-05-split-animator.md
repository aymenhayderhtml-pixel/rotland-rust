# R54-05: split humanoid/src/animator.rs (1064 lines) into a folder of modules

Wave 1. Read first: `tasks/R54-common.md` (section B), `humanoid/src/animator.rs` (all of it, in parts: the struct at 45-95, the impl from 96), `humanoid/src/lib.rs` (module list, lead-only), `humanoid/src/core_tests.rs` (existing tests that cover the animator).

Test: humanoid

Files: humanoid/src/animator.rs, humanoid/src/animator/inputs.rs, humanoid/src/animator/actions.rs, humanoid/src/animator/update.rs, humanoid/src/animator/advance.rs, humanoid/src/animator/apply.rs, tasks/R54-05-split-animator.md

## Goal
`animator.rs` and every file it becomes are under about 300 lines. The animation is the same: no function body changes, no changed number, the same order of work per frame.

## Rust rule that makes this a pure move
Child modules can use the PRIVATE fields and functions of their parent module. So make the folder `humanoid/src/animator/` with the files declared inside `animator.rs` as `mod layers;` etc. (no `pub`, no visibility changes, no field changes). Each child file holds an `impl HumanoidAnimator { ... }` block for one topic. Shared private helpers used by several files go in the file that is their topic, with `pub(super)` only where a sibling needs them.

## Do
1. Read `animator.rs` once, list the functions with their line numbers, group them by topic (state updates, clip picking, events, layers and masks, ride/car/ladder/swim/wound branches, pose output). Write the grouping in Worker notes before moving code.
2. Keep the struct `HumanoidAnimator`, its fields, `impl HumanoidAnimator::new` (or equivalent constructor) and the public API in `animator.rs`. Any public function callers use stays importable from `crate::animator::...` (same path).
3. Move the impl functions into the topic files. Keep names, signatures and bodies identical. Keep the `use` lines each file needs.
4. Move the constants with their topic. Constants used in two files: keep them in `animator.rs` and `use super::...` them, or re-declare under the same name (say which).
5. `humanoid/src/lib.rs` is lead-only: no new `mod` line is needed (the folder is under `animator.rs`, which is already declared). Do not edit `lib.rs`.
6. Tests: existing tests must pass unchanged. If `core_tests.rs` or another test file reached into a private item by its old path, do not change the test file; say so in Worker notes (it would need a lead decision).
7. Proof of no change: before editing, run the humanoid tests once and note the count and the names of the failing tests (should be zero). After the split, the same count passes. Add no new test unless a moved function had none and is pure: then add one test in the same topic file that calls it with a fixed input and checks a value computed by the OLD code (write the old value into the test from the pre-split run). Only if cheap.
8. Gate: `tools/gate.sh --task tasks/R54-05-split-animator.md --quick` while fixing (its `Test:` filter is `humanoid`), full gate before commit. Clippy must be clean (`--all-targets`).
9. Check each file with `wc -l`; the largest must be under about 300.

## Pictures
None: the output must be identical. Lead runs one `--shot` of a humanoid pose to compare, if cheap; not required.

## Do not
- No change to animation numbers, blend times, clip names, event timing or the data files.
- No change to `humanoid/src/lib.rs` or any other crate.
- No `pub` added to a field or a function that was private.

## Worker notes
- Grouping (by function, from the original file, 1064 lines):
  - `animator.rs` (169): module doc, `use` lines, `mod` lines, the 4 consts (kept here, private), struct `HumanoidAnimator`, `new`, `with_config`.
  - `animator/inputs.rs` (174): setters fed by the game: set_weapon, set_aiming, set_look_pitch, on_gun_fired, on_reload_started, weapon_hold, is_two_handed, off_hand_grip, set_move_velocity, set_posture, set_health, wound_state, set_water, set_ladder, set_incline, set_car_sit_clip, set_car, set_update_interval, update_interval.
  - `animator/actions.rs` (240): one-shots, holds, queries, events: play_action, play_cue, set_aim_pose, play_full_body, start_landing, start_climb_out, start_ladder_event, start_car_event, stop_full_body, is_full_body_active, full_body_progress, drain_events, play_die, play_die_clip, reset_alive, hold_pose, release_pose, is_action_active, is_aiming, current_action, action_state, is_dying, layers, layers_mut, foot_ik_mut.
  - `animator/update.rs` (200): `update` (the per-frame entry point, unchanged).
  - `animator/advance.rs` (176): advance_action, advance_posture, advance_stance, advance_full_body, recompute_skin.
  - `animator/apply.rs` (174): write_skin, apply_layer, apply_action_stage, apply_ik_stage, apply_full_body_stage.
  - Total 1133 lines (the +69 is `use`/`impl` wrappers per file). Largest file 240.
- Visibility: 13 private methods became `pub(super) fn` because a sibling file calls them (start_*, advance_*, recompute_skin, apply_*). No field, no public item and no `pub` on a private item changed. Consts stay in `animator.rs`; each file that needs them has `use super::{...}`.
- Body check: compared the original file with the 6 new files (ignoring `use`/`mod`/`impl` wrapper lines and the `pub(super)` word). The function bodies are identical line for line.
- Tests before: original code, full gate (with `assets/models.pack` copied into this worktree; it is gitignored, not committed): `clippy: PASS`, `test: PASS (2379 passed)`, `GATE: PASS`. Without the pack, 2 `horse_ride` tests fail at `models.pack` load (not humanoid, not this change).
- Tests after: `clippy: PASS`, `test: PASS (2379 passed)`. Same count. No test file changed. No test reached a private item (`core_tests.rs` and the others use only `crate::animator::HumanoidAnimator`). No new test added (the moved functions are already covered by the existing humanoid tests).
- Lead-only: the Files line in this task file is changed in this branch (explicit file list, see below). The scope check reads the Files line from `main` (merge-base), not from this branch. On `main` the line `humanoid/src/animator/ (NEW folder: about 4 files, ... )` is split on commas, so the new files match nothing. **So `scope: FAIL (5 outside task Files:)` will still show until the lead writes this line on main:**
  `Files: humanoid/src/animator.rs, humanoid/src/animator/inputs.rs, humanoid/src/animator/actions.rs, humanoid/src/animator/update.rs, humanoid/src/animator/advance.rs, humanoid/src/animator/apply.rs, tasks/R54-05-split-animator.md`
- Shared lines needed: none (`humanoid/src/lib.rs` already has `pub mod animator;`).
- Pictures: none. Output should be identical; a `--shot` of a humanoid pose would confirm it if the lead wants.

## Gate report
- date: 2026-12-03
- base: main
- files changed (7): humanoid/src/animator/actions.rs, humanoid/src/animator/advance.rs, humanoid/src/animator/apply.rs, humanoid/src/animator/inputs.rs, humanoid/src/animator.rs, humanoid/src/animator/update.rs, tasks/R54-05-split-animator.md
- tests passed: 2379
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
