# R54-05: split humanoid/src/animator.rs (1064 lines) into a folder of modules

Wave 1. Read first: `tasks/R54-common.md` (section B), `humanoid/src/animator.rs` (all of it, in parts: the struct at 45-95, the impl from 96), `humanoid/src/lib.rs` (module list, lead-only), `humanoid/src/core_tests.rs` (existing tests that cover the animator).

Test: humanoid

Files: humanoid/src/animator.rs, humanoid/src/animator/ (NEW folder: about 4 files, names by topic, e.g. `layers.rs`, `events.rs`, `pose.rs`, `ride_car.rs`; the helper picks topics from the function groups), tasks/R54-05-split-animator.md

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
(fill in: the grouping, the file list with line counts, the tests before and after, any private item a test used)

## Gate report
