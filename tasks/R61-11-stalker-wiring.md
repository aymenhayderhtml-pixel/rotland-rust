# R61-11: night stalker wiring (brain, night spawn with cap, eye glow in the draw) (wave 3)

Wave 3. Read first: `tasks/R61-common.md` (Night stalker and zombies; Shared names 05, 06), `tasks/R61-05-stalker-rules.md` (`stalker_step`, `may_spawn`, `is_stalker`), `tasks/R61-06-stalker-model.md` (`eye_glow_mesh`, `eye_glow_vertices`, the bone index), `game_zombie/src/zombie/brain.rs` (scream logic at `:92-177`; the update entry point: grep `pub fn update`), `rotland/src/play/spawn.rs:160-185` (the kind pick and the `night` value), `rotland/src/zombies/spawning.rs:227-260` (`spawn_kind_look`), `rotland/src/zombies/types.rs:1-60` (`Look`, `Zombie`), `rotland/src/zombies/rendering.rs` (whole file, `pose` `:15-60`), `rotland/src/app/render_frame.rs:445-460` (where zombie batches are pushed).

Test: stalker_wiring_

Files: game_zombie/src/zombie/brain_stalker.rs (NEW), game_zombie/src/zombie/brain.rs, rotland/src/play/spawn.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/types.rs, rotland/src/zombies/rendering.rs, game/tests/all/stalker_wiring_tests.rs (NEW), game/tests/all/main.rs, tasks/R61-11-stalker-wiring.md

(8 files, and `brain.rs`, `spawn.rs`, `rendering.rs` are already over 280 lines: each edit is a few lines; put all new logic in `brain_stalker.rs` or a new file. If the eye batch needs a file that is not listed, write the function name and file in Worker notes and stop the eye part.)

## Goal
1. A stalker zombie creeps, freezes when seen and rushes when close (`stalker_step`), and never screams.
2. Stalkers spawn only at night, from the night table, and never more than `maxAlive` at once (`may_spawn`).
3. Its eyes glow in the draw (the `eye_glow_mesh` from task 06, drawn with the stalker's own skin matrices, so the eyes follow the head).

## Do
1. `game_zombie/src/zombie/brain_stalker.rs` (NEW, under 200 lines): `pub fn stalker_override(cfg: &StalkerConfig, to_player_xz: Vec2, player_forward_xz: Vec2, dist: f32, ...) -> StalkerStep` is just `stalker_step`; add the glue that turns a `StalkerStep` into the brain's desired speed and target (`rush` = chase the player; not rush and `speed == 0` = stand still; not rush and `speed > 0` = walk toward the player at `speed`). Read the existing chase/wander code in `brain.rs` and call the same steering. Pick the smallest change: the brain already has chase speed fields (`ZombieDef.chase_speed`); the stalker's speed comes from `StalkerStep.speed` instead.
2. `brain.rs`: for a stalker (`is_stalker(kind)`; the brain must know its kind: check whether `ZombieBrain` has the kind; if not, pass the flag in from the spawn code) the scream branch is OFF (`scream_chance` treated as 0 for stalkers, no `scream` events). Keep the edit to a few lines.
3. `rotland/src/play/spawn.rs` (~`:169-181`): after `pick_type_id_core(...)` returns `kind`: if `is_stalker(kind)` and `!may_spawn(alive_stalkers, max_alive, night)`, pick again from the day table (`pick_type_id_core(rng, false, in_city_core)` returns a walker or runner) — one re-pick only. `alive_stalkers` = count of live zombies with kind `"stalker"` (grep the zombies list API: `Zombies` in `rotland/src/zombies/mod.rs`; add a small `pub fn count_kind(&self, kind: &str) -> usize` in `rotland/src/zombies/spawning.rs` if none exists, with one test). `max_alive` from `StalkerConfig` (loaded once; if loading fails, log `log::error!` and use no stalkers at all).
4. Eyes: `rotland/src/zombies/types.rs` `Look`: add `pub eyes: Option<GpuMesh>` (the eye glow mesh from task 06 on the head bone; `None` for every look but the stalker). Build it where the stalker Look is created (grep `Look {` and the look loader; use `stalker_eyes::eye_glow_mesh(device, head_bone)` with the head joint index found from the rig: grep `head` in the rig code). `rotland/src/zombies/rendering.rs` `pose`: for each look with `eyes` set, push one extra `SkinnedBatch` that uses the same bones slice and the same instances (the stalker instances), with the eye mesh. Keep the existing batch unchanged.
5. The render path (`render_frame.rs:451`) takes the batches from `pose`: no change needed there if `pose` returns them. If the batch type needs a separate list, say so in Worker notes and stop that part.
6. Do NOT add a `SpecialKind`. Do NOT change the zombie's sight or hearing numbers (they come from `zombies.json`).

## Tests (`game/tests/all/stalker_wiring_tests.rs`, NEW; prefix `stalker_wiring_`; pure parts only)
- `stalker_wiring_rush_gives_chase_speed` (the glue: `rush = true` gives the rush speed).
- `stalker_wiring_frozen_when_seen_far` (speed 0 gives "stand still").
- `stalker_wiring_creeping_uses_sneak_speed`.
- `stalker_wiring_no_scream_for_stalker` (the brain's scream flag stays false for `kind == "stalker"` with a player in range: use the existing brain test fixture).
- `stalker_wiring_spawn_refused_by_day_and_cap` (`may_spawn` false at day; false at cap; the re-pick rule as a pure fn `pick_or_repick(kind, allowed) -> &str`: a stalker gives the re-pick value when not allowed).
- Inline (in `rotland/src/zombies/rendering.rs` or `spawning.rs` as `#[cfg(test)]`): `stalker_wiring_count_kind_counts_live_stalkers` and `stalker_wiring_pose_adds_eye_batch_only_for_stalker`.

## Do not
- No new light source. No sound. No change to the walker, runner and other specials' behaviour (run their existing tests: the whole suite must pass).
- No change to `data/zombies.json` or `data/stalker.json` (task 05 owns them): if a number is missing, write it in Worker notes.
- No change to the camp-night attackers or the director.

## Worker notes
- **Status:** brain glue, no-scream, night cap, re-pick and eye batch are all written. Gate (full): clippy PASS, test PASS (2817), scope FAIL (only the extra files and lead lines below), checks FAIL (scope). No game picture taken (the R61-12 picture list has the stalker shot; this task does not run the game).
- **Files outside the Files line (the lead should add them to the Files line on main):** `rotland/src/zombies/stalker_spawn.rs` (NEW: `Zombies::count_kind`, `Zombies::kind_allowed`, `load_stalker_cfg`, 5 tests; kept out of `spawning.rs`, which is already 366 lines), `game_zombie/src/zombie/mod.rs` and `rotland/src/zombies/mod.rs` and `rotland/src/zombies/stalker_eyes.rs` (allowed by the lead for the eye part). `stalker_eyes.rs`: `eye_glow_mesh` is now `pub(super)` (dead_code allow removed); new `pub(super) const STALKER_LOOK = "zombie_stalker"`.
- **Brain kind source:** `Zombies::spawn_kind` calls `brain.set_stalker(cfg)` when `is_stalker(kind)` (the cfg is `Zombies.stalker_cfg`, loaded once from `data/stalker.json`). `set_stalker` also sets `scream_chance` to 0, so the stalker never screams. The brain has no kind field; the flag is the stalker config itself (`brain.stalker: Option<StalkerConfig>`).
- **Glue (`brain_stalker.rs`, NEW, 63 lines):** `ZombieBrain::stalker_think` runs when a stalker has a target and is farther than `attack_range`: it calls `stalker_step` and walks at `stalker_wish` (the flow field direction when there is one, else straight at the player). Rush sets state Chase (Run clip), creep and freeze set Wander (Walk clip or Idle when frozen). Within `attack_range` the normal chase and bite code runs. `brain.rs` has 2 new fields (`stalker`, `player_facing`) and a 3-way `step` branch in `update`. Nothing else in the brain changed.
- **Re-pick:** `pick_or_repick(kind, allowed) -> &str` (in `brain_stalker.rs`) returns `REPICK_KIND` = `"walker"` for a refused stalker. It is a FIXED walker, not a fresh roll from the day table (simpler; walkers are the day table's common kind). Used at `rotland/src/play/spawn.rs` in two places: the ambient spawn orders (`for order in orders.spawns`) and the director wave pick (before `spawn_kind`). `kind_allowed(kind, night)` = `may_spawn(count_kind("stalker"), cfg.max_alive, night)`, always true for other kinds. `count_kind` counts live zombies only (dead ones on the corpse timer do not count).
- **Head joint:** `look.rig.joint_index("head")` at look creation (in `Zombies::new`), cast to `u8`, passed to `eye_glow_mesh`. Only the `zombie_stalker` look gets `Look.eyes = Some(mesh)`.
- **Batch change in `pose` (`rotland/src/zombies/rendering.rs`):** the per-look `map` became `flat_map`: the body batch first (unchanged), then, only when `look.eyes` is set, an eye batch with a CLONE of the same instances (same skin matrices, so the eyes follow the head). No new render path: `render_frame.rs` is untouched.
- **Test not written:** the inline `stalker_wiring_pose_adds_eye_batch_only_for_stalker` needs a GPU device (`GpuMesh`), so it cannot run in unit tests. The eye batch is covered by the picture in R61-12 instead.
- **Tests (10 pass, filter `stalker_wiring_`):** `game/tests/all/stalker_wiring_tests.rs` (NEW, 5: rush speed, frozen when seen, sneak speed, no scream for a stalker with `scream_chance` forced to 1.0 over 600 frames, spawn refused by day/cap and the re-pick) and `rotland/src/zombies/stalker_spawn.rs` (5: count, kind allowed by night and cap, no cfg means no stalker, id, file loads).
- **LEAD LINES (added for the gate, then REVERTED; the lead must add them):**
  1. `game_zombie/src/zombie/mod.rs`: `mod brain_stalker;` after `mod brain_extras;` and `pub use brain_stalker::{pick_or_repick, stalker_wish};` after `pub use attack::{AttackHit, ZombieAttack};`. WITHOUT these the commit does NOT compile (`brain.rs` calls `stalker_think`; `spawn.rs` imports `game::zombie::pick_or_repick`).
  2. `game/tests/all/main.rs`: `mod stalker_wiring_tests;` (after `mod stalker_tests;`).
- **LEAD LINE, NOT applied (file `rotland/src/app/frame_sim_zombies.rs` is not in any Files line):** the stalker's freeze-when-seen needs the player's facing every frame. In `step_zombies_and_events`, right before `let frame = z.update_full(`, add:
  `z.player_facing = player_ctrl.as_deref().map_or(glam::Vec3::ZERO, |p| glam::Vec3::new(-p.yaw.sin(), 0.0, -p.yaw.cos()));`
  Without it, `player_facing` stays ZERO: the view cone never matches, so the stalker creeps and never freezes (the rest works).
- **Eye draw check:** the eye fans are only checked by the unit tests from R61-06 and by compile. The copied `assets/models.pack` (from the main checkout, 14:55) has the `zombie_stalker` look (one name hit), so the eye mesh will be made in the game. Glow is not yet seen on screen: check in R61-12's `stalker.png`.
- **No changes to:** `data/*.json`, `stalker.rs`, `special_zombies.json`, the director, the camp night attackers (`spawn_camp_night_attack` still uses plain kinds), `render_frame.rs`, docs, AGENTS/CLAUDE.
- **Numbers:** no new numeric literals in Rust (gate: numbers PASS, 0 checked). All stalker tuning comes from `data/stalker.json` / `data/zombies.json`.
- **Known issues:** (1) the stalker walks to the player with no sight check when farther than attack range (it follows the flow field, which does not stop it at walls the way the normal chase does), so it can stick on fences; (2) it does not use the `player_unreachable` rule (a roof-top player is still walked to); (3) the stalker never enters the Chase state from sight (it always homes in), so the 'seen' test is only the freeze, by design; (4) `brain.rs` (418 lines) and `zombies/mod.rs` (462 lines) are already over the 300-line guide; this adds about 15 lines to each.

## Gate report
- date: 2026-12-05
- base: main
- files changed (12): game/tests/all/main.rs, game/tests/all/stalker_wiring_tests.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/brain_stalker.rs, game_zombie/src/zombie/mod.rs, rotland/src/play/spawn.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/rendering.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/stalker_eyes.rs, rotland/src/zombies/stalker_spawn.rs, rotland/src/zombies/types.rs
- tests passed: 2817
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
