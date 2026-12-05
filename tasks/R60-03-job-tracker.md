# R60-03: one HUD tracker for bounties, guild tasks and distress (pure rows + drawing, wave 1)

Wave 1. Read first: `tasks/R60-common.md`, `game_camp/src/guild/task_hooks.rs:318-345` (`TaskRow`, `tracker_rows`), `game_camp/src/bounties/def.rs:60-120`, `game_camp/src/guild/tasks.rs:30-75`, `rotland/src/guild_task_view.rs` (whole, 152 lines), `rotland/src/app/frame_guild.rs` (whole, around `:100-140` for the panel), `rotland_ui/src/camp_ui/draw_bounties.rs:141-184` (the old bounty tracker, to see what it shows), `game_camp/src/lib.rs`.

Test: job_tracker

Files: game_camp/src/jobs/mod.rs, game_camp/src/jobs/tracker.rs, game_camp/src/jobs/config.rs, game/tests/all/job_tracker_tests.rs, rotland/src/guild_task_view.rs, rotland/src/app/frame_guild.rs, tasks/R60-03-job-tracker.md

## Goal
One list of `JobRow`s from all three sources, capped at `trackerMaxRows` (4), drawn by the existing guild tracker panel. The old bounty tracker stays where it is for now (R60-06/07 remove its call).

## Do
1. `game_camp/src/jobs/config.rs` (NEW): `TrackerConfig { max_rows: usize }` (default 4, `// data: jobs.json trackerMaxRows`), `from_json(&str)`, `from_repo()` for `data/jobs.json` (same pattern as the bounty config). A test with `{}` gives 4.
2. `game_camp/src/jobs/tracker.rs` (NEW), exact names in `tasks/R60-common.md` (section 03):
   - `JobSource { Bounty, Guild, Distress }`, `JobRow { source, title, progress, target, ready }` (Clone, Debug, PartialEq).
   - `job_rows(bounties, guild_tasks, distress_names)`: first every active bounty (`title` = `def.text`, `progress`/`target`, `ready` = `is_done()`), then every active guild task (`title`, `progress`, `target`, `ready` = `is_done()`), then one row per distress name (`title` = "Rescue <name>", progress 0, target 1, ready false). Keep this order.
   - `cap_rows(rows, max) -> &[JobRow]` (`&rows[..min(len, max)]`).
3. `game_camp/src/jobs/mod.rs` (NEW): `pub use` of the above. Lead adds `pub mod jobs;` to `game_camp/src/lib.rs`.
4. `rotland/src/guild_task_view.rs`: `draw_task_tracker(ctx, rows: &[JobRow], below)` instead of `&[TaskRow]`. Show a small source tag before the title is NOT needed; keep the existing row layout. `MAX_ROWS` (`:14`) stays only if it is still used; the cap now comes from `cap_rows` with the config value passed in by the caller (add a `max_rows: usize` parameter, so the function has 4 params). Remove `MAX_ROWS` and its comment.
5. `rotland/src/app/frame_guild.rs`: the panel row type becomes `Vec<JobRow>`; the refresh (`:132`) calls `job_rows(pl.camp.bounties.active(), pl.camp.guild.manager().active_tasks(), &[])` (the `&[]` is a placeholder: R60-06 passes the distress names). Find the exact accessor for guild active tasks with grep (`active_tasks`). Store the cap in the panel from `TrackerConfig::from_repo()` at panel creation or keep `from_repo()` in the refresh; pick the simpler one and say which.
6. `rotland/src/app/frame_ui/hud.rs:213-220`: only if the call needs a change for the new types (it should not).

## Tests (`game/tests/all/job_tracker_tests.rs`, NEW; prefix `job_tracker_`)
- `job_tracker_rows_order_is_bounty_guild_distress`.
- `job_tracker_done_bounty_is_ready`.
- `job_tracker_distress_row_title_and_target`.
- `job_tracker_cap_is_four_by_default` (10 rows in, 4 out).
- `job_tracker_cap_never_grows_list` (cap 20 on 3 rows gives 3).
- `job_tracker_empty_when_no_jobs`.
- `job_tracker_config_defaults_without_keys`.
Build `BountyDef` / `GuildTask` in the test with their constructors (grep `BountyDef::new` / `GuildTask::new`); if a constructor is missing, use the struct literal the existing tests use.

## Do not
- Do not remove `draw_bounty_tracker` or its call (R60-06 does). Do not touch save code, the map, the camp screens or the hub.
- No logging in `game_camp`.

## Worker notes
- New files: `game_camp/src/jobs/{mod,config,tracker}.rs`, `game/tests/all/job_tracker_tests.rs` (7 tests, all pass).
- Cap: `TrackerConfig::from_repo()` is read once, in `GuildTaskPanel::default()` (`rotland/src/app/frame_guild.rs`), into the new panel field `max_rows`. `draw_task_tracker(ctx, rows, max_rows, below)` applies `cap_rows`. The `TaskRow` type and `tracker_rows` in `game_camp/src/guild/task_hooks.rs` are kept (game tests use them); nothing in the HUD uses them now.
- `&[]` placeholder: `frame_guild.rs` calls `job_rows(pl.camp.bounties.active(), pl.camp.guild.manager().board().active(), &[])`. R60-06 passes the distress names.
- The panel keeps ALL job rows; the cap is applied at draw time.
- `data/jobs.json` does not exist on this branch (R60-01 creates it). Until it lands, `from_repo()` fails and the cap is the built-in 4 (`// data: jobs.json trackerMaxRows`).
- Out of Files: `rotland/src/app/frame_ui/hud.rs` line 219 changed (one call, `play.guild_panel.max_rows` passed as the new 3rd argument). The task said hud.rs should not need a change, but the new `max_rows` parameter needs it. Lead: accept it or tell me to drop the parameter.
- Lead-only lines (added to run the gate, then reverted, NOT in this commit):
  - `game_camp/src/lib.rs`: after `pub mod gunsmith;` add `pub mod jobs;`
  - `game/src/lib.rs`: after `pub use game_camp::guild::*;` add `pub use game_camp::jobs;` (a module re-export, so the paths are `game::jobs::...`)
  - `game/tests/all/main.rs`: after `mod guild_task_hook_tests;` add `mod job_tracker_tests;`
- Gate note: the full suite needs `assets/models.pack` in the worktree (gitignored). I copied it from `/home/aymen/Documents/rotland-rust/assets/models.pack`; it is not committed.
- Gate result with the lead lines in place: clippy PASS, 2684 tests PASS, numbers PASS, unused PASS. Scope FAIL only on the 3 lead lines above and on hud.rs (see Out of Files).
- Open question: none.

## Gate report
- date: 2026-12-05
- base: main
- files changed (11): game_camp/src/jobs/config.rs, game_camp/src/jobs/mod.rs, game_camp/src/jobs/tracker.rs, game_camp/src/lib.rs, game/src/lib.rs, game/tests/all/job_tracker_tests.rs, game/tests/all/main.rs, rotland/src/app/frame_guild.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/guild_task_view.rs, tasks/R60-03-job-tracker.md
- tests passed: 2684
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
