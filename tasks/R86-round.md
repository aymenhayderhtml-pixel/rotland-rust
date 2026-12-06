# R86 round: ragdolls, blends, bullet holes

Plan: `docs/PLAN_2.0.md` (R86 row). Lead: one Haiku worker (main checkout, no worktree, no commit).
Rules: `AGENTS.md`. Sounds stay removed.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, data/ragdoll.json, data/impact_marks.json, data/scenes/ragdoll_fall.json, data/scenes/ragdoll_tumble.json, data/scenes/ragdoll_settled.json, docs/CODEMAP.md, docs/DECISIONS.md, tasks/R86-round.md, tools/README_TOOLS.md, tests/golden/zombie_fight.png, engine/src/anim.rs, game/src/lib.rs, game_core/src/lib.rs, game_core/src/ragdoll/, physics/src/lib.rs, physics/src/ragdoll.rs, physics/src/ragdoll_tests.rs, rotland/src/zombies/, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/graphics.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/bullet_holes/mod.rs

Test: ragdoll

## Goal
1. Active ragdolls (S10): a zombie killed near the player (`data/ragdoll.json` `nearDistanceM`) gets a small rapier body: capsules for pelvis, torso, head, arms and legs, built from the rig's bones (`game_core/src/ragdoll/layout.rs`). Joints are spherical with swing limits. The kill knockback pushes the pelvis (strong hits push harder). Live bodies are capped per graphics preset (`ragdollCapByPreset`: Low 0 = cheap death). The oldest live body becomes a plain corpse when the cap is exceeded. A body freezes into a corpse when it rests (or after `maxRagdollSeconds`). Corpses stay `corpseSeconds` and sink in the last `sinkSeconds`; the oldest corpses go over `corpseCap`.
2. Pure rules in `game_core/src/ragdoll/` (config, layout, bone mapping, pool, settle, sink); physics in `physics/src/ragdoll.rs`; game wiring in `rotland/src/zombies/ragdoll*.rs`.
3. Bullet hole discs are a little larger (`data/impact_marks.json`).

## Worker notes
- Built: ragdolls (game_core/src/ragdoll, physics/src/ragdoll.rs, rotland/src/zombies/ragdoll*.rs), bullet-hole discs 0.08 m and cleared on a new world, stats keys `ragdollsLive` and `corpses`.
- Not done: player hit shove (no hit hook in the damage path; left for a later round); footstep dust (reverted: it changed the non-zombie golden `city` picture, and only zombie pictures may change this round); scorch marks and explosion dust; zombie footstep dust.
- Animation blends (leftover a): already in place (`game::zombie::anim_fade`, per-clip fade seconds in data); not changed.
- Ragdoll world has no walls or props: a body is stopped by the terrain mesh only (sampled with `ground_height`, so buildings under the raycast become ground).
- Pre-existing golden drift at HEAD 42ca5e04 (not caused by R86): `city` and `night` pictures differ from `tests/golden` by 0.03% and 0.04% (minimap and bounty icons). Both pass the limits; `tests/golden/city.png` and `night.png` were NOT updated.
- Golden `zombie_fight.png` updated (planned: bodies lie on the ground instead of the cheap death pose).
- Physics determinism: two runs of `ragdoll_settled` give identical pictures.
- Old save: a copy of the owner's pre-R85 `slot1.json` loads (`--save-dir=<copy>/saves --load=1`), no warnings.

## Gate report
- date: 2026-12-06
- base: main
- files changed (38): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/impact_marks.json, data/ragdoll.json, data/scenes/ragdoll_fall.json, data/scenes/ragdoll_settled.json, data/scenes/ragdoll_tumble.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/anim.rs, game_core/src/lib.rs, game_core/src/ragdoll/bones.rs, game_core/src/ragdoll/config.rs, game_core/src/ragdoll/layout.rs, game_core/src/ragdoll/mod.rs, game_core/src/ragdoll/pool.rs, game_core/src/ragdoll/tests.rs, game/src/lib.rs, model, physics/src/lib.rs, physics/src/ragdoll.rs, physics/src/ragdoll_tests.rs, rotland/src/app/render_frame/graphics.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/bullet_holes/mod.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/ragdoll.rs, rotland/src/zombies/ragdoll_state.rs, rotland/src/zombies/rendering.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/step.rs, rotland/src/zombies/types.rs, tasks/R86-round.md, tests/golden/zombie_fight.png, tools/README_TOOLS.md
- tests passed: 3140
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
