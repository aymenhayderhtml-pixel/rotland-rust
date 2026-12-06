# R81 round: far zombies (merged R81+R82 kinematic LOD)

Plan: `docs/PLAN_2.0.md` (R81+R82 rows; shrunk after R79 CPU split). Lead: one worker agent (main checkout, no worktree, no commit).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, data/far_zombies.json, data/scenes/siege100.json, docs/CODEMAP.md, docs/DECISIONS.md, docs/PERFORMANCE.md, game/src/lib.rs, game_camp/src/camp_nights/runtime.rs, game_zombie/src/far_lod/, game_zombie/src/flowfield.rs, game_zombie/src/flowfield_scan.rs, game_zombie/src/lib.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/brain_actions.rs, game_zombie/src/zombie/brain_extras.rs, game_zombie/src/zombie/brain_helpers.rs, game_zombie/src/zombie/brain_motion.rs, game_zombie/src/zombie/mod.rs, rotland/src/app/frame_camp_nights.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_siege.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/siege_horde.rs, rotland/src/play/spawn.rs, rotland/src/scene/setup.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/step.rs, rotland/src/zombies/types.rs, tasks/R81-round.md, tools/README_TOOLS.md

Test: far_lod

## Goal
1. Real zombies farther than `enterDistanceM` (35 m, with hysteresis down to `exitDistanceM` 28 m) skip full Rapier `move_and_slide`, ORCA crowd spread, and feeler raycasts.
2. Far zombies move kinematically along the flow field / straight line, snapped to terrain height (when near surface), with a cheap grid obstacle test (`FlowField::is_cell_blocked`), throttled every 2nd-4th tick by distance with accumulated `dt` multiplied.
3. Switching back to near flushes accumulated `dt` and keeps position and animation continuous (no teleport, no animation reset).
4. Add 100-zombie camp siege scene `data/scenes/siege100.json` arriving from 6 sides, benchmark before/after (`crowd100`, `crowd200`, `siege100`, `--set stress`), verify golden pictures and old save loading.

## Worker notes
- Pure logic lives in `game_zombie/src/far_lod/` (`config.rs`, `lod.rs`, `mod.rs`, `tests.rs`), re-exported by `game::far_lod`, with settings in `data/far_zombies.json`.
- `FlowField` (`game_zombie/src/flowfield.rs`, `flowfield_scan.rs`) adds `scan_only` (updates the 128x128 blocked-cell grid around camp/safe zones without Dijkstra) and `is_cell_blocked` (O(1) grid read inside, cached probe outside). `forget_flow()` is wired on base siege geometry changes (`frame_siege.rs`), camp wall breaches (`frame_camp_nights.rs`), and player build/door actions (`frame_input.rs`).
- `ZombieBrain` adds `set_far_kinematic(bool)` (skipping Rapier feeler raycasts and ORCA crowd push while far), and `brain_actions.rs` was split with `brain_helpers.rs` (now 212 lines).
- `rotland/src/zombies/mod.rs` was split into `mod.rs` (241 lines) + `step.rs` (`update_world` taking a fast `world_gen.height(x, z)` terrain sampler), with `is_far` / `far_dt_acc` on `Zombie` and `zombiesFar` in `app/stats.rs`. `debug_views.rs` reads `z.is_far` directly for `--f1-view=lod`.
- `data/scenes/siege100.json` + `rotland/src/app/test_flags/siege_horde.rs` (`setup.siege_count: 100`) + `CampNights::start_siege_with_attackers` spawn 100 night siege attackers across 6 sides (45-95 m) marching toward camp walls.
- Verified: `tools/golden_check.sh` passed twice (6/6 pictures, 0.000-0.044% pixel diff, ground green intact), old save (`slot1.json` copy in `/tmp/r81-old-save-test`) loaded cleanly, `/tmp/r81/sheet.jpg` inspected (`siege100` + `near_far_switch` with `--f1-view=lod`), `crowd100`/`crowd200`/`siege100`/`stress` benchmarked in `docs/PERFORMANCE.md`.
- Note: `crowd200` spawns all 200 zombies in a 15-40 m ring around camp, so ~65% stay inside the 28-35 m near band; even so, `zombie moves` dropped from 13.14 ms to 10.64 ms (34.3 FPS vs 30.5 before, and 23.1 in R79), and `siege100` runs at 47.0 avg FPS. VAT is NOT needed (`zombie anim` is 0.04-0.09 ms, `render submit` is 1.27-1.68 ms).

## Gate report
- date: 2026-12-06
- base: main
- files changed (43): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/far_zombies.json, data/scenes/siege100.json, docs/CODEMAP.md, docs/DECISIONS.md, docs/PERFORMANCE.md, game_camp/src/camp_nights/runtime.rs, game/src/lib.rs, game_zombie/src/far_lod/config.rs, game_zombie/src/far_lod/lod.rs, game_zombie/src/far_lod/mod.rs, game_zombie/src/far_lod/tests.rs, game_zombie/src/flowfield.rs, game_zombie/src/flowfield_scan.rs, game_zombie/src/lib.rs, game_zombie/src/zombie/brain_actions.rs, game_zombie/src/zombie/brain_extras.rs, game_zombie/src/zombie/brain_helpers.rs, game_zombie/src/zombie/brain_motion.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/mod.rs, model, rotland/src/app/frame_camp_nights.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_siege.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/siege_horde.rs, rotland/src/play/spawn.rs, rotland/src/scene/setup.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/step.rs, rotland/src/zombies/types.rs, tasks/R81-round.md, tools/README_TOOLS.md
- tests passed: 3061
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
