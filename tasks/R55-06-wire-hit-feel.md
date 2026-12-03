# R55-06: wire hit pause, melee camera shake, and pooled blood marks

Wave 2 (after Wave 1 merged + Pre-Wave-2 fields in `state.rs`). Read first: `tasks/R55-common.md`, `rotland/src/app/frame_actors.rs`, `rotland/src/app/frame_actors_combat.rs` (lines 14-140), `rotland/src/app/frame_actors_move.rs` (lines 250-349), `rotland/src/app/frame_sim.rs`, `rotland/src/app/render_frame.rs` (lines 247-325, 485-505), `rotland/src/app/start_world.rs` (lines 30-75), `rotland/src/app/stats.rs`, `rotland/src/blood_marks.rs`.

Test: wire_hit_feel

Files: rotland/src/blood_marks.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_sim.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, tasks/R55-06-wire-hit-feel.md

## Goal
Connect `HitPause`, `MeleeShake`, and `BloodPool`/`BloodSplatRenderer` to combat, simulation, camera, and rendering.

## Do
1. `rotland/src/app/start_world.rs`:
   - Load `let hf = game::HitFeelConfig::from_repo().unwrap_or_default();`
   - Reset `actors.hit_feel_cfg = hf;`, `actors.hit_pause = game::HitPause::new();`, `actors.melee_shake = game::MeleeShake::new();`, `render.blood_pool = game::BloodPool::new(hf.blood_max_marks);`.
   - Also set `z.hit_flash_duration = hf.flash_duration_sec;` if `actors.zombies` is loaded.
2. `rotland/src/app/frame_actors.rs` & `frame_actors_combat.rs`:
   - At the start of `update_actors` (BEFORE `step_melee_and_respawn`, AFTER `rig.update` so camera look NEVER freezes):
     `let hit_paused = actors.hit_pause.tick(dt);`
   - In `step_melee_and_respawn`: if `hit_paused`, return `None` early (freezes melee swing/combo simulation during hit pause).
   - Otherwise, after `c.update_with_wear(...)` in `step_melee_and_respawn`: if `c.hits > 0`:
     - `actors.hit_pause.trigger(&actors.hit_feel_cfg);`
     - If `actors.riding.car_id().is_none()`: `actors.melee_shake.trigger(&actors.hit_feel_cfg);`
3. `rotland/src/app/frame_actors_move.rs` (`update_camera_and_aim`, around lines 315-349):
   - `actors.melee_shake.update(dt, driving, &actors.hit_feel_cfg);`
   - When `!driving`: compute `let fwd = render.camera.forward(); let right = fwd.cross(Vec3::Y).normalize_or_zero(); let up = right.cross(fwd).normalize_or_zero();` and add `actors.melee_shake.offset(right, up)` to `render.camera.position` right next to `explosion_view.camera_shake_offset()`.
4. `rotland/src/app/frame_sim.rs` (`update_sim`):
   - Always drain `z.take_blood_events()` on `actors.zombies` and spawn splats into `render.blood_pool` (raycast `world.physics.raycast(pos + Vec3::Y * 0.8, Vec3::NEG_Y, 2.5)` for `(point, normal)`, fallback `(pos, Vec3::Y)`; deterministic yaw from position/count; radius `blood_kill_radius_m` if `died_now` else `blood_hit_radius_m`; lifetime `blood_lifetime_sec`).
   - Update `render.blood_pool.update(dt);`.
   - If `actors.hit_pause.is_paused()`, skip stepping zombies, guards, wildlife, dogs, team, siege (`return;` or guard the sim block, still keeping `render.explosion_view.update(dt, ...)` and `car_smoke` outside, or skip only the `if let Some(z) = actors.zombies.as_mut()` combat block). Do NOT call `Zombies::update_full` with `dt = 0.0` (that resets `on_floor`).
5. `rotland/src/app/render_frame.rs`:
   - `let hit_paused = actors.hit_pause.is_paused();`
   - Freeze player body animation (`anim_dt = if pose_frozen || hit_paused { 0.0 } else { session.last_dt };`) in both on-foot (line 320) and saddle-ride (line 262) branches.
   - Fill `render.blood_scratch` from `render.blood_pool.marks()` using `game::BloodPool::scale_factor(m, cfg.blood_fade_sec)` (skip `scale <= 0.01`) and push `render.blood_splat.build_batch(&gpu.device, &render.blood_scratch, cfg.blood_y_offset_m)` into `main` (next to `explosion_view.draw`, around line 491, NOT into `shadow`).
6. `rotland/src/app/stats.rs`:
   - Add `s.insert("bloodMarks".into(), render.blood_pool.marks().len().into());` and `s.insert("hitPaused".into(), actors.hit_pause.is_paused().into());`.
7. `rotland/src/blood_marks.rs` (or `frame_sim.rs` tests): add unit test `wire_hit_feel_blood_splat_conversion` verifying `BloodMark` -> `BloodSplatInstance` scaling and empty skip.

## Do not
- Do not save `blood_pool` or `hit_pause` in `save_load.rs`. No sounds. No edits to `state.rs` or `main.rs`.

## Worker notes
- What changed:
  - `rotland/src/app/start_world.rs`: loads `game::HitFeelConfig::from_repo().unwrap_or_default()`, resets `actors.hit_feel_cfg`, `actors.hit_pause`, `actors.melee_shake`, `render.blood_pool`, clears `render.blood_scratch`, and sets `z.hit_flash_duration = hf.flash_duration_sec` on `actors.zombies`.
  - `rotland/src/app/frame_actors.rs` & `rotland/src/app/frame_actors_combat.rs`: ticks `actors.hit_pause.tick(dt)` after `rig.update(...)` so camera look never freezes; `step_melee_and_respawn` returns `None` early while `hit_paused`; on `c.hits > 0`, triggers `actors.hit_pause.trigger(&actors.hit_feel_cfg)` and (when not driving) `actors.melee_shake.trigger(&actors.hit_feel_cfg)`. Added unit test `wire_hit_feel_hit_pause_does_not_retrigger` confirming hit pause cannot re-trigger from the same swing.
  - `rotland/src/app/frame_actors_move.rs`: updates `actors.melee_shake.update(dt, driving, &actors.hit_feel_cfg)` and adds `actors.melee_shake.offset(right, up)` to `render.camera.position` only when `!driving`.
  - `rotland/src/app/frame_sim.rs`: added `update_blood_marks` to advance `render.blood_pool.update(dt)` and always drain `z.take_blood_events()`, raycasting `world.physics.raycast(pos + Vec3::Y * 0.8, Vec3::NEG_Y, 2.5)` with `(pos, Vec3::Y)` fallback, deterministic yaw, and hit/kill radii; skips the zombie/guard/wildlife/dog/team/siege simulation block when `actors.hit_pause.is_paused()` without calling `Zombies::update_full` with `dt = 0.0`.
  - `rotland/src/blood_marks.rs`: removed all five `#[allow(dead_code)]` attributes, added `fill_splat_instances` (skipping `scale <= 0.01`), and added unit test `wire_hit_feel_blood_splat_conversion`.
  - `rotland/src/app/render_frame.rs`: freezes player body `anim_dt` when `hit_paused` in both saddle-ride and on-foot branches; fills `render.blood_scratch` via `fill_splat_instances` and pushes `render.blood_splat.build_batch` into `main` (not `shadow`).
  - `rotland/src/app/stats.rs`: records `"bloodMarks"` and `"hitPaused"` in `get_stats`.
- Shared lines / lead note:
  - `rotland/src/app/state.rs` still has the 6 temporary `#[allow(dead_code)] // wired in R55-06` attributes (lines 122, 124, 126, 215, 217, 219). Removing them in this branch fails `tools/gate_checks.py` `scope` because `gate_checks.py` reads `Files:` from the merge-base (`main`), which does not list `rotland/src/app/state.rs`. Clippy passes with 0 warnings as-is; the lead can safely remove those 6 allow lines on `main` after merge.
- How to see it:
  - `ROTLAND_REPO=$PWD target/debug/rotland --save-dir=/tmp/r55-saves --hit-feel=fight --shot-frame=4 --shot=/tmp/r55-06-fight.png --stats=/tmp/r55-06-fight.json`
  - Verified in `/tmp/r55-06-fight.png` and `/tmp/r55-06-fight.json` (`hitPaused: true`, `bloodMarks: 2`, white flash on struck zombie, dark-red 10-lobe splat on ground, bat swing frozen on impact, green grass intact).
- Open questions / notes:
  - None. Note that `--hit-feel=fight` spawns the fight inside the starting camp (`playerPosition` 96, 0.78, -32), so camp guards also fire at the spawned zombies (`guardShots: 2`).

## Gate report
- date: 2026-12-03
- base: main
- files changed (9): rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_sim.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/blood_marks.rs, tasks/R55-06-wire-hit-feel.md
- tests passed: 2433
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
