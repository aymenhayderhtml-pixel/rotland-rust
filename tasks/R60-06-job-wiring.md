# R60-06: job board wiring, core (save, dawn, accept, NPC routing, startup) (wave 2)

Wave 2 (after wave 1 is merged: 01 distress, 02 board UI, 03 tracker, 04 pins, 05 flags). Read first: `tasks/R60-common.md`, the merged code of 01 (`game_camp/src/distress/`), 02 (`rotland_ui/src/camp_ui/jobs/`, the stub lines in `frame_ui/camp.rs` and `camp/actions.rs`), 05 (`test_flags/job_flags.rs`). Then: `rotland/src/camp.rs` (whole, 158 lines), `rotland/src/camp/persist.rs:14-30` and `:70-90`, `rotland/src/rescue_play.rs:27-70`, `rotland/src/app/frame_camp.rs:140-160`, `rotland/src/app/frame_world/npc_prompts.rs:95-125`, `rotland/src/app/startup.rs:60-85`.

Test: job_wiring

Files: rotland/src/camp.rs, rotland/src/camp/persist.rs, rotland/src/camp/actions.rs, rotland/src/distress_play.rs, rotland/src/distress_play_tests.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/startup.rs, rotland/src/app/frame_ui/job_view.rs, rotland/src/app/test_flags/job_apply.rs, rotland/src/app/test_flags/mod.rs, tasks/R60-06-job-wiring.md

## Goal
The game uses the distress layer: calls are offered at dawn, accepted calls save under `extra["distress"]`, rescued calls drop out with a notice, the NPCs open the board on the right tab, and the start flags work. No drawing of the HUD or the map here (R60-07).

## Do
1. `camp.rs`: `Camp` gets `pub distress: game::DistressState` built from `DistressConfig::from_repo()` (fallback: default config if the file fails; log a warning like the other configs). Add `accept_distress(&mut self, id: &str) -> String` and `abandon_distress(&mut self, id: &str) -> String` (messages: "Radio call accepted: <name>", "You already have 3 radio calls" (use the real max), "That call is gone", "Already on your list", "Radio call dropped: <name>"). Both return the status text.
2. `camp/persist.rs`: save `sys.extra.insert("distress".into(), self.distress.to_save())` next to `bounties`; load with `from_save` in the same block style as `bounties`, on `Err` push the warning "Radio call data was damaged and was reset" and reset the state.
3. `camp/actions.rs`: the arms for `CampAction::AcceptDistress { id }` and `AbandonDistress { id }` (replace the stub from R60-02) call the two methods and return `Some(text)`.
4. `distress_play.rs` (NEW, under 200 lines): `pub fn sync(camp: &mut Camp, rescue: Option<&RescueState>, morning: bool) -> Vec<String>`:
   - spots = `rescue.active_spots()` mapped to `(id, name, position.to_array())`; none if `rescue` is None.
   - if `morning` OR (offers empty AND spots non-empty): `camp.distress.refresh_offers(&spots, camp.bounties.seed(), day)` (day: pass it in or use the seed only; keep the signature `sync(camp, rescue, morning, day)` if needed).
   - `prune_rescued(&|id| rescue.is_rescued(id))`: return a notice "Radio call answered: <name>" for each removed accepted call.
   - returns notices. Called once per frame.
5. `app/frame_camp.rs` near `:147` (`let morning = play_state.camp.tick(...)`): call `distress_play::sync(...)` after the tick; push each notice to the HUD the same way other notices are pushed there (grep `notify` / `hud.` in that file). Also if the `--job-demo` flag is set and not yet applied, call `job_apply::apply_job_demo(&mut play_state.camp)` once.
6. `frame_world/npc_prompts.rs` (`:102-106`): `r if r.starts_with("bounty")` opens `Bounties` with `job_tab = Quick`; the `"guild"` role opens `Bounties` with `job_tab = Field` (the guild NPC opens the board on Field Contracts). Keep the Guild screen reachable from the board (R60-02 button) and from the header tabs. Set the tab on the `CampUiState` you create.
7. `startup.rs` (`:78-83`): `--camp-screen=jobs` = `Bounties` (Quick). `--job-tab=<name>` (parse with `job_flags::parse_job_tab`) sets `job_tab` on the state when a camp screen is open; with no `--camp-screen` it opens `Bounties` on that tab.
8. `app/frame_ui/job_view.rs` (NEW): `pub fn distress_info(d: &game::DistressState) -> rotland_ui::camp_ui::DistressTabInfo` (rows = offers, then accepted calls not in offers, each `accepted` flag; `accepted` count; `max_accepted` from config) and `pub fn distress_names(d: &game::DistressState) -> Vec<String>` (accepted names). Both pure.
9. `test_flags/job_apply.rs` (NEW): `pub fn apply_job_demo(camp: &mut Camp)`: accepts the first offered distress call (test only, nothing else). `test_flags/mod.rs`: `mod job_apply;` (this task owns that one line).
10. Register new modules: `mod distress_play;` and `mod distress_play_tests;` go in `rotland/src/main.rs` (LEAD line; write it in Worker notes); `frame_ui/job_view.rs` needs `mod job_view;` in `rotland/src/app/frame_ui/mod.rs` (LEAD line too).

## Tests (`rotland/src/distress_play_tests.rs`, NEW; prefix `job_wiring_`)
- `job_wiring_camp_save_writes_distress_key` (to_save into a `SaveFile`/`Systems`; the `extra` has `distress`).
- `job_wiring_old_save_without_distress_key_loads_empty` (a save JSON with `bounties` and `guild` but no `distress`: distress empty, bounties and guild still loaded).
- `job_wiring_damaged_distress_is_reset_with_warning`.
- `job_wiring_sync_refreshes_on_morning_only_when_offers_missing_or_morning`.
- `job_wiring_sync_prunes_rescued_and_notices`.
- `job_wiring_accept_text_for_each_error` (Full, NotOffered, AlreadyAccepted, success).
- `job_wiring_guild_role_routes_to_field_tab` (test the pure route helper: put `pub fn route_for_role(role: &str) -> Option<(CampScreen, JobTab)>` in `distress_play.rs` or `job_view.rs` and use it from npc_prompts; the test checks "guild" gives Field, "bounty_board" gives Quick).

## Do not
- Do not touch the hub (R60-07), the HUD tracker or pins (R60-07), `frame_ui/camp.rs` (R60-07), `frame_guild.rs` (R60-07). Do not rename `CampScreen::Bounties`.
- Do not write to the real save folders (tests use pure JSON).
- Old saves: bounties, guild and `rescued_ids` must load unchanged (`rescue_play.rs` untouched).

## Worker notes
- Stub replaced: `rotland/src/camp/actions.rs` (the R60-02 `AcceptDistress`/`AbandonDistress` => `None` line) now calls `accept_distress` / `abandon_distress`.
- Left alone (R60-07): `rotland/src/app/frame_ui/camp.rs:45` `distress: Default::default()` stub.
- New fields on `Camp`: `distress` (`game::distress::DistressState`) and `distress_config` (the accept limit for the "You already have N radio calls" text). Built in `Camp::new` from `DistressConfig::from_repo()`, default config and a `log::warn!` if the file fails.
- Dawn rule (owner's change): offers refresh on a morning, or when BOTH offers and accepted are empty and rescue spots exist. A full accepted list never refills (test `job_wiring_sync_does_not_refill_when_every_offer_was_accepted`).
- `--camp-screen=jobs` = Quick Bounties (same as `bounties`). `--job-tab=` is read from `session.test_flags.job_tab` (already parsed by `TestFlags::from_args`) and applied right after that parse: it sets the tab on an open board, or opens Bounties on that tab when no camp screen is given. `--job-demo` runs `apply_job_demo` every frame from `frame_camp.rs`; it does nothing once a call is accepted, so after an abandon the next frame accepts the first offer again (test flag only).
- NPC routes: `distress_play::route_for_role` ("guild" -> Bounties + Field, "bounty*" -> Bounties + Quick). The guild NPC no longer opens the Guild screen (R60-02 buttons reach it).
- `game::distress` is not re-exported by the facade yet (wave 1 added `jobs` only).
- `rotland/src/app/frame_ui/job_view.rs`: `distress_info` and `distress_names` carry `#[allow(dead_code)]`. Only R60-07 uses them (Radio tab rows and HUD tracker); remove the allow then. `distress_info` takes `max_accepted` as a second argument because `DistressState` does not expose its config.
- `test_flags/mod.rs` declares `pub(crate) mod job_apply;` (not private) so `frame_camp.rs` can reach `apply_job_demo`.
- New numbers: none in Rust or JSON.

Lead-only shared lines (needed to build; added to run the gate, reverted before the commit; the lead must add them at merge):
1. `game/src/lib.rs`: `pub use game_camp::distress;` (after `pub use game_camp::jobs;`).
2. `rotland/src/main.rs`: `mod distress_play;` and `#[cfg(test)]` + `mod distress_play_tests;` (after `mod rescue_play;`).
3. `rotland/src/app/frame_ui.rs`: `pub mod job_view;` (after `mod hud;`). The module root here is `frame_ui.rs`, not `frame_ui/mod.rs`.

Gate runs with the lead lines in place: quick = clippy PASS, `job_wiring` 10 passed. Full = clippy PASS, test PASS (2725), numbers PASS, unused PASS, scope FAIL only on the three lead files above. Without the three lines the crate does not compile, so the commit builds only after the lead adds them.

Open questions: none for the owner. Whether `--job-demo` should stay one-shot (a static guard) is left open; the current rule is simpler and test-only.

## Gate report
- date: 2026-12-05
- base: main
- files changed (14): game/src/lib.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_ui/job_view.rs, rotland/src/app/frame_ui.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/startup.rs, rotland/src/app/test_flags/job_apply.rs, rotland/src/app/test_flags/mod.rs, rotland/src/camp/actions.rs, rotland/src/camp/persist.rs, rotland/src/camp.rs, rotland/src/distress_play.rs, rotland/src/distress_play_tests.rs, rotland/src/main.rs
- tests passed: 2725
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
