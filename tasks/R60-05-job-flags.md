# R60-05: test flags for the job board (pure parse, wave 1)

Wave 1. Read first: `tasks/R60-common.md`, `rotland/src/app/test_flags/mod.rs` (the `TestFlags` struct and how flags are parsed; 352 lines), `rotland/src/app/test_flags/parse.rs` (the `args.value(...)` helper), `rotland/src/app/test_flags/camp_pose_tests.rs` (test style), `rotland/src/app/test_flags/camp_pen_pose.rs` (a small flag file for the style). Look at how R59-04 added its flags (`squad_flags.rs`) for the pattern.

Test: job_flag

Files: rotland/src/app/test_flags/job_flags.rs, rotland/src/app/test_flags/job_flags_tests.rs, rotland/src/app/test_flags/mod.rs, tasks/R60-05-job-flags.md

## Goal
Flags that the pictures and the scripted check use. Parsing only in this task; the actions are applied in R60-06 (`--job-tab`, `--job-demo`) and R60-07. Lets every helper take the same pictures later.

## Do
1. `job_flags.rs` (NEW, under 150 lines):
   - `pub enum JobTabFlag { Quick, Field, Radio }` (Copy, Eq, Debug).
   - `pub fn parse_job_tab(raw: &str) -> Option<JobTabFlag>`: accepts `quick`, `field`, `radio` (case-insensitive). Anything else = None.
   - `pub const JOB_TAB_FLAG_NAMES: &str = "quick, field, radio";` (used in the warning).
2. `mod.rs`: add fields to `TestFlags`: `pub job_tab: Option<JobTabFlag>` (from `--job-tab=<name>`; an unknown name logs `log::warn!("--job-tab: unknown tab '{raw}' (expected {JOB_TAB_FLAG_NAMES})")` the same way `--camp-pose` does at `mod.rs:261-264`) and `pub job_demo: bool` (from the bare flag `--job-demo`). Add `mod job_flags;` (this file owns `test_flags/mod.rs` for this task) and the `pub use` if needed by R60-06.
3. Parse both in the same place where the other flags are parsed (grep `--camp-pose` in `mod.rs`).
4. `--job-demo` means: "add one accepted demo job of each kind on start (test only)". Only record the flag here.

## Tests (`job_flags_tests.rs`, NEW; prefix `job_flag_`)
- `job_flag_parses_three_tabs` (quick, field, radio; case-insensitive).
- `job_flag_unknown_tab_is_none`.
- `job_flag_names_string_lists_all_three` (the constant contains "quick", "field", "radio").
- `job_flag_default_is_none_and_false` (a `TestFlags` built with no args has `job_tab: None`, `job_demo: false`; use the existing test helper that builds flags from a list, see `camp_pose_tests.rs`).

## Do not
- Do not apply the flags anywhere (no UI, no state). Do not touch `startup.rs`, `apply.rs`, or the camp/hub code.
- No `pkill`. No game run needed for this task.

## Worker notes
- Flags added to `TestFlags` (`rotland/src/app/test_flags/mod.rs`):
  - `--job-tab=quick|field|radio` -> `job_tab: Option<JobTabFlag>` (unknown name logs a warning, value is None). Constant `JOB_TAB_FLAG_NAMES = "quick, field, radio"`.
  - `--job-demo` (bare flag) -> `job_demo: bool`. Recorded only, not applied (R60-06 / R60-07).
  - `JobTabFlag` is re-exported `pub(crate)` from `test_flags/mod.rs` for R60-06.
- New files: `test_flags/job_flags.rs` (parser), `test_flags/job_flags_tests.rs` (5 tests, all prefixed `job_flag_`). Both are wired in `mod.rs`, which is in this task's Files list, so no lead-only lines were needed.
- Shared lines: none.
- Setup note: the worktree had no `assets/models.pack` (gitignored), so the full gate's pack tests failed on the first run. I copied it from `/home/aymen/Documents/rotland-rust/assets/models.pack` into this worktree (not committed). The gate then passed.
- Open questions: none.
- `mod.rs` is now 370 lines (over the ~300 guideline, already at 352 before this task). Not split here; the lead may want to move flag fields into their own file in a later round.

## Gate report
- date: 2026-12-05
- base: main
- files changed (4): rotland/src/app/test_flags/job_flags.rs, rotland/src/app/test_flags/job_flags_tests.rs, rotland/src/app/test_flags/mod.rs, tasks/R60-05-job-flags.md
- tests passed: 2682
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
