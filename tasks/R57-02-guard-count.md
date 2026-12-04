# R57-02: camp guard count (2 ground guards + one per guard tower)

Wave 1. Read first: `tasks/R57-common.md` (facts: guards, design 1, shared names), `game_camp/src/camp/npc.rs:43-60` and `:104-160` (`SettlementNpc::new`, `default_settlement_npcs`), `game_camp/src/camp/director.rs:23-60` (guards vec, `new`), `game_camp/src/camp/guard.rs:11-60` (`SettlementGuard::new`), `game_camp/src/camp/mod.rs`, `world/src/camp_layout/types.rs:18-40` (`CampLayoutConfigData` pub fields), `world/src/camp_layout/buildings.rs:18-62` (how tower indices and the `"1"/"2"/"3"` keys are read; mirror the same fallbacks), `data/camp_upgrades.json` `guards` (guardCount per level), `rotland/src/app/frame_sim_actors.rs:21-40` (guard posts come from `fixed_npcs` role `guard`).

Test: camp_guard_posts

Files: game_camp/src/camp/guard_posts.rs, game_camp/src/camp/mod.rs, game_camp/src/camp/npc.rs, game_camp/src/camp/director.rs, game/tests/all/camp_guard_posts_tests.rs, tasks/R57-02-guard-count.md

## Goal
The guard count in the upgrade text is true: level L has `guardCount(L)` guards. Two ground guards stay where they are; each guard tower gets one guard standing on its platform. Guard shots, damage and range already work and must not change.

## Do
1. `game_camp/src/camp/guard_posts.rs` (NEW, pure, under 150 lines):
   - `pub fn tower_indices_for_level(layout: &CampLayoutConfigData, guards_level: u8) -> Vec<usize>`: level 0 -> empty; `1` and `2` -> `layout.guard_tower_corners["1"|"2"]` (fallback `vec![1]`); `3+` -> `["3"]` (fallback `vec![1, 3]`). Same fallbacks as `world/src/camp_layout/buildings.rs:28-53`. Do NOT edit world; copy the rule here and say so in a comment.
   - `pub fn tower_guard_positions(site: &SettlementSite, layout: &CampLayoutConfigData, guards_level: u8, wood_y: f32, metal_y: f32) -> Vec<(Vec3, f32)>`: for each index in `tower_indices_for_level` take `layout.tower_corners[idx]` (skip a bad index), position = `site.center + site.local(corner.x, y, corner.z)` with `y = metal_y` when `guards_level >= 3` else `wood_y`, yaw = `site.yaw + corner.yaw` (same as `place_towers`).
2. `npc.rs`: `pub fn tower_guard(id: String, position: Vec3, yaw: f32, model_id: String) -> Self` (role `guard`, seed = id, same field defaults as `SettlementNpc::new` for guards at `:136-157`). Keep `default_settlement_npcs` unchanged: it must still return exactly the 2 ground guards plus the same others.
3. `director.rs`: `pub fn set_guard_level(&mut self, guards_level: u8, layout: &CampLayoutConfigData, cfg: &SettlementConfigData, wood_y: f32, metal_y: f32) -> bool`:
   - Remove the old tower guards (ids starting `npc_guard_tower_`) from `fixed_npcs` and from `guards` (the SettlementGuard list).
   - Add one `npc_guard_tower_<n>` (n = 1, 2, ...) per position from `tower_guard_positions`, model from `cfg.npc_models` `npc_guard` (same resolve as `npc.rs:108-110`), and one `SettlementGuard::new(id, pos, yaw, cfg)` to `guards`.
   - Return true only when the list of tower guard ids changed. Calling it twice with the same level is a no-op returning false.
   - Store nothing else. Do not touch residents, the planner or the chat.
   - Note the existing `new()` builds guards from `fixed_npcs` with role `guard` (`director.rs:40-45`); the ground guards keep their ids `npc_guard_1/2`.
4. `game_camp/src/camp/mod.rs`: `pub mod guard_posts;` (and re-export the two pub fns if the module style needs it; check how `camp/mod.rs` exports others).
5. Tests `game/tests/all/camp_guard_posts_tests.rs` (NEW; lead adds `mod camp_guard_posts_tests;`). Use the real `data/camp_layout.json` (`CampLayoutConfigData::load_default()`), `data/camp_upgrades.json` (`CampUpgradesConfig::load_default()`), `data/settlements.json` (`SettlementConfigData`; find how `camp_tests.rs` builds the site and the director, copy that setup) and wood_y 6.0, metal_y 7.0:
   - One test PER UPGRADE LINE value: for guards levels 0, 1, 2, 3, the total guard count from the director (ground + tower, role `guard`) equals `guardCount` in `data/camp_upgrades.json` for that level (2, 3, 3, 4).
   - Level 0 adds no tower guard; level 1 and 2 put one tower guard at the corner index 1 position; level 3 puts two (corners 1 and 3).
   - Tower guard height: the y of each tower guard equals the site's `local(...).y` of `wood_y` (L1-2) or `metal_y` (L3) within 0.001.
   - Ground guards `npc_guard_1` and `npc_guard_2` keep their positions after every level change.
   - Going 3 -> 1 -> 0 removes the tower guards and `guards.len()` matches.
   - Calling `set_guard_level` twice with the same level returns false the second time.
   - Each guard's yaw is finite; each tower guard has a `SettlementGuard` in `guards` (count matches).
   - Every tower guard position is inside 25 m of the camp centre (sanity).
   - A test that loads an old JSON with no tower data: `CampLayoutConfigData` defaults still give corners `[1]` for level 1 (already true; just assert it).

## Do not
- Do not change `world/` (R57-04 owns it), `data/`, `rotland/`, or any shared file. Only the files in `Files:`.
- Do not change guard shooting, damage, range or fire interval (they already work: `rotland/src/app/frame_camp.rs:157-161`).
- No sounds. No new models. No new numbers (the only numbers are the ones read from data; `wood_y` and `metal_y` come from the test, the real values come in R57-05).
- Files under ~300 lines.

## Gate note
If `game_camp` needs `world` types you cannot import, STOP and write the exact missing `use` in Worker notes instead of editing another crate.

## Worker notes
(fill: changed files, shared lines for the lead, the exact public API, how the wiring (R57-05) must call `set_guard_level`, open questions)
