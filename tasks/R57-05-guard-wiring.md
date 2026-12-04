# R57-05: wire tower guards to the guard level (wave 2)

Wave 2 (after wave 1 merged: R57-02 gives `CampLifeDirector::set_guard_level`, R57-04 gives the tower platform heights and layout keys). Read first: `tasks/R57-common.md`, `tasks/R57-02-guard-count.md` (`## Worker notes
- Changed files: `rotland/src/camp_upgrade_view.rs` (new fields `layout`, `settlement`, `glow`; `guard_inputs()`, `layout_ref()`, `floodlight_glow()`; the lens mesh is built in `update`), `rotland/src/app/frame_camp.rs` (sync block after the guard config block), `rotland/src/app/frame_camp_guards.rs` (NEW, 75 lines: `sync_tower_guards`, pure `set_tower_guards`, 2 tests), `rotland/src/floodlight_glow.rs` (NEW, ~110 lines: `lens_mesh`, `lens_matrices`, 3 tests), `rotland/src/app/render_frame.rs` (one call), `rotland/src/app/render_frame/emissive.rs` (`push_floodlight_glow`).
- camp_npcs.rs: NO change. It has no cache; `figures()` and `pose()` rebuild from `fixed_npcs` every frame.
- Settlement config: loaded lazily from `data/settlements.json` inside `CampUpgradeView::guard_inputs()` (first frame), not at scene start. `start_world.rs` untouched.
- State fields: none added to `state.rs`.
- Shared lines for the lead (add at merge, then the gate scope check passes):
  - `rotland/src/main.rs`: `mod floodlight_glow;` (after `mod backpack_view;`)
  - `rotland/src/app/mod.rs`: `mod frame_camp_guards;` (after `mod frame_actors_move;`)
  I added both for the gate and reverted them. The branch does not compile without these two lines.
- Test names: `guard_wiring_sync_reports_only_real_changes`, `guard_wiring_sync_without_npcs_is_no_change`, `guard_wiring_lens_four_lamps_at_night_level_3`, `guard_wiring_lens_none_by_day`, `guard_wiring_lens_none_below_level_3`.
- Deviation: the sync sequence is level 0 -> false (no towers yet, nothing changed), 1 -> true, 3 -> true, 3 again -> false, 0 -> true. The brief expected true for the first level 0 call; the director starts with no tower guards, so false is the correct answer.
- Lens: one matrix per lamp glass (4 at level 3 at night). Masts exist only at guards level 3 (the props list decides), so the code has no separate level check. Night uses the same `!(6.0..20.0)` rule as the rest of the game.
- New numbers (all `// new: DECISIONS 2026-12-04`): lens radius 0.22, lens forward offset 0.03, lens tilt 15 degrees, 8 segments. Not in data.
- Known gaps: (1) `CampGuards.guard_states` keeps entries for tower guard ids that were removed; there is no remove API, the entries are not used for targets, so this is harmless. Not changed. (2) `camp_upgrade_view.rs` is now about 397 lines (was 360); the tests could move to their own file in a later round.
- Gate: quick PASS (clippy PASS, 5 `guard_wiring` tests). Full run with the two lead lines present: clippy PASS, tests 2523 PASS, numbers PASS, unused PASS, scope FAIL only on the two lead-only lines (expected).
- Pictures (`--scene=camp --camp-levels=max --hour=12|23`, `--save-dir=/tmp/R57-05-saves`): `day_overview.png`, `night_overview.png`, `night_north.png` in the scratchpad folder `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/a7f2c396-e9ab-4814-b3c4-172ede8cd43d/scratchpad/R57-05-pics/`.
- What I saw: the camp ground, the fence, the rock ring, a few people, two tents and a barrel. I could NOT see the towers, the tower guards, the floodlight masts or any night glow. The overview and north pictures look almost the same, so the pose camera may not be framing the camp as the brief expects. This needs a look in the lead's picture round; I did not verify the visual result.
- Open question for the lead: check in game at night that the lens glow sits on the lamp glass (lens offset and tilt are guesses).
