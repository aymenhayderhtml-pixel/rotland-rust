# R58-07: camp nights wiring B (wall looks, red smoke, HUD, map, closed traders, E repair, guard posts)

Wave 3 (after R58-06 is merged). Read first: `tasks/R58-common.md`, the `## Worker notes` of R58-03, 04, 05, 06 (real names win), `rotland/src/camp_upgrade_view.rs:95-230`, `rotland/src/app/render_frame/stream.rs:40-70`, `rotland/src/props/rules.rs:60-77`, `rotland/src/app/frame_ui/hud.rs:32-60` and `:185-200`, `rotland/src/app/frame_ui/hub.rs:94-104`, `rotland/src/app/frame_world.rs:1-20` and `:105-117`, `rotland/src/app/frame_world/focus.rs:11-30`, `rotland/src/app/frame_world/npc_prompts.rs:60-125`, `rotland/src/app/frame_world/horse_interact.rs:55-80` (prompt / E pattern), `rotland/src/app/frame_team.rs:150-170`.

Test: night_look_wiring

Files: rotland/src/camp_upgrade_view.rs, rotland/src/app/render_frame/stream.rs, rotland/src/props/rules.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/frame_world/wall_repair_prompt.rs, rotland/src/app/frame_team.rs, tasks/R58-07-look-ui-wiring.md

## Goal
The player sees and uses camp nights: damaged / breached walls and red smoke, the HUD line with the wall bar, the map warning, "closed" traders during a breach, E at the wall to repair, Guard teammates at the gate.

## Do
1. `camp_upgrade_view.rs` (already ~397 lines: add at most ~25):
   - New field `current_look: Option<world::CampNightLook>` (None in `new`).
   - `pub fn sync_props_night(&mut self, site, levels, look: world::CampNightLook) -> bool`: false when both `current_levels == Some(levels)` and `current_look == Some(look)`; else store both and `self.props = world::camp_upgrade_props_night(site, levels, look, &CampLayoutConfigData::load_default())`. `sync_props(site, levels)` becomes `self.sync_props_night(site, levels, world::CampNightLook::default())` (same result as today).
   - `update(..., levels, look: world::CampNightLook)` calls `sync_props_night`. In the placed loop: `library.get(device, pack, &prop.model, !prop.model.starts_with("camp_red_smoke"))` (smoke is not a building: no building shadow).
   - Tests `night_look_wiring_*` in the existing tests mod: same levels + same look -> false; new look -> true; Breached at walls 1 gives fewer props than Whole; red smoke adds exactly one `camp_red_smoke` prop.
2. `stream.rs`: before the `update` call `let look = play_state.camp.night_look();`, pass `look` as the new last argument.
3. `props/rules.rs`: add `"camp_red_smoke", // new: R58 red smoke (no shadow)` to the no-shadow prefix list (next to `green_smoke_`).
4. `hud.rs`, right after the `siege_view::draw_base_alert` block: `if let Some(h) = play_state.camp.nights.hud() { crate::camp_night_view::draw_camp_night_panel(ctx, &h.text, h.wall_fraction, h.danger); }` (inside the `!c.is_dead()` block; use the real name of the play-state variable there).
5. `hub.rs`: `camp_warning: play_state.camp.nights.map_warning(),` (replace the `None` from R58-04).
6. `npc_prompts.rs` (closed traders, design 4): `let open = play_state.camp.nights.traders_open();`
   - gunsmith branch: when `!open`, `set_prompt("Gunsmith closed: zombies in the camp")` and do not open the gunsmith on E.
   - trader branch (`role == "trader"`): when `!open`, prompt `"Trader closed: zombies in the camp   [B] Camp Board"` and `screen = None` for E (B still opens the board). Banker, board, guild, bounties stay open.
7. `frame_world/wall_repair_prompt.rs` (NEW, under 120 lines): `pub(super) fn repair_block(play: &mut PlaySide, actors: &ActorsState, world: &WorldState, ui: &mut UiState, focus: &mut focus::Focus)`:
   - Return when: no play state, no first settlement, walls level 0, `wall_hp >= wall_hp_max`, `ui.e_used`, `play_state.picked_up`, or another prompt (`focus.npc`, `shopkeeper`, `car_prompt`, `corpse_prompt` is Some, or `play_state.has_prompt()`).
   - Radius = `play_state.camp.upgrade_view.layout_ref()` `wall_radius` (fallback 20.0 `// data: camp_layout.json wallRadius`). Return when `game::camp_nights::ring_distance(site.center, site.yaw, radius, actors.player) > nights.config().repair_reach_m`.
   - Pure `fn repair_prompt(hp: f32, max: f32, wood: u32, scrap: u32) -> String`: has materials -> `"[E] Repair walls  {hp:.0}/{max:.0}  (wood {wood}, scrap {scrap})"`; none -> `"Walls {hp:.0}/{max:.0}: bring wood or scrap metal to repair"`. Tests `night_look_wiring_prompt_*`.
   - `set_prompt(..)`. When `focus.pressed`: `ui.e_used = true`; `if let Some((hp, taken)) = camp.repair_walls_from_bag(&mut play_state.inventory)` -> toast `"Walls repaired: +{hp:.0} HP ({list})"` (list like `5 wood`), `play_state.hotbar.on_inventory_changed(&play_state.inventory)`. Borrow camp and inventory as separate fields.
8. `frame_world.rs`: `mod wall_repair_prompt;` in the mod list; call `wall_repair_prompt::repair_block(play, actors, world, ui, &mut focus);` between `npc_block` and `horse_block` (check the real arg order/borrows; `actors`/`world` may be `&mut` there: reborrow as shared).
9. `frame_team.rs` `update()`: after `team.sync_if_changed(squad, hired, camp);` add `squad.set_guard_anchor(pl.camp.nights.guard_anchor());` (frame_team.rs is ~311 lines: this one line only).

## Tests
All new test fns start `night_look_wiring_` (view sync cases above, prompt text cases). Run `tools/gate.sh --task tasks/R58-07-look-ui-wiring.md`.

## How to see it (lead / R58-08)
`--camp-levels=2,0,0,0,0 --wall-hp=0.4 --camp-pose=north --hour=12` (damaged), `--wall-hp=0` (breached), `--camp-night=warn --hour=12 --camp-pose=overview` (red smoke + HUD line). Take ONE picture yourself with `--wall-hp=0.4` (copy `assets/models.pack` into the worktree, `ROTLAND_REPO=$PWD`, `--save-dir=/tmp/r58-07-saves --shot=/tmp/r58-07/damaged.png`) and look at it.

## Do not
- No shared lines expected. Do not touch `state.rs`, `main.rs`, `game_camp/`, `world/`, `rotland/src/camp/`.
- Do not change the bank, the doctor or the board. No sounds, no light sources.

## Worker notes
- **Files changed (9 code + task):**
  - `rotland/src/camp_upgrade_view.rs`: added `current_look: Option<CampNightLook>`, `pub fn sync_props_night(...) -> bool`, delegated `sync_props` to `sync_props_night(..., CampNightLook::default())`, updated `update(..., look: CampNightLook)` (with `#[allow(clippy::too_many_arguments)]`) to call `sync_props_night` and pass `!prop.model.starts_with("camp_red_smoke")` for `building` in `library.get`, plus 3 `night_look_wiring_*` tests.
  - `rotland/src/app/render_frame/stream.rs`: passes `play_state.camp.night_look()` to `upgrade_view.update(...)`.
  - `rotland/src/props/rules.rs`: added `"camp_red_smoke", // new: R58 red smoke (no shadow)` to `is_no_shadow_metro_prop`.
  - `rotland/src/app/frame_ui/hud.rs`: draws `crate::camp_night_view::draw_camp_night_panel` when `play_state.camp.nights.hud()` is `Some` inside `!c.is_dead()`.
  - `rotland/src/app/frame_ui/hub.rs`: passes `play_state.camp.nights.map_warning()` into `MapView.camp_warning`.
  - `rotland/src/app/frame_world/npc_prompts.rs`: gates `gunsmith` and `trader` prompts/E actions on `play_state.camp.nights.traders_open()`, keeping `[B] Camp Board`, `banker`, `board`, `guild`, and `bounty*` open.
  - `rotland/src/app/frame_world/wall_repair_prompt.rs` (new, 116 lines): `repair_block`, `repair_prompt`, `format_taken`, and 3 `night_look_wiring_prompt_*` tests.
  - `rotland/src/app/frame_world.rs`: declared `mod wall_repair_prompt;` and called `wall_repair_prompt::repair_block(play, actors, world, ui, &mut focus);` between `npc_block` and `horse_block`.
  - `rotland/src/app/frame_team.rs`: added `squad.set_guard_anchor(pl.camp.nights.guard_anchor());` after `team.sync_if_changed(squad, hired, camp);`.
- **Shared lines:** none (all Wave 1/2 shared lines already present).
- **Borrow fixes:** in `wall_repair_prompt.rs`, destructured `crate::play::PlayState { camp, inventory, hotbar, .. } = play_state;` so `camp.repair_walls_from_bag(inventory)` and `hotbar.on_inventory_changed(inventory)` borrow disjoint fields before calling `play_state.show_toast(...)`.
- **Test names (6 `night_look_wiring_*`):**
  - `camp_upgrade_view::tests::night_look_wiring_sync_caches_levels_and_look`
  - `camp_upgrade_view::tests::night_look_wiring_breached_has_fewer_props_than_whole`
  - `camp_upgrade_view::tests::night_look_wiring_red_smoke_adds_one_prop`
  - `app::frame_world::wall_repair_prompt::tests::night_look_wiring_prompt_shows_materials_when_present`
  - `app::frame_world::wall_repair_prompt::tests::night_look_wiring_prompt_asks_for_materials_when_empty`
  - `app::frame_world::wall_repair_prompt::tests::night_look_wiring_prompt_formats_taken_toast_list`
- **Pictures inspected (with `ROTLAND_REPO=$PWD`, `assets/models.pack` copied, `--save-dir=/tmp/r58-07-saves`):**
  - `/tmp/r58-07-pics/damaged.png` (`--camp-levels=2,0,0,0,0 --wall-hp=0.4 --camp-pose=north --hour=12`): shows alternating damaged and whole metal wall sections and green terrain.
  - `/tmp/r58-07-pics/warn.png` (`--camp-levels=2,0,0,0,0 --camp-night=warn --camp-pose=overview --hour=12`): shows red smoke rising over the north wall and `"Siege at nightfall in 8 h"` HUD banner with `"Walls"` bar.
- **Deviations:** added `#[allow(clippy::too_many_arguments)]` on `CampUpgradeView::update` to keep the 8-argument signature specified by the task.
- **Open questions:** none (note: in `warn.png`, the HUD panel at `PANEL_OFFSET_Y = 118.0` overlaps a transient HUD toast pill while the toast is visible; `camp_night_view.rs` was left untouched as out of scope).

## Gate report
- date: 2026-12-04
- base: main
- files changed (10): rotland/src/app/frame_team.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/wall_repair_prompt.rs, rotland/src/app/render_frame/stream.rs, rotland/src/camp_upgrade_view.rs, rotland/src/props/rules.rs, tasks/R58-07-look-ui-wiring.md
- tests passed: 2600
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
