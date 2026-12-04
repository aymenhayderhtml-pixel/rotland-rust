# R58-05: siege hooks (old night horde off, zombie "bang at", Guard teammates hold the gate)

Wave 1. Read first: `tasks/R58-common.md` (design 3, 8, 9), `game_zombie/src/director/config.rs:21-32` and `:117-125`, `game_zombie/src/director/system.rs:110-137`, `data/director.json`, `game/tests/all/director_tests.rs:96-145`, `game_zombie/src/zombie/brain_extras.rs:96-185`, `game_zombie/src/zombie/brain_actions.rs:62-90` (Investigate with `bang_on_arrive`) and `:184-195` (`think_bang`), `game/tests/all/zombie_extras_tests.rs:1-110` (brain test rig), `game_camp/src/guild/companion/mod.rs`, `squad.rs:30-60`, `tick.rs:36-45` and `:286-335`, `geometry.rs:12-60` and `:120-154`, `tuning.rs`, `game/tests/all/companion_tests.rs:1-70` and `:148-197` (`guard_stays_within_leash`).

Test: siege_hooks

Files: game_zombie/src/director/config.rs, game_zombie/src/director/system.rs, data/director.json, game/tests/all/director_tests.rs, game_zombie/src/zombie/brain_extras.rs, game_camp/src/guild/companion/mod.rs, game_camp/src/guild/companion/squad.rs, game_camp/src/guild/companion/tick.rs, game_camp/src/guild/companion/guard_post.rs, game/tests/all/siege_hooks_tests.rs, tasks/R58-05-siege-hooks.md

## Goal
Three small hooks the camp-night wiring needs. Nothing changes in the game until R58-06 calls them, except: the old "20 zombies every night" camp horde stops.

## Do
1. Director switch:
   - `config.rs` `DirectorRulesConfig`: new `#[serde(default)] pub night_horde_enabled: bool,` with doc "R58: false = camp nights (`data/camp_nights.json`) run the camp attacks, not the director". In `Default` rules: `night_horde_enabled: false,`.
   - `data/director.json` `rules`: add `"nightHordeEnabled": false`.
   - `system.rs:124`: `if input.is_night && self.config.rules.night_horde_enabled {`.
   - `director_tests.rs` `director_one_night_horde_per_night`: make `cfg` mutable and set `cfg.rules.night_horde_enabled = true;` before `Director::new` (the test keeps its name and checks).
2. `brain_extras.rs`, after `walk_to_spot`: `/// R58: walk to spot (ignoring the player on the way), then bang there (camp wall attacks).` `pub fn bang_at(&mut self, spot: Vec3) { if self.state == ZombieState::Dead { return; } self.enter_investigate(spot, true); }`.
3. Companion guard posts:
   - `squad.rs`: field `pub(super) guard_anchor: Option<Vec3>` (None in `new`); `pub fn set_guard_anchor(&mut self, anchor: Option<Vec3>)` and `pub fn guard_anchor(&self) -> Option<Vec3>` (doc: "R58: while Some, Guard-order teammates stand at this point (the camp gate) instead of patrolling").
   - `guard_post.rs` (NEW, under 50 lines): `pub(super) fn hold_guard_post(member: &mut MemberBody, anchor: Vec3, slot: usize, camp: Vec3, cfg: &CompanionConfig, dt: f32, move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3)`: post = `xz(anchor) + camp_slot_offset(slot)`; if farther than `STOP_RADIUS`: step `dir * (cfg.walk_speed * dt).min(dist)` through `clamp_guard_step(member, step, camp, cfg)` and `apply_step`, yaw toward the post, anim Walk; else anim Idle. Imports from `super::geometry`, `super::squad::MemberBody`, `super::tuning::STOP_RADIUS`, `super::types::CompanionAnim`, `super::config::CompanionConfig`.
   - `mod.rs`: `mod guard_post;`.
   - `tick.rs`: right after `let cfg = &self.cfg;` add `let guard_anchor = self.guard_anchor;`. In the order `match`, add a NEW arm BEFORE the existing `RecruitOrder::Guard =>` arm: `RecruitOrder::Guard if guard_anchor.is_some() => { let anchor = guard_anchor.unwrap_or(world.camp); super::guard_post::hold_guard_post(member, anchor, slot, world.camp, cfg, dt, move_body); }`. Do not change the existing arm. Combat (targets) still runs before this match, so Guard teammates still fight.

## Tests (`game/tests/all/siege_hooks_tests.rs`, all `siege_hooks_*`)
- Director: `load_default()` has `night_horde_enabled == false` and 120 s of night gives NO `CampAttack`; old JSON without the key (copy the custom JSON from `director_config_custom_json_and_load_file`) loads with false; with the flag true there is exactly one per night (short loop).
- Brain (copy the `Rig`, `flat_world`, `make_brain`, `sense`, `tick` helpers from `zombie_extras_tests.rs`): `bang_at` puts a live brain in `Investigate` with `goal() == spot`; after walking frames (target None) it reaches `Bang`; with the player visible at 5 m on the way (target Some, not in safe zone) it still reaches `Bang` (ignores the player en route); a dead brain stays `Dead` (kill it the way the extras tests do, or skip this case if there is no way and say so in Worker notes).
- Companion (copy `load_cfg`, `make_recruit`, `free_move`, `draw_for` from `companion_tests.rs`): `guard_anchor()` is None by default and returns what was set; a Guard recruit with anchor (0, 0, -17), camp at ZERO, no zombies, 200 ticks of 0.05 s ends within 2.0 m of the anchor (slot offset 1.6) and is Idle; after `set_guard_anchor(None)` and 400 more ticks it is back within `guard_radius` (data 14) of the camp; a Follow recruit ignores the anchor (still follows the player); a Stay recruit ignores it.

## Do not
- Shared line (lead adds at merge; add for the gate, revert, list in Worker notes): `game/tests/all/main.rs` `mod siege_hooks_tests;`.
- Do not change other brain behaviour, other companion orders, `CompanionWorld` (17 literals use it), `rotland/`, or the director's waves.
- `tick.rs` is already ~364 lines: add only the lines above. No sounds.

## Worker notes
- Files changed:
  - `game_zombie/src/director/config.rs`, `game_zombie/src/director/system.rs`, `data/director.json`, `game/tests/all/director_tests.rs`
  - `game_zombie/src/zombie/brain_extras.rs`
  - `game_camp/src/guild/companion/mod.rs`, `game_camp/src/guild/companion/squad.rs`, `game_camp/src/guild/companion/tick.rs`, `game_camp/src/guild/companion/guard_post.rs`
  - `game/tests/all/siege_hooks_tests.rs`, `tasks/R58-05-siege-hooks.md`
- Pub names added:
  - `DirectorRulesConfig.night_horde_enabled: bool` (`#[serde(default)]`, default `false`)
  - `ZombieBrain::bang_at(&mut self, spot: Vec3)`
  - `CompanionSquad::set_guard_anchor(&mut self, anchor: Option<Vec3>)`
  - `CompanionSquad::guard_anchor(&self) -> Option<Vec3>`
- Shared line (reverted before commit; add at merge):
  - `game/tests/all/main.rs`: `mod siege_hooks_tests;`
- Test names (`game/tests/all/siege_hooks_tests.rs`, all 9 passed when `mod siege_hooks_tests;` was active in `game/tests/all/main.rs` during the full 2556-test run):
  - `siege_hooks_director_default_disables_night_horde`
  - `siege_hooks_director_missing_key_defaults_false`
  - `siege_hooks_director_enabled_emits_one_night_horde`
  - `siege_hooks_bang_at_sets_investigate_and_reaches_bang`
  - `siege_hooks_bang_at_ignores_visible_player_en_route`
  - `siege_hooks_bang_at_dead_brain_stays_dead`
  - `siege_hooks_guard_anchor_default_and_setter`
  - `siege_hooks_guard_holds_anchor_and_returns_when_cleared`
  - `siege_hooks_follow_and_stay_ignore_guard_anchor`
- Wiring notes:
  - `Director::update` no longer emits `CampAttack` / `HordeEvent::CampAttack` unless `rules.night_horde_enabled` is `true` (`data/director.json` sets `"nightHordeEnabled": false`).
  - `ZombieBrain::bang_at(spot)` calls `enter_investigate(spot, true)`; `think_investigate` skips player-spotting while walking and transitions to `ZombieState::Bang` within 1.5 m of `spot`.
  - `CompanionSquad::set_guard_anchor(Some(gate))` holds non-combat `RecruitOrder::Guard` teammates at `xz(anchor) + camp_slot_offset(slot)` clamped by `guard_leash`, while combat targeting still runs first.
- Deviations / open questions:
  - None. Note: `assets/models.pack` (gitignored) was hard-linked from `/home/aymen/Documents/rotland-rust/assets/models.pack` in the worktree so the full `cargo test` suite's `horse_ride` pack tests run.

## Gate report
- date: 2026-12-04
- base: main
- files changed (11): data/director.json, game_camp/src/guild/companion/guard_post.rs, game_camp/src/guild/companion/mod.rs, game_camp/src/guild/companion/squad.rs, game_camp/src/guild/companion/tick.rs, game/tests/all/director_tests.rs, game/tests/all/siege_hooks_tests.rs, game_zombie/src/director/config.rs, game_zombie/src/director/system.rs, game_zombie/src/zombie/brain_extras.rs, tasks/R58-05-siege-hooks.md
- tests passed: 2547
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
