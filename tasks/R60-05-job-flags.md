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
(fill in: flag names, lead-only lines: the test `mod` line if the test file needs one in its own `mod.rs` (it is listed), open questions)

## Gate report
(the gate writes this)
