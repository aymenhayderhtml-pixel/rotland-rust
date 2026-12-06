# R78 round: horde basics

Plan: `docs/PLAN_2.0.md` (R78 row). Lead: one agent (main checkout, no worktree, no commit by the lead).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, LICENSES.txt, Cargo.lock, game_zombie/Cargo.toml, game_zombie/src/lib.rs, game_zombie/src/crowd.rs, game_zombie/src/zombie/mod.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/brain_motion.rs, game_zombie/src/zombie/defs.rs, game_zombie/src/zombie/smooth.rs, game_zombie/src/zombie/variation.rs, game_zombie/src/director/mod.rs, game_zombie/src/director/config.rs, game_zombie/src/director/pressure.rs, game_zombie/src/director/system.rs, data/zombies.json, data/director.json, data/scenes/horde_chase.json, rotland/src/zombies/mod.rs, rotland/src/zombies/types.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/debug_views.rs, rotland/src/play/spawn.rs, rotland/src/app/frame_world.rs, rotland/src/app/render_frame.rs, rotland/src/app/state.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/light_radii.rs, rotland/src/dev_panel/zombie_views.rs, docs/CODEMAP.md, docs/DECISIONS.md, tools/README_TOOLS.md, tests/golden/zombie_fight.png, tests/golden/forest.png, tests/golden/city.png, game/tests/all/zombie_extras_tests.rs

Test: twelve_zombies

## Goal
1. S2 zombies out of step: each zombie keeps its own animation phase when a looping clip changes (was reset to 0, which put a group back in step); a seeded speed scale (`speedVariationMin/Max`, 0.88..1.12) on walk and chase speed. Pure: `zombie/variation.rs`.
2. S1 director: a 0..1 pressure from kills and noise (faded over `pressure.memorySeconds`), zombies near the player and night. It scales the spawn rate (0.6..1.4) and makes calm periods longer or shorter. Caps, camp safety and siege rules untouched. `director/pressure.rs`, numbers in `data/director.json` `pressure`.
3. Crowd spread with `dodgy_2d` 0.5.5 (MIT OR Apache-2.0; deps glam 0.29 and rand 0.9, no Bevy): near zombies (within `crowdNeighbourRange`, at most `crowdMaxNeighbours`) push sideways so they do not stack. `crowd.rs` (pure), applied in `zombie/brain_motion.rs`. Attacking, staggered and bite-frame zombies are not pushed. Walls still stop the body (`move_and_slide`).
4. S5 smooth steering: speed changes at most `maxAccel` (4 m/s^2), turn at most `maxTurnRate` (6 rad/s). Replaces the exponential blend (8/s). `zombie/smooth.rs`.
5. F1 views (off by default): body circles, flow-field arrows, LOD colours (green near, orange far). `rotland/src/zombies/debug_views.rs`, `rotland/src/dev_panel/zombie_views.rs`.
6. New scene `data/scenes/horde_chase.json` (picture `horde_chase.png`) for the before and after sheet.
7. Golden: zombie_fight and horde20 may change (planned). Other goldens must stay at 0 change.

## Worker notes (lead)
- Before picture: `/tmp/r78/before/horde_chase.png` (zombies in one stacked clump around the player).
- dodgy_2d is used only for the sideways push; neighbours are treated as standing still (their velocity is not in the zombie list).
- Director noise: `noise_events` = combat noises + screams of the previous or current frame (count only, not loudness). Pressure memory is not saved: it starts at 0 after a load.
- F1 zombie views are filled in `render_frame` only while a view is on.

## Gate report
- date: 2026-12-06
- base: main
- files changed (42): Cargo.lock, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/director.json, data/scenes/horde_chase.json, data/zombies.json, docs/CODEMAP.md, docs/DECISIONS.md, game/tests/all/zombie_extras_tests.rs, game_zombie/Cargo.toml, game_zombie/src/crowd.rs, game_zombie/src/director/config.rs, game_zombie/src/director/mod.rs, game_zombie/src/director/pressure.rs, game_zombie/src/director/system.rs, game_zombie/src/lib.rs, game_zombie/src/zombie/brain_motion.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/defs.rs, game_zombie/src/zombie/mod.rs, game_zombie/src/zombie/smooth.rs, game_zombie/src/zombie/variation.rs, LICENSES.txt, model, rotland/src/app/frame_world.rs, rotland/src/app/render_frame.rs, rotland/src/app/state.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/light_radii.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/play/spawn.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/types.rs, tasks/R78-round.md, tests/golden/city.png, tests/golden/forest.png, tests/golden/zombie_fight.png, tools/README_TOOLS.md
- tests passed: 3019
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
