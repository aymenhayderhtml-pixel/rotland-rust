# R51-06a: wild herds in the world, drawing, shooting, `herd|coats` poses

Wave 2 (needs Wave 1 + Bake #1; runs in parallel with R51-05). Read first: `tasks/R51-common.md`, `rotland/src/{wildlife,dog_view}.rs`, `rotland/src/app/{frame_sim,render_frame,start_world,stats}.rs`.

Test: horse_world

Files: rotland/src/horse_view.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/wildlife.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/dev_panel/horse_spots.rs, tasks/R51-06a-horse-world.md, rotland/src/horse_view/blocked.rs, rotland/src/horse_view/clips.rs, rotland/src/horse_view/coats.rs, rotland/src/horse_view/config.rs, rotland/src/horse_view/hit.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tests.rs, rotland/src/dev_panel/mod.rs, rotland/src/horse_view/blend.rs, rotland/src/horse_view/blend_tests.rs, game_world/src/guns_fire.rs, game_world/src/projectiles/sim.rs, rotland/src/shooting/targets.rs, rotland/src/shooting/tests_helpers.rs, game/tests/all/gun_tests.rs, game/tests/all/projectiles_tests.rs

## Goal
Wire wild horse herds into the world: spawn/despawn deterministic plains herds from `world::horse_spots`, draw and animate all 4 coats (`horse_{bay,chestnut,black,dapple}`), throttle far herds, let guns/melee/bows hit wild horses (`hurt`/`die`, NO drops), and populate `--horse=herd` and `--horse=coats` poses. Taming, HUD, follow/stay, and saves come in R51-06b.

## Do
1. `rotland/src/horse_view.rs`:
   - `pub const FIRST_HORSE_ID: u64 = 1 << 33;` (distinct from zombie IDs and `FIRST_ANIMAL_ID = 1 << 32`).
   - `pub struct HorseView`: holds `pub config: game::horses::HorseConfig`, `pub herds: game::horse_herds::HorseHerds`, `pub tamed: Option<game::horses::TamedHorse>` (for 06b), `pub tamed_wild_ids: HashSet<u64>`, looks/clips for `horse_{bay,chestnut,black,dapple}`, per-horse animation clocks `(String, f32)` (copy `dog_view.rs:27,48-95`).
   - `update_herds(...)`: refreshes `herd_spots_near` around player (throttled when player moved < 25 m), calls `herds.sync_spots(&spots, &self.tamed_wild_ids)` and `herds.step_herds(...)`, advances anim clocks (`die`/`rear`/`hurt` hold/play once; loops wrap).
   - `pose(&self, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>>`: poses all visible wild horses (and tamed horse if any).
   - `wild_gun_targets` / `wild_melee_targets` / `hit_wild(&mut self, id, damage, hit_point)`: hits wild horses (`FIRST_HORSE_ID..`), triggers `hurt`/`die` (NO drops, NO butchering). Tamed horses are NOT in `Prey`.
   - `spawn_pose_coats`: deterministic helper for `--horse=coats` (all 4 coats lined up 2.5 m apart facing sideways/3-4 at anchor).
2. `rotland/src/wildlife.rs`, `frame_world/gun.rs`, `frame_actors_combat.rs`: add `pub horses: Option<&'a mut crate::horse_view::HorseView>` to `Prey<'a>` so bullets, bows, and melee hit wild horses (`id >= FIRST_HORSE_ID`).
3. `rotland/src/app/frame_horses.rs` & `frame_sim.rs`: call `step_horses` passing `player_ctrl` (`crouching`, `is_sprinting`, `horizontal_speed()`), `&noises_scratch`, and `world_gen` ground height.
4. `rotland/src/app/render_frame.rs`: append `actors.horses.as_ref().map(|h| h.pose(&mut render.bones))` into `animals` + `shadow` (`:412-436`).
5. `rotland/src/app/start_world.rs`, `stats.rs`, `test_flags/apply.rs`: init `actors.horses` from pack + `HorseConfig::from_repo()`; add `"wildHorses"` / `"horseHerds"` stats; wire `--horse=herd` and `--horse=coats` in `apply.rs`.

## Shared lines (revert before commit; list in Worker notes)
- `rotland/src/main.rs`: `mod horse_view;`
- `rotland/src/app/mod.rs`: `mod frame_horses;`
- `rotland/src/app/state.rs`: `pub horses: Option<crate::horse_view::HorseView>,` on `ActorsState`

## Required checks
- Copy `/home/aymen/Documents/rotland-rust/assets/models.pack`, the dev build (LEAD FIXES 11) under `flock`, take `--horse=herd` and `--horse=coats` shots (`--save-dir=/tmp/r51-saves --shot=...`). Look at both: hooves on ground, all 4 coats distinct.
- `tools/gate.sh --task tasks/R51-06a-horse-world.md` in FOREGROUND -> `GATE: PASS`.

## Do NOT touch
`data/horse.json`, `game_world/`, `world/`, `rotland_ui/`, `tools/blender/`, `assets/`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Follow `R51-common.md` LEAD FIXES 5, 8, 9 and 10. `--horse=herd` and the F1 button go about 25 m from the nearest REAL herd, facing it. Nothing is placed by hand there: the picture proves that real spawning works.
- `blocked` = river or lake water, inside buildings, and other solid places the world can tell you about (say in Worker notes what it doesn't cover).
- `Prey` is built in 3 places: `frame_actors_combat.rs:32` and `:412`, and `frame_world/gun.rs:49`. Update all 3.
- Extra tests: a model without clips is drawn in the rest pose; engine noise scares a herd; horse ids never match zombie or animal ids.
- `state.rs` belongs to the lead, including any constructor or default lines there: list those lines too.

## Worker notes

## Gate report
- date: 2026-12-01
- base: main
- files changed (32): game/tests/all/gun_tests.rs, game/tests/all/projectiles_tests.rs, game_world/src/guns_fire.rs, game_world/src/projectiles/sim.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/mod.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/state.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/dev_panel/mod.rs, rotland/src/horse_view/blend.rs, rotland/src/horse_view/blend_tests.rs, rotland/src/horse_view/blocked.rs, rotland/src/horse_view/clips.rs, rotland/src/horse_view/coats.rs, rotland/src/horse_view/config.rs, rotland/src/horse_view/hit.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tests.rs, rotland/src/main.rs, rotland/src/shooting/targets.rs, rotland/src/shooting/tests_helpers.rs, rotland/src/wildlife.rs, tasks/R51-06a-horse-world.md
- tests passed: 2075
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
- **Headshots fix (lead request).** `GunTarget` has a new field `headshots: bool` (doc in `game_world/src/guns_fire.rs`). `hit_target` in `guns_fire.rs` and in `projectiles/sim.rs` now report the head sphere as a headshot only when `target.headshots` is true. Where a target is hit is unchanged; only the headshot result changes. Damage multiplier, `DamageInfo.headshot` and projectile events all follow from that result.
- **Every `GunTarget` builder (value):** `shooting/targets.rs` (zombies) `true`; `shooting/tests_helpers.rs` (zombie mock) `true`; `game/tests/all/gun_tests.rs` zombie helper `true`; `game/tests/all/projectiles_tests.rs` zombie target `true`; `rotland/src/wildlife.rs` (animals) `false`; `rotland/src/horse_view/hit.rs` (horses) `false`. No `Default` on `GunTarget`.
- **Headshot result consumers (checked):** `guns_fire::resolve_one` (multiplier + `DamageInfo.headshot`); `projectiles/sim.rs` step (multiplier + `HitZombie.headshot`); `frame_actors_combat.rs` (passes `headshot` into `DamageInfo`, reaches only zombies, since horses ignore it in `hit_wild`); `zombies/combat_glue.rs` -> `frame_camp.rs` `record_kill` (zombie kill stats and the profile headshot count); `game_core` `combat_xp_for_kill` has no caller outside tests. No sound or hit-marker code reads the headshot result. Horses never reach those paths: `Prey::hit_any` sends horses to `hit_wild`, which takes only the amount.
- **Tests (before the fix, same code path, flag added but unused):** `game gun_tests::horse_world_gun_horse_spheres_do_normal_damage_not_headshot`: FAILED, left 60.0 right 30.0 (doubled). `gun_tests::horse_world_gun_one_ray_through_all_spheres_hits_once`: FAILED, 60.0 vs 30.0. `rotland horse_view::tests::horse_world_real_horse_targets_do_normal_damage_not_headshot`: FAILED, 60.0 vs 30.0. `projectiles_tests::horse_world_projectile_horse_spheres_are_never_headshots`: FAILED, `Zombie { id: 9, headshot: true }` at the head sphere. Zombie test `gun_tests::horse_world_gun_zombie_head_sphere_still_headshot`: passed before and after (60 = 30 x 2.0). After the fix all five pass.
- **Multi-hit check (point 4):** one ray goes through `resolve_hits` once and gets only its nearest sphere, so one horse takes one hit per ray; shotgun pellets are separate rays and each do damage, as with zombies. One projectile step gets one `raycast_projectile` result. Melee gives one circle per horse (`horse_melee_target`). Grenades, teammates and turrets don't read `gun_targets`/`GunTarget` (only `shooting/update.rs`, `play/shoot.rs`, `frame_actors_combat.rs` and `frame_world/gun.rs` do). Test added for one ray through all four spheres (one hit, one damage) and for one projectile through the body. No code change needed for point 4.
- **Checks:** full gate with the shared lines in: clippy PASS, test PASS (2075 passed), scope FAIL only for the shared files and the files not yet in main's copy of `Files:`. Shared lines then reverted (below).

