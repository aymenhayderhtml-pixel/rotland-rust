# R56-01: test poses for the five loops (`--broken-loops=`) + the car map icon

Wave 1 (runs first; compiles WITHOUT R56-02..06). Read first: `tasks/R56-common.md`, `rotland/src/app/test_flags/mod.rs`, `rotland/src/app/test_flags/apply.rs`, `rotland/src/app/test_flags/hit_feel.rs` (pattern), `rotland/src/app/test_flags/river_flags.rs`, `rotland/src/app/test_flags/horse.rs:279` (`find_plains_anchor`), `rotland/src/app/test_flags/pose.rs:74` (`river_tp_pose`), `game_camp/src/map/markers.rs:13-19`.

Test: broken_loops

Files: rotland/src/app/test_flags/broken_loops.rs, rotland/src/app/test_flags/broken_loops_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, game_camp/src/map/markers.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland/src/app/minimap_draw.rs, tasks/R56-01-broken-loops-flags.md

## Goal
Give every R56 helper and the wave-3 checks a fast, repeatable pose per loop, so pictures can be taken early. Also add the car map icon (the enum variant is needed by R56-06).

## Do
1. `broken_loops.rs` (under 140 lines):
   - `pub const BROKEN_LOOP_FLAG_NAMES: &str = "bounty|water|cars|ammo|pins";`
   - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum BrokenLoopFlag { Bounty, Water, Cars, Ammo, Pins }`, `parse(&str) -> Option<Self>` (case-insensitive), `key(self) -> &'static str`.
   - `pub(super) fn apply_broken_loop_flag(gpu, render, world, actors, play, ui, session, flag)`. Use the same signature style as `hit_feel.rs::apply_hit_feel_flag`. Each pose: teleport to a pose point with existing helpers, then set state through PUBLIC APIs only:
     - `Bounty`: teleport to camp (`apply_biome_tp` is NOT used; camp centre is fine). Add an active deliver bounty with `play.camp.bounties.add_active_for_test(def)` (`game_camp/src/bounties/manager.rs:207`): `bounty_type "deliver_items"`, `item "wood"`, target 4, dollars 10, xp 0 (build the `BountyDef` with the same fields other tests use, e.g. `game/tests/all/bounties_tests.rs`). Put 2 wood in `play.inventory`.
     - `Water`: teleport to a river bank with `river_tp_pose` (`pose.rs:74`) and then 1.0 m into the water (shallow, depth < 1.2 m). If no river is near, use the lake shore. Log which one.
     - `Cars`: find the nearest POI whose `building_id` is `gas_station`, then teleport 12 m away from it on flat ground facing it (use `world.world_gen` POI list, see `world/src/generator_contents.rs:45` `chunk_contents`). Do NOT spawn cars here (R56-03 does that).
     - `Ammo`: teleport to plains (`find_plains_anchor`, `horse.rs:279`), equip `"pistol"` with `equip_test_weapon` (`gear.rs`), put `pistol_ammo` 36 in the bag.
     - `Pins`: teleport to plains, then set `play.map.death_spot = Some(player XZ + (20.0, 0.0))` (field is pub, `game_camp/src/map/state.rs:38`).
   - Clear zombies in every pose (`if let Some(z) = actors.zombies.as_mut() { z.list.clear(); }`).
   - Log one line `broken-loops: <key> at <x> <z>` through `log::info!`.
2. `mod.rs`: `mod broken_loops;` and `#[cfg(test)] mod broken_loops_tests;`; `pub(crate) use broken_loops::{BrokenLoopFlag, BROKEN_LOOP_FLAG_NAMES};`; add `pub broken_loop: Option<BrokenLoopFlag>` to `TestFlags`; parse `--broken-loops=<name>` in `from_args` (unknown: `log::warn!` with the names, no panic).
3. `apply.rs`: call `apply_broken_loop_flag` from `apply_startup` when `session.test_flags.broken_loop` is `Some(flag)` (same place as `hit_feel`).
4. `game_camp/src/map/markers.rs`: add variant `Car` to `MapMarkerKind` (after `Waypoint`), with a doc line "Parked car (R56)". `collect_markers` does NOT push it yet (R56-06 does).
5. `rotland_ui/src/map_ui/draw_icons.rs`: add `pub fn draw_car_icon(painter: &egui::Painter, at: Pos2)`: a small grey rounded rect with two dark wheel dots, same size as `draw_death_icon` (line 83). `rotland_ui/src/map_ui/draw.rs` (~line 174-180): add the `Car` arm.
6. `rotland/src/app/minimap_draw.rs` (match at 154-226): add a `Car` arm drawing the same icon (copy the `Death` arm's pattern at 226).
7. `broken_loops_tests.rs`:
   - `parse`/`key` round trip for all five names; `"BOGUS"` -> `None`; case-insensitive `"Water"`.
   - `TestFlags::from_args(["--broken-loops=ammo"])` gives `Some(BrokenLoopFlag::Ammo)`; `--broken-loops=bad` gives `None` and no panic.
   - `MapMarkerKind::Car` is distinct from `Death` (derive check).

## Do not
- No bounty, water, car, magazine or pin logic (other tasks). Only the poses and the icon.
- No sounds. No writes to real save folders. No edits to `rotland/src/app/state.rs` or `rotland/src/main.rs` (lead).
- Do not run the game in this task (pictures come in R56-07).

## Worker notes
- Changed: `rotland/src/app/test_flags/broken_loops.rs` (new, 189 lines: enum, parse/key, the five poses, bounty/ammo/pins state), `broken_loops_tests.rs` (new, 6 tests), `mod.rs` (mods, re-export, `broken_loop` field, `--broken-loops` parse), `apply.rs` (3 lines calling the pose after `hit_feel`), `game_camp/src/map/markers.rs` (`MapMarkerKind::Car`), `rotland_ui/src/map_ui/draw_icons.rs` (`draw_car_icon`), `rotland_ui/src/map_ui/draw.rs` (`Car` arm), `rotland/src/app/minimap_draw.rs` (`Car` arm, `Rect` import).
- Shared lines: none needed. `state.rs`, `main.rs`, `lib.rs` untouched.
- Poses (all from `--broken-loops=<name>`, `--save-dir` any scratch folder):
  - `bounty`: camp centre, adds a deliver-4-wood bounty (dollars 10) and 2 wood in the bag. Takes effect once R56-04 lands the bag sync.
  - `water`: first river, walked in from the bank to the water and 1.0 m further, facing along the river. Logs the depth. Not yet checked against the 1.2 m shallow limit (it logs the value).
  - `cars`: 12 m east of the gas station nearest camp (scan radius 4 chunks), facing it. Spawns no car (R56-03 does).
  - `ammo`: plains spot, pistol equipped, pistol_ammo topped up to 36.
  - `pins`: plains spot, `play.map.death_spot` set 20 m east of the player.
  - Each pose clears zombies and logs `broken-loops: <key> at <x> <z>`.
- Deviation: the pose code is one file (189 lines), not split, so `Files:` stayed as listed.
- Gate needed `assets/models.pack` copied into the worktree (ignored by git, not committed).
- Open question: the water pose uses the first river; if the owner wants a lake instead, say so.
- No game run done in this task (pictures come in R56-07).

## Gate report
- date: 2026-12-04
- base: main
- files changed (9): game_camp/src/map/markers.rs, rotland/src/app/minimap_draw.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/broken_loops.rs, rotland/src/app/test_flags/broken_loops_tests.rs, rotland/src/app/test_flags/mod.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/draw.rs, tasks/R56-01-broken-loops-flags.md
- tests passed: 2440
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
