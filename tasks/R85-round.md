# R85 round: springs, marks, sparks

Plan: `docs/PLAN_2.0.md` (R85 row). Lead: one Haiku worker (main checkout, no worktree, no commit).
Rules: `AGENTS.md`. Sounds stay removed.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, data/springs.json, data/impact_marks.json, data/particles.json, data/scenes/shoot_marks.json, docs/CODEMAP.md, docs/DECISIONS.md, tasks/R85-round.md, tools/README_TOOLS.md, tests/golden/, game/src/lib.rs, game/tests/all/main.rs, game/tests/all/gun_feel.rs, game_core/src/lib.rs, game_core/src/springs/, game_core/src/marks/, game_core/src/particles/, game_player/src/lib.rs, game_player/src/gun_feel.rs, game_player/src/gun_spring.rs, game_world/src/guns_fire.rs, engine/src/render/mod.rs, engine/src/render/particles.rs, engine/src/render/particles.wgsl, rotland/src/particle_fx/, rotland/src/bullet_holes/, rotland/src/bullet_holes.rs, rotland/src/shooting/, rotland/src/play/shoot.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/campfire.rs, rotland/src/app/state.rs, rotland/src/app/stats.rs, rotland/src/app/startup.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/zombies/types.rs, rotland/src/zombies/rendering.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/shove.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/step.rs, rotland/src/gun_feel_view.rs, rotland/src/app/render_frame/graphics.rs, rotland/src/scene/setup.rs, rotland/src/main.rs

Test: springs

## Goal
1. Springs (S9): `game_core/src/springs/` (pure, critically damped and under-damped). Used for gun view kick recovery (`game_player/src/gun_spring.rs`), a visual shove on zombies hit (`rotland/src/zombies/`, near zombies only), numbers in `data/springs.json`.
2. Bullet holes (`game_core/src/marks/`, `rotland/src/bullet_holes/`): short-lived holes where shots hit walls and ground; pooled ring buffer, cap and lifetime in `data/impact_marks.json`.
3. Particles (`game_core/src/particles/` pure pool and emitters, `engine/src/render/particles.*` instanced billboards, `rotland/src/particle_fx/` hooks): muzzle sparks and smoke, impact sparks and dust (ground vs wall), campfire flames and smoke. Budgets per graphics preset in `data/particles.json`. Deterministic (hash RNG from a counter, game time step).
4. Scene `data/scenes/shoot_marks.json` (`setup.shoot_marks`: autofire pistol at a boarded window with one zombie) for pictures.

## Worker notes

## Gate report
- date: 2026-12-06
- base: main
- files changed (59): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/impact_marks.json, data/particles.json, data/scenes/shoot_marks.json, data/springs.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/render/mod.rs, engine/src/render/particles.rs, engine/src/render/particles.wgsl, game_core/src/lib.rs, game_core/src/marks/config.rs, game_core/src/marks/holes.rs, game_core/src/marks/mod.rs, game_core/src/marks/ring.rs, game_core/src/marks/tests.rs, game_core/src/particles/config.rs, game_core/src/particles/emit.rs, game_core/src/particles/mod.rs, game_core/src/particles/pool.rs, game_core/src/particles/tests.rs, game_core/src/springs/config.rs, game_core/src/springs/mod.rs, game_core/src/springs/shove.rs, game_core/src/springs/tests.rs, game_player/src/gun_feel.rs, game_player/src/gun_spring.rs, game_player/src/lib.rs, game/src/lib.rs, game/tests/all/gun_feel.rs, game_world/src/guns_fire.rs, model, rotland/src/app/frame_world/gun.rs, rotland/src/app/render_frame/graphics.rs, rotland/src/app/render_frame.rs, rotland/src/app/state.rs, rotland/src/app/stats.rs, rotland/src/bullet_holes/mod.rs, rotland/src/bullet_holes/render.rs, rotland/src/gun_feel_view.rs, rotland/src/main.rs, rotland/src/particle_fx/draw.rs, rotland/src/particle_fx/fires.rs, rotland/src/particle_fx/mod.rs, rotland/src/shooting/events.rs, rotland/src/shooting/mod.rs, rotland/src/shooting/update.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/rendering.rs, rotland/src/zombies/shove.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/step.rs, rotland/src/zombies/types.rs, tasks/R85-round.md, tests/golden/camp.png, tests/golden/night_camp.png, tools/README_TOOLS.md
- tests passed: 3122
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
