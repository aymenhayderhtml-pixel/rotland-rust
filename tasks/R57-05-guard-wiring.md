# R57-05: wire tower guards to the guard level (wave 2)

Wave 2 (after wave 1 merged: R57-02 gives `CampLifeDirector::set_guard_level`, R57-04 gives the tower platform heights and layout keys). Read first: `tasks/R57-common.md`, `tasks/R57-02-guard-count.md` (`## Worker notes` has the exact API), `tasks/R57-04-camp-parts.md` `## Worker notes` (height and layout field names), `rotland/src/app/frame_camp.rs:150-165` (the per-frame guard config block), `rotland/src/app/frame_sim_actors.rs:14-40` (guard posts from `fixed_npcs`), `rotland/src/camp_upgrade_view.rs:75-160` (`CampUpgradeView`, its `update`), `rotland/src/app/render_frame/stream.rs:50-70` (where the upgrade view is updated each frame), `rotland/src/camp_npcs.rs` (how `fixed_npcs` become figures, `figures()` in `game_camp/src/camp/npc.rs:87`), `rotland/src/app/start_world.rs:187-200` (director and guards created once).

Test: guard_wiring

Files: rotland/src/app/frame_camp.rs, rotland/src/camp_upgrade_view.rs, rotland/src/camp_npcs.rs, rotland/src/app/frame_camp_guards.rs, rotland/src/floodlight_glow.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/emissive.rs, tasks/R57-05-guard-wiring.md

## Goal
When the guards level changes (an upgrade finishes, a save loads, or `--camp-levels` is set), the camp gets the right number of tower guards, standing on the towers, and they shoot. Nothing else changes.

## Do
1. `camp_upgrade_view.rs`: cache the layout once. Add a field `layout: Option<world::CampLayoutConfigData>` (not saved) and `pub fn layout(&mut self) -> &world::CampLayoutConfigData` that loads `CampLayoutConfigData::load_default()` on first use. Do not read the file every frame. Also the settlement config for guards: find the existing loaded `SettlementConfigData` used for `CampLifeDirector::from_data_dir` (grep `SettlementConfigData` in `game_camp/src/camp/config.rs`); if it has no cheap loader, load `data/settlements.json` once here with the same loader, cached the same way.
2. `rotland/src/app/frame_camp_guards.rs` (NEW, under 120 lines): `pub(super) fn sync_tower_guards(npcs: Option<&mut CampNpcs>, guards_level: u8, layout: &CampLayoutConfigData, cfg: &SettlementConfigData) -> bool` that calls `npcs.director.set_guard_level(guards_level, layout, cfg, layout.tower_wood_platform_y, layout.tower_metal_platform_y)`. Returns what `set_guard_level` returned. Add a unit test in this file: `sync` with `guards_level` 0 then 1 then 3 returns true, true, true and the same level again returns false (use the real layout and settlement config; if an NPC type cannot be built in a unit test, test the pure part only and say so in Worker notes).
3. `frame_camp.rs` (next to the guard config block at `:157-162`): each frame, `let levels = play_state.camp.levels();` and `sync_tower_guards(actors.camp_npcs.as_mut(), levels.guards, layout, cfg)`. If it returns true, the `GuardPost` list is rebuilt automatically (`frame_sim_actors.rs` reads `fixed_npcs` every frame). Also clear any cached guard target lists if `game::CampGuards` keeps a list of guard ids (grep `shots_fired`/`current_target` in `guards.rs`; if a removed id is kept there, remove it when the NPC list changes; add that to `frame_camp_guards.rs`).
4. `camp_npcs.rs`: check that figures and the pose are rebuilt from `fixed_npcs` every frame (not cached at creation). If a cache exists, invalidate it when `sync_tower_guards` returns true. Keep the change minimal.
5. `rotland/src/app/mod.rs` is lead-only: write the line `mod frame_camp_guards;` in Worker notes (the lead adds it; add it locally only to run the gate, then revert).
6. Save and load: the guard level comes from `play_state.camp.levels()` each frame, so a loaded save applies on the first frame after load. Make sure nothing in `start_world.rs` needs changing (do not edit it; if it does, report in Worker notes).

## Also: floodlights glow at night (lead, 2026-12-04)
7. New `rotland/src/floodlight_glow.rs` (under 150 lines): a small self-lit lens mesh (vertex alpha below 255 = self-lit, see `rotland/src/car_visuals.rs:6-7,135-180`) drawn at each `camp_floodlight` lens (R57-04 data keys `floodlightLens` = midpoint of the TWO lamp glasses, `floodlightLensSpacing` = half the X distance between them; so 2 lenses per mast), only when guards level is 3 and it is night (use the game's existing night check; grep `is_night`). No light source, no shadows. Draw it as one instanced non-shadow batch next to the car emissives (`render_frame.rs:486-495`, `render_frame/emissive.rs`). Keep the mesh cached without a new `state.rs` field (for example inside `CampUpgradeView`). `rotland/src/main.rs` line `mod floodlight_glow;` is lead-only: list it in Worker notes. Unit test (name `guard_wiring_...`): lens instances are 4 (2 masts x 2 lamps) at level 3 at night, 0 by day and 0 below level 3.

## Do not
- Do not change guard shooting, damage, range, the 2 ground guards or `data/`.
- Do not edit `rotland/src/app/state.rs` or `rotland/src/main.rs` (lead-only). If you need a new field in state, STOP and write the exact line in Worker notes.
- No sounds. No new Blender models.
- Files under ~300 lines.

## Checks you run
- Gate quick while fixing, full gate once.
- Do NOT run the game in this task (the lead takes the pictures in R57-06).

## Worker notes
(fill: changed files; the public function names; whether `camp_npcs.rs` had a cache; whether the settlement config is loaded at scene start; any state field the lead must add; open questions)
