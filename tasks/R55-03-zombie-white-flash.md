# R55-03: zombie white flash on player hits + blood event hook

Wave 1. Read first: `tasks/R55-common.md` (section B), `engine/src/render/skinned.rs`, `engine/src/render/lit.wgsl` (lines 145-282), `rotland/src/shooting/update.rs` (lines 145-175), `rotland/src/zombies/types.rs` (lines 43-83), `rotland/src/zombies/spawning.rs` (lines 193-224), `rotland/src/zombies/mod.rs` (lines 26-125, 340-369), `rotland/src/zombies/combat_glue.rs`, `rotland/src/zombies/rendering.rs`.

Test: zombie_flash

Files: engine/src/render/skinned.rs, engine/src/render/lit.wgsl, rotland/src/shooting/update.rs, rotland/src/zombies/types.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/rendering.rs, tasks/R55-03-zombie-white-flash.md

## Goal
Any player hit on a zombie (melee, guns, bows/spears, grenades) flashes that zombie pure white briefly (`flashDurationSec`), without affecting other characters/props or changing non-player hits. Also record `(position, died_now)` blood events on `Zombies::hit` for Wave 2.

## Do
1. `engine/src/render/skinned.rs`:
   - Keep `SkinInstance` 80 bytes (`_pad: [u32; 3]`). `_pad[0]` stays `lod_fade`. Use `_pad[1]` for `hit_flash: f32` (existing `new` and `with_fade` already set `_pad[1] = 0`).
   - Add `pub fn with_hit_flash(mut self, amount: f32) -> Self` (writes `amount.clamp(0.0, 1.0).to_bits()` to `_pad[1]`) and `pub fn hit_flash(&self) -> f32` (`f32::from_bits(self._pad[1])`).
   - Update `SkinInstance::ATTRS`: `[wgpu::VertexAttribute; 7]` adding `10 => Float32` after `9 => Float32`.
   - Add unit test in `skinned.rs` (`zombie_flash_skin_instance_hit_flash`) verifying `size_of::<SkinInstance>() == 80`, `new` has `hit_flash() == 0.0`, `with_hit_flash(0.75)` preserves `fade()` and reads back `0.75`.
2. `engine/src/render/lit.wgsl`:
   - Add `@location(7) @interpolate(flat) hit_flash: f32,` to `VsOut`.
   - Set `o.hit_flash = 0.0;` in `mesh_vs`.
   - Add `@location(10) hit_flash: f32,` to `SkinIn` and `o.hit_flash = v.hit_flash;` in `skinned_vs`.
   - In `shade_fragment`, right after `color = mix(color, scene.fog_color.rgb, fog);` (before `filmic`), add:
     `color = mix(color, vec3(1.0), clamp(i.hit_flash, 0.0, 1.0));`
3. `rotland/src/shooting/update.rs`:
   - In the `for hit in hits` loop (around line 157), set `damage.source = Some(1);` (matching `PLAYER_ID = 1` in `combat.rs`, `frame_actors_combat.rs`, `grenade_play.rs`) before `targets.hit(target_id, damage, knockback)`.
4. `rotland/src/zombies/types.rs` & `spawning.rs`:
   - Add `pub hit_flash_timer: f32` to `Zombie` (init `0.0` in `spawning.rs`).
5. `rotland/src/zombies/mod.rs`:
   - Add `pub hit_flash_duration: f32` and `pub blood_events: Vec<(Vec3, bool)>` to `Zombies`.
   - Load `flashDurationSec` from `paths::repo_path("data/hit_feel.json")` if readable (small local `#[derive(Deserialize)]` struct, fallback `0.12` `// new: DECISIONS 2026-12-03`).
   - Add `pub fn take_blood_events(&mut self) -> Vec<(Vec3, bool)> { std::mem::take(&mut self.blood_events) }`.
   - In `update_full`, decrement `z.hit_flash_timer = (z.hit_flash_timer - dt).max(0.0);` for every zombie (including dying ones).
6. `rotland/src/zombies/combat_glue.rs`:
   - In `Zombies::hit`, inside `if result.dealt > 0.0`:
     - If `damage.source == Some(1)`, set `z.hit_flash_timer = self.hit_flash_duration;`.
     - Push `(z.position, result.died_now)` to `self.blood_events`.
   - Add `#[cfg(test)] mod tests` (or test pure flash helper) testing `zombie_flash_level` (0 -> 0.0, half -> 0.5, full -> 1.0, zero duration -> 0.0) and that `damage.source == Some(1)` vs `None` behaves as specified.
7. `rotland/src/zombies/rendering.rs`:
   - In `Zombies::pose`, compute `let flash = if self.hit_flash_duration > 0.0 { (z.hit_flash_timer / self.hit_flash_duration).clamp(0.0, 1.0) } else { 0.0 };` and push `SkinInstance::new(model, base as u32).with_hit_flash(flash)`.

## Do not
- Do not touch `lit.rs` or `pipelines.rs` unless strictly needed (`SkinInstance::LAYOUT` reads `Self::ATTRS` automatically).
- Do not add sounds or touch `frame_*.rs`.

## Worker notes
- **Files changed:**
  - `engine/src/render/skinned.rs`: Added `SkinInstance::with_hit_flash` / `hit_flash` using `_pad[1]`, extended `SkinInstance::ATTRS` to 7 attributes (`10 => Float32`), and added `zombie_flash_skin_instance_hit_flash` test.
  - `engine/src/render/lit.wgsl`: Added `@location(7) @interpolate(flat) hit_flash: f32` to `VsOut` (`0.0` in `mesh_vs`, `v.hit_flash` from `@location(10)` in `SkinIn`/`skinned_vs`), and mixed toward `vec3(1.0)` in `shade_fragment` right after fog and before `filmic`.
  - `rotland/src/shooting/update.rs`: Set `damage.source = Some(1)` on gun hits before `targets.hit(...)` and added `zombie_flash_shooting_sets_player_source` test.
  - `rotland/src/zombies/types.rs`, `spawning.rs`: Added `hit_flash_timer: f32` to `Zombie`, initialized to `0.0`.
  - `rotland/src/zombies/mod.rs`: Added `hit_flash_duration: f32` (loaded from `data/hit_feel.json` `flashDurationSec`, fallback `0.12`), `blood_events: Vec<(Vec3, bool)>`, `take_blood_events()`, and `tick_hit_flash()` called in `update_full` for all zombies including dying ones.
  - `rotland/src/zombies/combat_glue.rs`: In `Zombies::hit` when `result.dealt > 0.0`, sets `z.hit_flash_timer = self.hit_flash_duration` if `damage.source == Some(1)` and pushes `(z.position, result.died_now)` to `self.blood_events`. Added `zombie_flash_level` helper and unit tests (`zombie_flash_level_values`, `zombie_flash_player_source_flashes_and_records_blood`, `zombie_flash_timer_ticks_down_even_when_dying`).
  - `rotland/src/zombies/rendering.rs`: In `Zombies::pose`, computes flash via `zombie_flash_level` and sets `.with_hit_flash(flash)` on each zombie's `SkinInstance`.
- **Shared lines:** None (no shared files needed edits).
- **Wiring notes for Wave 2 (R55-05 / lead):** Call `zombies.take_blood_events()` once per frame after combat/zombie updates to drain `(Vec3, bool)` `(position, died_now)` blood events. Once `data/hit_feel.json` is merged, `Zombies::new` reads `flashDurationSec` automatically.
- **How to test:** `tools/gate.sh --task tasks/R55-03-zombie-white-flash.md` (5 new `zombie_flash*` tests + full suite).
- **Known issues:** None.

## Gate report
- date: 2026-12-03
- base: main
- files changed (9): engine/src/render/lit.wgsl, engine/src/render/skinned.rs, rotland/src/shooting/update.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/rendering.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/types.rs, tasks/R55-03-zombie-white-flash.md
- tests passed: 2419
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
