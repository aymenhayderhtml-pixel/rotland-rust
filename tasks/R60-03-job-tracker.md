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
(fill in: files, the chosen place for the cap, the `&[]` placeholder in frame_guild.rs, lead-only lines `pub mod jobs;` in `game_camp/src/lib.rs` and the test `mod` line, open questions)

## Gate report
(the gate writes this)
