# R51-06a: wild herds in the world, drawing, shooting, `herd|coats` poses

Wave 2 (needs Wave 1 + Bake #1; runs in parallel with R51-05). Read first: `tasks/R51-common.md`, `rotland/src/{wildlife,dog_view}.rs`, `rotland/src/app/{frame_sim,render_frame,start_world,stats}.rs`.

Test: horse_world

Files: rotland/src/horse_view.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/wildlife.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/dev_panel/horse_spots.rs, tasks/R51-06a-horse-world.md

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
