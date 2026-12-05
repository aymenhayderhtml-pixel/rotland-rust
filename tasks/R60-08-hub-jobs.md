# R60-08: hub tab "Jobs (J)" with the same 3 tabs (wiring, wave 3)

Wave 3 (after wave 2 is merged). Runs in parallel with R60-07 (camp screen); the file lists do not overlap. Read first: `tasks/R60-common.md` (Hub section), `rotland_ui/src/hub_ui/screen.rs` (whole, 50 lines), `rotland_ui/src/hub_ui/draw_bounties.rs` (whole, 133 lines), `rotland_ui/src/hub_ui/draw.rs:120-140`, `rotland_ui/src/hub_ui/view.rs` (struct), `rotland_ui/src/hub_ui/action.rs` (HubAction), `rotland_ui/src/hub_ui/tests.rs:1-40`, `rotland/src/app/frame_ui/hub.rs:50-90` and the place that applies `HubAction` (grep `HubAction::`), `rotland_ui/src/camp_ui/jobs/mod.rs` and `radio_ui.rs` (02's, to reuse the rows).

Test: job_hub

Files: rotland_ui/src/hub_ui/screen.rs, rotland_ui/src/hub_ui/draw_bounties.rs, rotland_ui/src/hub_ui/view.rs, rotland_ui/src/hub_ui/action.rs, rotland_ui/src/hub_ui/tests.rs, rotland/src/app/frame_ui/hub.rs, tasks/R60-08-hub-jobs.md

## Goal
The hub tab says "Jobs (J)" and shows the same three tabs as the camp board. Rights: today the hub bounty tab is read-only (`draw_bounties.rs:132` returns `None`). Keep that for Quick Bounties and Field Contracts. The Radio Distress tab may accept a call (default 3 in the R60 round; the lead decided this, say so in Worker notes) and abandon an accepted call (same as the camp board).

## Do
1. `screen.rs`: `HubTab::Bounties` keeps its variant name; labels: `tab_name` "Jobs (J)", `title`/short name "Jobs" (`:31`, `:43`).
2. `view.rs`: add `pub distress: DistressTabInfo` (import from `rotland_ui::camp_ui` / the jobs module) and `pub guild: Option<&'a GuildManager>` (or the existing guild view type the camp uses, grep `guild:` in `camp_ui/view.rs`). Fill them in `rotland/src/app/frame_ui/hub.rs:70` (the view literal): `distress: job_view::distress_info(&play_state.camp.distress)` and the guild ref from `play_state.camp.guild.manager()`.
3. `action.rs`: add `HubAction::AcceptDistress { id: String }` and `HubAction::AbandonDistress { id: String }`. Apply them in `frame_ui/hub.rs` (grep where `HubAction` results are matched) by calling `play_state.camp.accept_distress(&id)` / `abandon_distress` and showing the returned text as a notice (same as the camp screen).
4. `draw_bounties.rs`: rename the function to `draw_jobs` (keep the name `draw_bounties` as a thin wrapper if `draw.rs:131` is easier; say which). Add a tab row with the three labels from `camp_ui::jobs::JobTab` (reuse the enum and labels, do not copy strings). Quick: the existing read-only list of active and offered bounties (the current body). Field: a read-only list of active guild tasks (title and progress, `game_camp` `GuildTask`), no buttons. Radio: draw the rows here (do not edit camp files; the camp `radio_ui.rs` is not yours); accept returns `HubAction::AcceptDistress`, abandon returns `HubAction::AbandonDistress`. Keep the header text "Take and claim bounties at the bounty board..." only on Quick; say the board is at the camp too.
5. `hub_ui/draw.rs`: only if the match on `HubTab` needs the renamed function.
6. `tests.rs`: update the tab name assertions if any; add the tests below.
7. The hub tab key stays J (no new keys).

## Tests (in `rotland_ui/src/hub_ui/tests.rs`, prefix `job_hub_`)
- `job_hub_tab_label_is_jobs_j`.
- `job_hub_tab_order_unchanged` (Profile, Bag, Skills, Jobs, Map, Settings).
- `job_hub_quick_and_field_have_no_actions` (a pure helper `hub_tab_allows_action(tab, kind)` returns false for Quick and Field, true for Radio accept/abandon; put the helper in `draw_bounties.rs`).
- `job_hub_radio_accept_is_allowed` (same helper, Radio true).

## Do not
- Do not change camp screen files (R60-07). Do not change `camp/actions.rs`, saves or distress logic.
- Hub rights beyond Radio accept/abandon are out of scope: say so if you think they should change.

## Worker notes
- Rename: NOT done. `draw.rs` (not in my Files) calls `draw_bounties`, so the function keeps that name; it now draws the whole Jobs tab (tab row + active tab). `HubTab::Bounties` variant kept.
- Labels: `tab_name` "Jobs (J)", `title` "Jobs" (`screen.rs`). Tab order unchanged.
- Tab row state (Quick / Field / Radio) is kept in egui memory (`ui.make_persistent_id("hub_jobs_tab")`), because `hub_ui/state.rs` is not in my Files. Resets to Quick when the app restarts only.
- Rights (lead decided: Radio accept/abandon only, the hub is otherwise read-only): `hub_tab_allows_action(JobTab, HubJobAction)` in `draw_bounties.rs`; Quick and Field return false, Radio true for both.
- Field tab: read-only list of `guild.board().active()` (title, progress or "Done. Claim it at the Guild.") with "Taken (n/max)". No offered list, no buttons.
- Radio tab: draws its own rows (does not call camp `radio_ui.rs`, which is private and returns `CampAction`). Accept gives `HubAction::AcceptDistress`, Abandon gives `HubAction::AbandonDistress`; both are applied in `frame_ui/hub.rs` through `camp.accept_distress` / `abandon_distress`, and the status text goes to the hub status line.
- `HubView` gained `distress: DistressTabInfo` and `guild: Option<&GuildManager>`, filled in `frame_ui/hub.rs` with `job_view::distress_info(&camp.distress, camp.distress_config.max_accepted)` and `camp.guild.manager()`.
- Lead-only shared lines: none added or needed (no `mod` or `pub use` lines outside my files).
- Known issue: `hub_ui/tests.rs` was already 375 lines before this task (over the ~300 rule); the 4 new tests went there as the task asks.
- Known issue: the hub Radio tab uses `max_height(480)` for its list (camp uses 380); this is a small visual difference, not a rule.
- No numbers added in Rust (the 480 list height is the same value the Quick list already used; the Radio list height is not a game number).
- Open question for the owner (not needed to merge): should the hub also offer Field accept? Not done, per the rights rule.

## Gate report
- date: 2026-12-05
- base: main
- files changed (6): rotland/src/app/frame_ui/hub.rs, rotland_ui/src/hub_ui/action.rs, rotland_ui/src/hub_ui/draw_bounties.rs, rotland_ui/src/hub_ui/screen.rs, rotland_ui/src/hub_ui/tests.rs, rotland_ui/src/hub_ui/view.rs
- tests passed: 2729
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
