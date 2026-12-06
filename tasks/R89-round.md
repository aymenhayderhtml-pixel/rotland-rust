# R89 round: fire spread (grass fires, molotovs, wind, rain)

Plan: `docs/PLAN_2.0.md` (R89 row). Lead: one Haiku worker (main checkout, no worktree, no commit).
Rules: `AGENTS.md`. Sounds stay removed. No MSAA, SSAO, naga_oil, Bevy.

Files: rotland/src/r70_checks_tests.rs, rotland/src/app/startup.rs, rotland/src/scene/file.rs, assets/icons/molotov.png, data/sounds.json, data/stances.json, .commandcode/taste/taste.md, .commandcode/taste/taste/, model, tasks/R89-round.md, docs/DECISIONS.md, docs/CODEMAP.md, tools/README_TOOLS.md, tools/gen_codemap.py, data/fire.json, data/items.json, data/weapons.json, data/recipes.json, data/particles.json, data/scenes/fire_spread_field.json, data/scenes/fire_spread_later.json, data/scenes/fire_molotov.json, data/scenes/fire_rain.json, data/scenes/fire_big.json, game_core/src/lib.rs, game_core/src/fire/mod.rs, game_core/src/fire/config.rs, game_core/src/fire/grid.rs, game_core/src/fire/spread.rs, game_core/src/fire/tests.rs, game/src/lib.rs, rotland/src/fire_play/mod.rs, rotland/src/fire_play/sample.rs, rotland/src/particle_fx/mod.rs, rotland/src/particle_fx/flames.rs, rotland/src/app/frame_fire.rs, rotland/src/app/mod.rs, rotland/src/app/frame_wet.rs, rotland/src/app/render_frame.rs, rotland/src/app/stats.rs, rotland/src/app/start_world.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/main.rs, rotland/src/grenade_play.rs, rotland/src/weather_play.rs, rotland/src/scene/setup.rs

Test: fire

## Goal
1. Fire model (S12, pure, `game_core/src/fire/`, numbers in `data/fire.json`): a grid of 2 m cells. Only cells within 60 m of the player change (far fire freezes). Cells burn by fuel (grass, bush, wood burn; bare ground, road, water, stone, snow do not). A burning cell rises to full, burns out to char after its burn time, and spreads to burnable neighbours with a chance that grows with wind (downwind boosted, upwind slowed) and shrinks with wetness. Rain or soaked ground puts fire out. Caps: 150 burning cells, 600 char marks. Same seed, same fire. Camp cells (25 m from the camp centre) never ignite.
2. Sources: a molotov (new item, weapon and craft recipe: water bottle + cloth + fuel can; thrown with the grenade code, bursts into a flame pool on bare ground and lights dry cells in 2.5 m). Frag grenade blasts light dry cells in 4 m. Scenes can start a fire (`setup.fire`).
3. Effects: burning cells hurt zombies (25/s at full flame) and the player (6/s); flames and smoke (smoke drifts with the wind) on the particle system (`fireFlame`, `fireSmoke` presets; at most 40 flame cells); char marks drawn as dark discs (cap 600).
4. Keep: the rest of the game, saves (fire is not saved), golden day pictures, performance.

## Worker notes
- Done: fire model (`game_core/src/fire/`, 56 fire tests), molotov (item, weapon, craft recipe, sound and stance entries, icon), grenade blasts and molotov bursts light dry cells, flames and smoke particles, char marks, zombie and player damage, scene `setup.fire`, counters, five fire scenes.
- Not done: fire lights (R76 point lights per burning cell); burning cars do not ignite neighbours; no molotov model (uses the grenade model); char marks do not regrow; zombies do not flee fire; no loot entry for molotovs (craft only); no wooden props/walls burn (only grass and bushes; towns are bare).
- Grass fire is hard to see in the pictures: the visible fire is mostly the flame at the player's feet and small smoke puffs; the field spread is not clearly readable from the camera.
- Big fire: 150 cells burn at once only in the first seconds (the cap is reached at ignition); grass burns out in about 6 s, so no sustained 150-cell fire was measured.
- Scene runs: a scene `hour` freezes the clock, so the new scene field `run_clock` was added (`rotland/src/scene/file.rs`, `app/startup.rs`).
- Far burning cells (beyond 60 m) burn out and go out in rain, but do not spread.
- Golden: camp, forest, zombie_fight, night_camp pass with 0.000% change; city (0.030%, max step 146) and night (0.044%, max step 187) changed slightly inside their limits; not investigated, no limit changed, no golden updated.
- Stats and FPS: see the round report.

## Gate report
- date: 2026-12-06
- base: main
- files changed (46): assets/icons/molotov.png, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/fire.json, data/items.json, data/particles.json, data/recipes.json, data/scenes/fire_big.json, data/scenes/fire_molotov.json, data/scenes/fire_rain.json, data/scenes/fire_spread_field.json, data/scenes/fire_spread_later.json, data/sounds.json, data/stances.json, data/weapons.json, docs/CODEMAP.md, docs/DECISIONS.md, game_core/src/fire/config.rs, game_core/src/fire/grid.rs, game_core/src/fire/mod.rs, game_core/src/fire/spread.rs, game_core/src/fire/tests.rs, game_core/src/lib.rs, game/src/lib.rs, model, rotland/src/app/frame_fire.rs, rotland/src/app/frame_wet.rs, rotland/src/app/mod.rs, rotland/src/app/render_frame.rs, rotland/src/app/startup.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/fire_play/mod.rs, rotland/src/fire_play/sample.rs, rotland/src/grenade_play.rs, rotland/src/main.rs, rotland/src/particle_fx/flames.rs, rotland/src/particle_fx/mod.rs, rotland/src/r70_checks_tests.rs, rotland/src/scene/file.rs, rotland/src/scene/setup.rs, rotland/src/weather_play.rs, tasks/R89-round.md, tools/README_TOOLS.md
- tests passed: 3203
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
