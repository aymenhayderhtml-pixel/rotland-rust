# R61-07: test flags for storage and noise, parse only (wave 2)

Wave 2. Read first: `tasks/R61-common.md` (Other facts: test flags; Shared names 07), `rotland/src/app/test_flags/job_flags.rs` (the R60-05 pattern: parse only, a name list, a warning for unknown values), `rotland/src/app/test_flags/mod.rs:80-100` (the flag struct fields, e.g. `spawn_zombie`) and `:320-345` (how `args.value(...)` and `args.flag(...)` are read), `rotland/src/app/test_flags/job_flags_tests.rs` (how the parse tests are written, if it exists).

Test: storage_flag_

Files: rotland/src/app/test_flags/storage_flags.rs, rotland/src/app/test_flags/mod.rs, tasks/R61-07-test-flags.md

(Parse only. Task 08 applies `--storage=`; task 10 applies `--noise-demo`. Both read the fields this task adds.)

## Goal
Two picture flags that only PARSE in this round: `--storage=car|saddlebags|hold` (which storage screen to open with demo items) and `--noise-demo` (fill the minimap with demo rings). Nothing applies them yet, so the game does not change.

## Do
1. NEW `rotland/src/app/test_flags/storage_flags.rs` (under 120 lines):
   - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum StorageDemo { Car, Saddlebags, Hold }`.
   - `pub const STORAGE_NAMES: &[&str] = &["car", "saddlebags", "hold"];` (the warning lists them).
   - `pub fn parse_storage(value: &str) -> Option<StorageDemo>` (exact lower-case match; `None` otherwise).
   - `pub fn storage_flag_warning(value: &str) -> String` returning the warning text `--storage=<x>: unknown name; use car, saddlebags or hold` for a bad value (the caller logs it with `log::warn!`, as the other flags do).
2. `rotland/src/app/test_flags/mod.rs`: add two fields to the flag struct: `pub storage: Option<StorageDemo>` and `pub noise_demo: bool`. Read them in the parse function next to `spawn_zombie` (`:331-333`) with the same helper style: `--storage=` through `args.value("--storage")`, `--noise-demo` through the existing bool-flag helper (grep how `tp_rescue` or another bool flag is read). Log the warning for a bad `--storage` value (parse returns None, the field stays None). `mod.rs` is 372 lines: add ONLY these lines plus `mod storage_flags;` and `pub use`. Nothing else.
3. `game/tests` cannot reach `rotland::app::test_flags` (the `rotland` crate is a binary). So the parse tests go INLINE at the bottom of `storage_flags.rs` under `#[cfg(test)] mod tests`, with names starting `storage_flag_`. `game/tests/all/storage_flag_tests.rs` is NOT needed: remove it from Files and do not add a `main.rs` line for it. (If the helper finds that `rotland` tests are not compiled by `cargo test` the way `job_flags_tests.rs` is, say so in Worker notes and stop.)

## Tests (inline, prefix `storage_flag_`)
- `storage_flag_parses_the_three_names` (car, saddlebags, hold -> Some).
- `storage_flag_rejects_other_text` (`Car`, `horse`, `""` -> None).
- `storage_flag_warning_names_the_options` (the warning contains `car`, `saddlebags`, `hold`).
- `storage_flag_default_is_none_and_noise_off` (default flag struct: storage None, noise_demo false; use the existing `Default` or the parse of empty args).

## Do not
- Do not apply the flags anywhere (no `apply.rs` edit: task 08 and 10 do that).
- No logging except the one warning in `mod.rs` (use the same `log::warn!` style as neighbours).

## Worker notes
- Files: `rotland/src/app/test_flags/storage_flags.rs` (new, about 75 lines: `StorageDemo`, `STORAGE_NAMES`, `parse_storage`, `storage_flag_warning`, inline tests), `rotland/src/app/test_flags/mod.rs` (added `mod storage_flags;`, `pub(crate) use storage_flags::StorageDemo;`, two struct fields, one `let storage = ...` parse block with a warning, two lines in the `Self { ... }` literal), this task file.
- Flag struct fields: `pub storage: Option<StorageDemo>` (from `args.value("--storage")`, trimmed, warns with `log::warn!` on a bad name, `None` stays None) and `pub noise_demo: bool` (from `args.flag("--noise-demo")`, the same bool helper as `--job-demo`).
- Defaults: `TestFlags` derives `Default`, so `storage` is None and `noise_demo` is false with no extra code. Tested in `storage_flag_default_is_none_and_noise_off`.
- Tests: inline in `storage_flags.rs` (`rotland` is a binary; `cargo test` runs its inline tests, the gate ran 4 tests with filter `storage_flag_`). `game/tests/all/main.rs` untouched. No lead lines needed for the gate.
- Nothing applies the flags yet (tasks 08 and 10 read these two fields).
- Lead lines: none.
- Known issues: none. `mod.rs` is now about 390 lines (was 372), as the task allowed.

## Gate report
- date: 2026-12-05
- base: main
- files changed (3): rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/storage_flags.rs, tasks/R61-07-test-flags.md
- tests passed: 2800
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
