# R80 round: wandering mega-herds (S4)

Plan: `docs/PLAN_2.0.md` (R80 row). Lead: one worker agent (main checkout, no worktree, no commit).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, Cargo.toml, Cargo.lock, LICENSES.txt, data/mega_herds.json, data/scenes/mega_herd.json, game_zombie/Cargo.toml, game_zombie/src/lib.rs, game_zombie/src/wandering_herds/, game/src/lib.rs, rotland_ui/src/hud/draw.rs, rotland_ui/src/hud/state.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/view.rs, rotland/src/main.rs, rotland/src/play.rs, rotland/src/mega_herd_play.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/minimap.rs, rotland/src/app/minimap_draw.rs, rotland/src/app/render_frame.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/from_scene_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/scene/setup.rs, rotland/src/zombies/debug_views.rs, docs/DECISIONS.md, docs/CODEMAP.md, tools/README_TOOLS.md, tasks/R80-round.md

Test: wandering_herds

## Goal
1. Far wandering mega-herds (S4) as cheap group data (`position`, `size`, `heading`, `route`, `speed`) walking map routes between towns via `pathfinding` (`Apache-2.0/MIT`, no Bevy, listed in `LICENSES.txt`).
2. Real zombies spawn in when the player is within `activeRadiusM` and merge back into group data past `despawnRadiusM` (hysteresis so no popping), counting against existing zombie caps.
3. Noise (shots, cars, boats, screams, R79 noise heat map) lures nearby herds toward the sound.
4. Rare, a few per world, tuned in `data/mega_herds.json` (counts, sizes 30-100, speeds, spawn rules, min distance from camp and player start). Herds never walk into the camp's safe zone by themselves.
5. Clear HUD and map warning when a herd is near (text in `data/mega_herds.json`).
6. Saved and loaded in `systems.extra["mega_herds"]` (old saves without it still load with defaults). Coarse throttled steps while far; deterministic under `--fixed-dt` with a seed.
7. Scene file `data/scenes/mega_herd.json` showing a mega-herd approaching + F1 debug view of herd routes (toggle, off by default).

## Worker notes
- Pure logic lives in `game_zombie/src/wandering_herds/` (`config.rs`, `route.rs`, `state.rs`, `manager.rs`, `mod.rs`, `tests.rs`), re-exported by `game::wandering_herds`.
- Map routes are built from `RoadNetwork` + New Halden highway via `pathfinding::prelude::astar` (`pathfinding` 4.17.0, `Apache-2.0/MIT`, no Bevy, logged in `LICENSES.txt`). Routes and lure targets exclude `camp_center` within `max(minDistFromCampM, safe_zone_half + campSafePaddingM)`.
- Wiring in `rotland/`: `rotland/src/mega_herd_play.rs` (`MegaHerdRuntime`, `MEGA_HERD_ROUTE_BASE = 1_000_000`, `step_frame` called from `app/frame_sim.rs` before `step_zombies_and_events` so gunshots, car/boat noises, screams, and `InfluenceKind::Noise` all lure nearby herds).
- Saves in `systems.extra["mega_herds"]` (`app/save_load.rs`, `app/start_world.rs`). Old saves without `"mega_herds"` load cleanly with default seeded herds.
- HUD + Map warnings: `HudState::mega_herd_warning` (top-center banner), `NotificationKind::Horde` + `hud.on_horde_near`, `MapView::mega_herds` orange double ring on big map, and orange rim/dot on minimap.
- F1 debug view: `DevPanelState::zombie_herd_routes` (off by default) and `--f1-view=herd_routes` draw road graph edges and herd positions/lure status.
- Scene `data/scenes/mega_herd.json` uses `setup.mega_herd: "approaching"` to place the player 42 m ahead of herd 0 on its outer road.
- Known / left: mega-herds do not interact with camp-night siege waves directly (by design, sieges keep their own existing rules). `mega_herd` scene uses `"fixed_dt": 0.0333333` in its scene JSON so the 30 s bench ran with fixed dt stepping (avg 51.9 FPS).

## Gate report
- date: 2026-12-06
- base: main
- files changed (47): Cargo.lock, Cargo.toml, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/mega_herds.json, data/scenes/mega_herd.json, docs/CODEMAP.md, docs/DECISIONS.md, game/src/lib.rs, game_zombie/Cargo.toml, game_zombie/src/lib.rs, game_zombie/src/wandering_herds/config.rs, game_zombie/src/wandering_herds/manager.rs, game_zombie/src/wandering_herds/mod.rs, game_zombie/src/wandering_herds/route.rs, game_zombie/src/wandering_herds/state.rs, game_zombie/src/wandering_herds/tests.rs, LICENSES.txt, model, rotland/src/app/frame_sim.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/minimap_draw.rs, rotland/src/app/minimap.rs, rotland/src/app/render_frame.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/from_scene_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/main.rs, rotland/src/mega_herd_play.rs, rotland/src/play.rs, rotland/src/scene/setup.rs, rotland/src/zombies/debug_views.rs, rotland_ui/src/hud/draw.rs, rotland_ui/src/hud/state.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs, tasks/R80-round.md, tools/README_TOOLS.md
- tests passed: 3053
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
