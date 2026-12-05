# R73 round: speed meter + HDR base

Plan: `docs/PLAN_2.0.md` (R73 row). Lead: one worker (Haiku), main checkout (no worktree, no helper branches). Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, model, Cargo.lock, LICENSES.txt, data/free_fly.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/Cargo.toml, engine/src/app.rs, engine/src/gpu.rs, engine/src/gpu_timing.rs, engine/src/lib.rs, engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/mod.rs, engine/src/render/pipelines.rs, engine/src/render/post.rs, engine/src/render/post.wgsl, engine/src/render/sky.wgsl, engine/src/render/water.rs, engine/src/render/water.wgsl, engine/src/render/weather.rs, engine/src/render/weather.wgsl, engine/src/target.rs, rotland/src/app/bug_snapshot_glue.rs, rotland/src/app/free_fly_glue.rs, rotland/src/app/mod.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/post.rs, rotland/src/app/startup.rs, rotland/src/app/state.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/free_fly.rs, rotland/src/hot_reload.rs, rotland/src/light.rs, rotland/src/main.rs, rotland/src/scene/mod.rs, rotland/src/scene/setup.rs, rotland/src/shader_check_tests.rs, rotland/src/sky_play.rs, rotland/src/weather_play.rs, tasks/R73-round.md, tools/README_TOOLS.md, tools/blender/model_sheet.py

Test: filmic

## Goal
1. GPU time per render pass: `wgpu-profiler` 0.28 (matches wgpu 30) and `tracy`, both behind cargo features (`gpu-profiler`, `tracy`), off by default so the play and dist builds have neither.
2. HDR: the 3D passes draw into a linear `Rgba16Float` image. One post pass (`post.wgsl`) applies the filmic curve and night vision. The four shaders (lit, sky, water, weather) output linear colour.
3. `LICENSES.txt` with every new outside code.
4. Free-fly camera in the F1 panel, "Copy camera to scene file" (writes `camera_copy.json` in the save folder; a scene's `setup.camera` fixes the camera).
5. F6: re-checks every `data/*.json` (a broken file keeps its last good copy and is logged) and rebuilds the post shader from disk (a broken shader keeps the old pass).
6. Model sheets show real colours (Workbench texture colour).

## Checks done
- Golden pictures without `--update`: 5 of 5 PASS, changed 0.000%, max step 4 (the limit is 4), twice in a row. Golden run results and numbers are in the report to the lead.
- One golden run of zombie_fight (the first run after a fresh release build) failed with 78% of pixels changed; the next 6 runs of that picture were identical to each other and to the golden. Cause not found.

## Worker notes
- Not done: hot reload covers data (check only, the game reads most data once at start) and the post shader. Lit, sky, water and weather shaders are not reloaded live.
- Translucent blending (water, clouds, rain) now happens before the curve, not after. The golden pictures did not show a difference, but the look over translucent water is not compared by any picture.
- Under night vision the tint now also covers water and rain (it did not before).
- `tools/model_sheets.sh --group props` was stopped (too long for one run); only `weapons` was re-rendered to check it.
- The `.commandcode/` files and `model` were already changed or untracked before R73; not committed.

## Gate report
- date: 2026-12-05
- base: main
- files changed (47): Cargo.lock, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/free_fly.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/Cargo.toml, engine/src/app.rs, engine/src/gpu.rs, engine/src/gpu_timing.rs, engine/src/lib.rs, engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/mod.rs, engine/src/render/pipelines.rs, engine/src/render/post.rs, engine/src/render/post.wgsl, engine/src/render/sky.wgsl, engine/src/render/water.rs, engine/src/render/water.wgsl, engine/src/render/weather.rs, engine/src/render/weather.wgsl, engine/src/target.rs, LICENSES.txt, model, rotland/src/app/bug_snapshot_glue.rs, rotland/src/app/free_fly_glue.rs, rotland/src/app/mod.rs, rotland/src/app/render_frame/post.rs, rotland/src/app/render_frame.rs, rotland/src/app/startup.rs, rotland/src/app/state.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/free_fly.rs, rotland/src/hot_reload.rs, rotland/src/light.rs, rotland/src/main.rs, rotland/src/scene/mod.rs, rotland/src/scene/setup.rs, rotland/src/shader_check_tests.rs, rotland/src/sky_play.rs, rotland/src/weather_play.rs, tasks/R73-round.md, tools/blender/model_sheet.py, tools/README_TOOLS.md
- tests passed: 2942
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
