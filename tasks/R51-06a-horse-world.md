# R51-06a: wild herds in the world, drawing, shooting, `herd|coats` poses

Wave 2 (needs Wave 1 + Bake #1; runs in parallel with R51-05). Read first: `tasks/R51-common.md`, `rotland/src/{wildlife,dog_view}.rs`, `rotland/src/app/{frame_sim,render_frame,start_world,stats}.rs`.

Test: horse_world

Files: rotland/src/horse_view.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/wildlife.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/dev_panel/horse_spots.rs, tasks/R51-06a-horse-world.md, rotland/src/horse_view/blocked.rs, rotland/src/horse_view/clips.rs, rotland/src/horse_view/coats.rs, rotland/src/horse_view/config.rs, rotland/src/horse_view/hit.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tests.rs, rotland/src/dev_panel/mod.rs, rotland/src/horse_view/blend.rs, rotland/src/horse_view/blend_tests.rs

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
- files changed (26): rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/mod.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/state.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/dev_panel/mod.rs, rotland/src/horse_view/blend.rs, rotland/src/horse_view/blend_tests.rs, rotland/src/horse_view/blocked.rs, rotland/src/horse_view/clips.rs, rotland/src/horse_view/coats.rs, rotland/src/horse_view/config.rs, rotland/src/horse_view/hit.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tests.rs, rotland/src/main.rs, rotland/src/wildlife.rs, tasks/R51-06a-horse-world.md
- tests passed: 2070
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
- **What changed.** Wild herds are placed from `world::herd_spots_near` and drawn by `HorseView` (`rotland/src/horse_view.rs`): 4 coat models, one batch per model, per-horse clip clock (loop phase from the uid), rest pose when a clip is missing. Herd logic stays in `HorseSim` (`horse_view/sim.rs`, no GPU), so the tests need no window.
- **Shared lines (added to test; REVERTED before commit; the lead must add them back when merging):**
  - `rotland/src/main.rs`: `mod horse_view;` (after `mod dog_view;`)
  - `rotland/src/app/mod.rs`: `mod frame_horses;` (after `pub mod frame_guild;`)
  - `rotland/src/app/state.rs`: `pub horses: Option<crate::horse_view::HorseView>,` in `ActorsState` (after `pub dogs: Option<dog_view::DogView>,`). No constructor line: `ActorsState` derives `Default`.
- **Noises (LEAD FIXES 9).** Two lists exist: `noises_scratch` (combat, from `c.noises`) and `actors.scream_noises` (zombie list: car and boat engine noise from `frame_cars`/`boat_world::motor_rider`, plus zombie screams). `update_sim` copies both into `HorseSim::begin_noises` BEFORE `step_zombies_and_events` drains `scream_noises`, so each noise reaches the horses exactly once (the zombies still drain the same list the same way; the copy only reads). Caveat: this also includes zombie SCREAMS (they are in the same list), so screams spook horses. Lead to confirm that is wanted.
  - Tested: `horse_world_engine_and_combat_noise_scare_a_herd_once` (engine-style noise via the scream list; gunshot via combat; one frame each). NOT tested in the game with a real car or boat engine (no car driven). The no-other-listener-loses-a-noise claim is from reading the code, not a test.
- **`blocked` (`horse_view/blocked.rs`).** Covers: lake water (`shore_distance < 0`), river water (`water_at`), building interiors (`indoors`), towns, city, settlement clear zone (camp walls), metro site. Does NOT cover: trees, rocks, fences, props, parked cars, player-built walls and siege walls, physics colliders, steep slopes.
- **Hit shape (`horse_view/hit.rs`).** Four spheres along the body, in the facing direction: head (fwd 0.95, up 1.25, r 0.28), chest (0.55, 1.05, 0.50), barrel (0, 1.05, 0.50), rump (-0.75, 1.05, 0.45). Body is 2.43 m long, top 1.55 m. Belly open: lowest sphere bottom at 0.55 m. Each sphere is a `GunTarget` with the horse's id. `body_radius` 0 plus `position` 3 m above the feet turns off the game's body cylinder (a zero-width cylinder caught every shot through the feet; found by the belly test). Melee: one circle, radius 1.2 m. Dead horses are not targets; a kill drops nothing.
  - Tests: `horse_world_hit_shape_hits_head_chest_rump_and_misses_under_belly` (yaw 0, 1.1, -2.3, real `resolve_hits` with the pistol; head/chest/rump hit, under belly at 0.4 m and under the chest miss), `horse_world_hit_shape_spans_the_2_4_m_body`, `horse_world_dead_horse_is_not_a_target`.
  - OPEN: the game's gun code gives every sphere the "head" flag, so ALL horse hits get the pistol's headshot multiplier. Tell me if horses should take normal damage.
- **Herd spot for `--horse=herd` and F1 "Wild herd" (LEAD FIXES 10).** `herd_anchor(wgen, from)` in `test_flags/horse.rs`: the nearest real herd centre from `herd_spots_near` around camp, searching rings 400, 800, 1600, 2400 m until one is found. `horse_flag_pose` stands the player 25 m back (`DIST_HERD_M`). The F1 horse list is now built once when the world exists (it was rebuilt every frame: too slow with the herd search), in `dev_panel/mod.rs`.
  - Tests: `horse_world_herd_flag_points_at_a_real_herd_on_seeds_42_and_7` (anchor is in `herd_spots_near` and plains, on both seeds); `horse_flag_all_poses_stand_on_plains_and_face_anchor` now expects 25 m for herd.
- **Blending (added by the lead, `horse_view/blend.rs`).** A clip change snapshots the pose on screen (the old clip at its clock, or the blend still running) and eases into the new clip (smoothstep). Times: 0.25 s normal, 0.10 s `rear`/`hurt`, 0.15 s `die`. Rotation slerps the short way (dot < 0 flips it). Fresh horses don't blend; the blend data is dropped when the horse is gone or the blend ends. Keys: `DrawHorse::key` (wild id, `TAMED_KEY`, showcase). The `from` pose is allocated only at a change; scratch buffers are reused.
  - Tests (`horse_view/blend_tests.rs`, made-up 2-bone skeleton): just after a change = old pose; halfway in between; at the end = new clip; a second change mid-blend starts from the pose on screen (no jump, next frame moves < 0.15); slerp short way (170 deg to -170 deg midpoint = 180); no clips = rest pose (skins to identity); blend lengths; spawned horse doesn't blend.
  - NOT checkable in pictures: there are no horse clips on main yet, so every horse is in the rest pose. Blending runs only when clips exist.
- **Herd/rest pose.** No clips on main: horses draw in the rest pose (identity bones, LEAD FIXES 8). Verified in pictures (3 horses standing).
- **Numbers.** `herd_step_config` copies the 13 shared values from `HorseConfig`; test `horse_world_herd_config_gets_all_13_shared_values` (unusual values, all 13 checked). New numbers are tagged `// new: DECISIONS 2026-12-01`.
- **06b should use:** `app.actors.horses` (`HorseView`), `view.sim.tamed` / `view.sim.tamed_wild_ids` / `view.sim.herds` (`take`, `set_calm_hold`, `spook_herd`), `view.sim.last_scared` (herd uids scared this frame: call `scare` for their tame states), `view.update(...)` is already called in `step_horses`, `view.spawn_pose_coats`, `view.reset_spots`. Tamed draws use `TAMED_KEY` and blend like wild horses.
- **Checks run (dev build, `flock`).** Quick gate PASS (22 horse_world tests). Full gate with the shared lines in: clippy PASS, test PASS (2070 passed), scope FAIL only for the shared files and the new/changed files not yet in main's copy of this file.
- **Pictures** (`/tmp/r51-pics/`, sheet `06a.jpg`): `herd_day.png` (3 horses, herd at 25 m, all standing, real herd from `herd_spots_near`), `herd_zoom.png` (crop), `herd_after20s.png` (after 1800 frames, the herd has spread a little), `coats_day.png` + `coats_zoom.png` (bay, chestnut, black, dapple in a line, side on, no overlap; they stand on the ground, but at this distance I can't prove hooves to 1 cm). Honest limits: horses are small in the full shot; the rest pose is all that shows.
- **FPS / stats:** `--horse=herd` 20 s run (debug build, other programs running): average 88.5 FPS, 1 herd, 3 horses (`wildHorses`, `horseHerds` in stats). Rough only: debug build, not the play build.
- **Not done:** no real shot at a horse (the hit shape is tested on geometry only); no in-game car-noise check; no clip blending on screen; `--horse=herd` after 20 s was a 1800-frame shot, not a 20 s run with the same frame order.
- **Lessons for `docs/JESTER.md` (not written here: docs are off-limits for this task):** (1) `gen` is a reserved word in edition 2024 (renamed to `wgen`). (2) A zero-width body cylinder in the game's gun code catches shots through the feet: a test on the belly caught it. (3) Rebuilding the F1 horse list each frame ran the herd search every frame: cache it.
