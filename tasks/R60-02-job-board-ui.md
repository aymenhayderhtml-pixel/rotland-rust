# R60-02: Job board screen, 3 tabs, camp side (wave 1)

Wave 1. Read first: `tasks/R60-common.md`, `rotland_ui/src/camp_ui/draw_bounties.rs` (whole), `rotland_ui/src/camp_ui/guild/mod.rs` (whole, 113 lines), `rotland_ui/src/camp_ui/guild/tasks_ui.rs:46-60`, `rotland_ui/src/camp_ui/draw.rs:40-60` and `:105-160`, `rotland_ui/src/camp_ui/screen.rs`, `rotland_ui/src/camp_ui/state.rs`, `rotland_ui/src/camp_ui/action.rs`, `rotland_ui/src/camp_ui/view.rs` (struct only), `rotland_ui/src/camp_ui/tests.rs`, `rotland/src/camp/actions.rs:9-12` (match arms).

Test: job_board_ui

Files: rotland_ui/src/camp_ui/jobs/mod.rs, rotland_ui/src/camp_ui/jobs/tabs.rs, rotland_ui/src/camp_ui/jobs/radio_ui.rs, rotland_ui/src/camp_ui/jobs/tests.rs, rotland_ui/src/camp_ui/screen.rs, rotland_ui/src/camp_ui/draw.rs, rotland_ui/src/camp_ui/state.rs, rotland_ui/src/camp_ui/action.rs, rotland_ui/src/camp_ui/view.rs, rotland_ui/src/camp_ui/guild/mod.rs, rotland_ui/src/camp_ui/mod.rs, rotland/src/app/frame_ui/camp.rs, rotland/src/camp/actions.rs, tasks/R60-02-job-board-ui.md

## Goal
The camp board screen: the `Bounties` screen becomes the Job Board with three tabs. Quick = the existing bounty drawing, Field = the existing guild task column, Radio = new distress list. The Guild screen loses its task column and gets a button to the board.

## Do
1. `jobs/tabs.rs` (NEW): `JobTab { Quick, Field, Radio }` (Default Quick, Copy, Eq); labels "Quick Bounties", "Field Contracts", "Radio Distress"; `DistressRow`, `DistressTabInfo` exactly as in `tasks/R60-common.md` (section 02; Default derive; no game types here).
2. `state.rs`: add `pub job_tab: JobTab` (default Quick). `screen.rs`: keep the variant `Bounties`; change its title to "Job board" and `tab_name` to "Jobs". Do NOT rename the variant.
3. `jobs/mod.rs` (NEW): `pub fn draw_jobs(ui, state, view) -> Option<CampAction>`: a tab row (3 buttons, active one highlighted) then the body: Quick calls the existing `draw_bounties(ui, state, view)`; Field calls `draw_tasks_column` from the guild module with `view.guild()` (if `None`, a one-line "Guild records are not available" label, like `guild/mod.rs:21-29`); Radio calls `radio_ui::draw_radio(ui, state, &view.distress)`.
4. `jobs/radio_ui.rs` (NEW, under 200 lines): lists `view.distress.rows`. Each row: name, a status ("Accepted" or "Offered"), an Accept button (offered rows, only when `accepted < max_accepted`, else grey with "Full: 3 of 3" text from the info), or Abandon for accepted rows. Header line "Accepted N of M". Empty list: "No radio calls right now. New calls come at dawn." Returns `CampAction::AcceptDistress { id }` / `CampAction::AbandonDistress { id }`.
5. `draw.rs`: dispatch `CampScreen::Bounties => draw_jobs(ui, state, view)` (replaces the `draw_bounties` line at `:157`; `draw_bounties` stays used from jobs/mod.rs). Tab row labels come from `tab_name` (no change needed).
6. `guild/mod.rs`: the 3-column layout (`:37-44`) becomes 2 columns: recruits and shop. The tasks column is removed from this screen. Add a button at the top: "Open job board (Field Contracts)" that sets `state.job_tab = JobTab::Field` and `state.screen = CampScreen::Bounties` (use the existing `switch_tab` / `requested_screen` mechanism; grep it).
7. `action.rs`: add `CampAction::AcceptDistress { id: String }` and `CampAction::AbandonDistress { id: String }` (doc comments).
8. `view.rs`: add `pub distress: DistressTabInfo` to `CampView` (Default already derived or implement it). `rotland/src/app/frame_ui/camp.rs:27-44` literal: add `distress: Default::default(),` (R60-07 replaces it with the real value). `rotland/src/camp/actions.rs` `match action` (line 9): if there is no `_` arm, add `CampAction::AcceptDistress { .. } | CampAction::AbandonDistress { .. } => None,` (R60-06 replaces it). Write both in Worker notes.
9. Startup: `--camp-screen=bounties` still opens this screen (handled by R60-06, do not touch `startup.rs`).

## Tests (`rotland_ui/src/camp_ui/jobs/tests.rs`, NEW; prefix `job_board_ui_`)
- `job_board_ui_tab_labels_are_the_three_names`.
- `job_board_ui_default_tab_is_quick_bounties`.
- `job_board_ui_distress_info_counts_accepted` (a `DistressTabInfo` with 2 accepted rows reports accepted 2; header text helper returns "Accepted 2 of 3").
- `job_board_ui_full_board_blocks_accept` (accepted == max means the accept helper returns false).
- `job_board_ui_guild_screen_has_no_task_column` (a pure helper `guild_screen_columns()` returns 2 or the test checks the constant; keep the column count in one const).
Use the existing `camp_ui/tests.rs` style. Pure helpers are the testable part; egui drawing is checked by the pictures in R60-08.

## Do not
- Do not change `draw_bounties` or `draw_tasks_column` behaviour (only call them). Do not touch hub files (R60-07), `startup.rs`, `npc_prompts.rs`, the tracker, or the map.
- No new game types in rotland_ui (use `DistressTabInfo`).

## Worker notes
Files changed (all in Files:):
- NEW `rotland_ui/src/camp_ui/jobs/mod.rs`: `draw_jobs` (tab row, then Quick = `draw_bounties`, Field = `draw_tasks_column` via `draw/guild`, Radio = `draw_radio`); `FIELD_HEIGHT` 380.0 (`// new: DECISIONS 2026-12-05`).
- NEW `jobs/tabs.rs`: `JobTab` (+ `ALL`, `label()`), `DistressRow`, `DistressTabInfo` as in the common file.
- NEW `jobs/radio_ui.rs`: `draw_radio`, `accepted_header`, `full_text`, `can_accept`; list height 380.0 (`// new: DECISIONS 2026-12-05`).
- NEW `jobs/tests.rs`: 5 tests, prefix `job_board_ui_`.
- `screen.rs`: variant `Bounties` kept; title "Job board", tab name "Jobs".
- `state.rs`: `pub job_tab: JobTab` (default Quick).
- `action.rs`: `AcceptDistress { id }`, `AbandonDistress { id }`.
- `view.rs`: `pub distress: DistressTabInfo` (in the manual `Default` impl too).
- `draw.rs`: dispatch `CampScreen::Bounties => draw_jobs(...)`.
- `guild/mod.rs`: `pub const GUILD_COLUMNS: usize = 2`; 2 columns (recruits, shop); button "Open job board (Field Contracts)" sets `state.job_tab = JobTab::Field` and `state.switch_tab(CampScreen::Bounties)`.
- `camp_ui/mod.rs`: added `pub mod jobs;` and `pub use jobs::{DistressRow, DistressTabInfo, JobTab};`.

Stub lines (for R60-06 / R60-07 to replace):
- `rotland/src/app/frame_ui/camp.rs` (CampView literal): `distress: Default::default(), // R60-07 replaces this with the real value`.
- `rotland/src/camp/actions.rs` (`apply` match, no `_` arm there): `CampAction::AcceptDistress { .. } | CampAction::AbandonDistress { .. } => None,` (comment: R60-06 wiring).

Shared (lead-only) lines: none added. `jobs` is reached through `camp_ui/mod.rs`, which is in my Files list.

Open questions / notes:
- The Field tab column is the old guild tasks column, unchanged; its height is a fixed 380.0 (the same as the bounty lists).
- Radio accept/abandon return actions only; `apply` ignores them until R60-06.
- `--camp-screen=bounties` and `npc_prompts` are untouched (R60-06).

## Gate report
- date: 2026-12-05
- base: main
- files changed (14): rotland/src/app/frame_ui/camp.rs, rotland/src/camp/actions.rs, rotland_ui/src/camp_ui/action.rs, rotland_ui/src/camp_ui/draw.rs, rotland_ui/src/camp_ui/guild/mod.rs, rotland_ui/src/camp_ui/jobs/mod.rs, rotland_ui/src/camp_ui/jobs/radio_ui.rs, rotland_ui/src/camp_ui/jobs/tabs.rs, rotland_ui/src/camp_ui/jobs/tests.rs, rotland_ui/src/camp_ui/mod.rs, rotland_ui/src/camp_ui/screen.rs, rotland_ui/src/camp_ui/state.rs, rotland_ui/src/camp_ui/view.rs, tasks/R60-02-job-board-ui.md
- tests passed: 2682
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
