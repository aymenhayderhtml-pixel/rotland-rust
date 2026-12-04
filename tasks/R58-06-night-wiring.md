# R58-06: camp nights wiring A (state, spawning, wall damage, breach, save, scripted run)

Wave 2 (after wave 1 is merged). Read first: `tasks/R58-common.md`, the `## Worker notes` of R58-01, 02, 03, 05 (real names win over this file if they differ), `game_camp/src/camp_nights/` (API), `rotland/src/camp.rs`, `rotland/src/camp/persist.rs`, `rotland/src/camp/tests.rs:1-12`, `rotland/src/play/spawn.rs:129-237`, `rotland/src/app/frame_camp.rs:9-30` and `:147-167`, `rotland/src/app/frame_sim.rs:66-75`, `rotland/src/app/test_flags/tick.rs`, `rotland/src/app/state.rs:355-366` (`session.last_dt`).

Test: night_wiring

Files: rotland/src/camp.rs, rotland/src/camp/nights.rs, rotland/src/camp/persist.rs, rotland/src/camp/tests.rs, rotland/src/play/spawn.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_camp_nights.rs, rotland/src/app/frame_sim.rs, rotland/src/app/test_flags/tick.rs, tasks/R58-06-night-wiring.md

## Goal
Nights really happen: probes and sieges spawn at the camp, attackers bang the walls, walls lose HP, a breach makes the camp unsafe, everything saves, and the scripted siege run passes. (Looks, HUD, map, trader closing, E repair and guard posts are R58-07.)

## Do
1. `rotland/src/camp.rs`: field `pub nights: game::camp_nights::CampNights,` (doc "Camp nights: probes, sieges, warning, breach (R58)"), built in `Camp::new` from `CampNightsConfig::from_repo()` (error -> `Err(format!("data/camp_nights.json: {e}"))`, like the other loaders). Add `mod nights;`.
2. `rotland/src/camp/nights.rs` (NEW, under 120 lines, `use super::*;`), `impl Camp`:
   - `pub fn repair_walls_from_bag(&mut self, bag: &mut Inventory) -> Option<(f32, Vec<(String, u32)>)>`: None when walls level 0, walls full, or nothing to take. Else `game::camp_nights::repair_take(&|id| bag.count(id), missing, &self.upgrades_config.wall_repair_hp, &cfg.repair_order, cfg.repair_per_press)`, `bag.remove(id, n)` for each, then `self.upgrades.repair_walls(&self.upgrades_config, &mats)`; returns (restored, taken).
   - `pub fn night_look(&self) -> world::CampNightLook`: `wall = world::WallLook::from_hp(self.upgrades.wall_hp, self.effects().wall_hp_max, self.nights.config().damaged_below_frac)`, `red_smoke = self.nights.red_smoke()`.
3. `persist.rs`: `save_into` adds `sys.extra.insert("camp_nights".into(), self.nights.to_save());`. `load_from`: if `sys.extra.get("camp_nights")` is Some and `load_save` returns false, push the warning `"Camp night data was damaged and was reset"`.
4. `spawn.rs`: `pub fn spawn_camp_night_attack(&mut self, size: usize, brutes: usize, spawn_dist: f32, camp_center: Vec3, zombies: &mut Zombies, physics: &PhysicsWorld) -> Vec<u64>`: `count = (size + brutes).min(self.spawner_hard_cap().saturating_sub(zombies.alive()))`; centre = `camp_center + Vec3::new(a.cos(), 0.0, a.sin()) * spawn_dist` with `a = self.spawner.rng.range(0.0, std::f32::consts::TAU)`; members offset and grounded exactly like the existing wave code (`i * 2.4` angle, `sqrt(i) * 1.5`, `physics.ground_height` + 0.1); the first `brutes` are `"brute"`, the rest `self.spawner.config.pick_type_id_core(&mut self.spawner.rng, true, false)`; return the spawned ids. No horde object (each zombie gets its own order).
5. `rotland/src/app/frame_camp_nights.rs` (NEW, under 200 lines): `pub(super) fn update_camp_nights(dt: f32, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &SessionState)`:
   - Site = `world.world_gen` first settlement (clone); return if none, if `play.play` or `actors.zombies` is None.
   - Once per process (a `static FORCED: AtomicBool`): if `session.test_flags.camp_night` is Some: `nights.set_test_mode(true)`; Probe -> `force_tonight(NightKind::Probe, day, hour)`, every other flag -> `force_tonight(NightKind::Siege, day, hour)`.
   - Wall radius from `play_state.camp.upgrade_view.guard_inputs()` layout (`wall_radius`; fallback 20.0 `// data: camp_layout.json wallRadius`).
   - Build `Vec<NightZombie>` from living zombies within `near_camp_m + wall_radius` of the camp centre (`banging = brain.state() == ZombieState::Bang`), the `CampNightInput` (day `play.clock.day`, hour `play.hour`, player `actors.player`, walls level, `wall_hp`, `effects().wall_hp_max`), call `tick`. Drop the zombie list before changing zombies.
   - `out.wall_damage > 0` -> `camp.upgrades.damage_walls(out.wall_damage)`.
   - Events: `SpawnAttack` -> `spawn_camp_night_attack(..)` then `nights.set_attackers(ids)`. Every event with `event_message` -> `ui.hud.notify(msg, kind)`: `event_is_danger` -> `NotificationKind::Danger`, `WarningStarted` -> `Warning`, else `Info`.
   - Orders: `BangAt(spot)` -> `brain.bang_at(spot)` when `should_reissue(state)`; `EnterYard(spot)` -> `brain.walk_to_spot(spot)` when state is Idle, Bang or Eat.
   - Private pure `fn should_reissue(state: ZombieState) -> bool` = Idle | Wander | Eat, with `#[cfg(test)]` tests `night_wiring_reissue_*`.
6. `frame_camp.rs`: rename `_session` to `session`; at the end of the function (before the fps line) call `super::frame_camp_nights::update_camp_nights(dt, world, actors, play, ui, session);`.
7. `frame_sim.rs:70`: the camp only seals the player off when it is not breached: `&& play.play.as_ref().is_none_or(|p| p.camp.nights.camp_safe())` on `player_in_safe_zone`.
8. `test_flags/tick.rs`, just above the R58-01 print block: if `camp_night_run` is Some and `play.play` is Some: `run.step(session.last_dt, nights.attack_active(), nights.attackers().len(), wall_hp, wall_max, nights.traders_open())`; when `run.wants_repair()`: `before = wall_hp`, `camp.repair_walls_from_bag(&mut play_state.inventory)`, `hotbar.on_inventory_changed(&inventory)`, `run.note_repair(before, camp.upgrades.wall_hp)`.

## Tests (`rotland/src/camp/tests.rs` and the new file, all `night_wiring_*`)
Save round trip (`force_tonight(Siege, 7, 12.0)`, save, load into a new `Camp`, same `to_save()`); old save (`save::Systems::default()`) loads with no warning; damaged `camp_nights` value gives the warning; repair: level 1, hp 100, bag wood 10 -> +125, wood 5 left, hp 225; full walls / level 0 / empty bag -> None; scrap used when no wood; `night_look` at level 1: hp 500 Whole, 200 Damaged, 0 Breached; `should_reissue` cases.

## How to see it (lead / R58-08)
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r58-saves --camp-levels=1,0,0,0,0 --camp-night=siege --hour=21 --camp-pose=inside --give=wood:20 --seconds=170` must print `camp night: PASS`. Run it once yourself (copy `assets/models.pack` into the worktree first, `ROTLAND_REPO=$PWD`); paste both lines in Worker notes.

## Do not
- Shared line (lead adds at merge; add for the gate, revert, list in Worker notes): `rotland/src/app/mod.rs` `mod frame_camp_nights;` (after `mod frame_camp_guards;`).
- No HUD/map/look/prompt work (R58-07). Do not touch `state.rs`, `main.rs`, `game_camp/`, `world/`. No sounds.

## Worker notes
- Files changed (10):
  - `rotland/src/camp.rs`: added `mod nights;` and `pub nights: game::camp_nights::CampNights` initialized from `CampNightsConfig::from_repo()` in `Camp::new`.
  - `rotland/src/camp/nights.rs` (new, 48 lines): `Camp::repair_walls_from_bag` and `Camp::night_look`.
  - `rotland/src/camp/persist.rs`: saves and loads `"camp_nights"` in `sys.extra`, pushing `"Camp night data was damaged and was reset"` on corrupt data.
  - `rotland/src/play/spawn.rs`: added `PlayState::spawn_camp_night_attack`.
  - `rotland/src/app/frame_camp_nights.rs` (new, 189 lines): `update_camp_nights`, `should_reissue`, `SpawnAttack` / `SpawnYard` spawning, HUD notifications, wall damage, and attacker orders.
  - `rotland/src/app/frame_camp.rs`: renamed `_session` to `session` and called `super::frame_camp_nights::update_camp_nights(dt, world, actors, play, ui, session)`.
  - `rotland/src/app/frame_sim.rs`: gated `player_in_safe_zone` on `play.play.as_ref().is_none_or(|p| p.camp.nights.camp_safe())`.
  - `rotland/src/app/test_flags/tick.rs`: feeds `camp_night_run.step(...)` and performs scripted repair (`repair_walls_from_bag`, `hotbar.on_inventory_changed`, `note_repair`) before the print block.
  - `rotland/src/camp/tests.rs` & `tasks/R58-06-night-wiring.md`.
- Shared line (added temporarily for gate and scripted run, then reverted before commit):
  - `rotland/src/app/mod.rs`: `mod frame_camp_nights;` right after `mod frame_camp_guards;`
- Test names (4 `night_wiring_*`):
  - `night_wiring_save_round_trip_and_warnings` (`rotland/src/camp/tests.rs`)
  - `night_wiring_repair_walls_from_bag_cases` (`rotland/src/camp/tests.rs`)
  - `night_wiring_night_look_cases` (`rotland/src/camp/tests.rs`)
  - `night_wiring_reissue_allows_idle_wander_eat_only` (`rotland/src/app/frame_camp_nights.rs`)
- Scripted run output (`ROTLAND_REPO=$PWD flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r58-06-saves --camp-levels=1,0,0,0,0 --camp-night=siege --hour=21 --camp-pose=inside --give=wood:20 --seconds=170`):
  - `camp night: mode=siege t=5.3 attackers=22 hp_start=500 hp_min=450 repair=450->500 breached=false traders_closed=false`
  - `camp night: PASS`
  - Also verified `--camp-night=breach`: `camp night: mode=breach t=4.9 attackers=22 hp_start=25 hp_min=0 repair=0->0 breached=true traders_closed=true` / `camp night: PASS`.
- Deviations: none. (`assets/models.pack`, gitignored, was copied from `/home/aymen/Documents/rotland-rust/assets/models.pack` into the worktree for full tests and scripted runs.)
- Open questions: none.

## Gate report
- date: 2026-12-04
- base: main
- files changed (11): rotland/src/app/frame_camp_nights.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_sim.rs, rotland/src/app/mod.rs, rotland/src/app/test_flags/tick.rs, rotland/src/camp/nights.rs, rotland/src/camp/persist.rs, rotland/src/camp.rs, rotland/src/camp/tests.rs, rotland/src/play/spawn.rs, tasks/R58-06-night-wiring.md
- tests passed: 2594
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
