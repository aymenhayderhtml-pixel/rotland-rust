# R74 round: colour look + glow + smooth edges

Plan: `docs/PLAN_2.0.md` (R74 row). Lead: one agent (main checkout, no worktree, no helper branches).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, LICENSES.txt, data/graphics_presets.json, data/post_look.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/blit.rs, engine/src/lib.rs, engine/src/render/bloom.rs, engine/src/render/bloom.wgsl, engine/src/render/curves.rs, engine/src/render/fullscreen.rs, engine/src/render/fxaa.rs, engine/src/render/fxaa.wgsl, engine/src/render/mod.rs, engine/src/render/post.rs, engine/src/render/post.wgsl, engine/src/target.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/graphics.rs, rotland/src/app/render_frame/post.rs, rotland/src/app/state.rs, rotland_ui/src/graphics_presets.rs, rotland_ui/src/lib.rs, rotland_ui/src/menus/menus_draw/menus_draw_settings.rs, rotland_ui/src/menus/menus_tests.rs, rotland_ui/src/post_look.rs, rotland_ui/src/settings.rs, tasks/R74-round.md, tools/README_TOOLS.md, tests/golden/camp.png, tests/golden/city.png, tests/golden/forest.png, tests/golden/night.png, tests/golden/zombie_fight.png

Test: curves

## Goal
1. Three tone curves next to today's filmic: AgX (maths only), ACES fitted, filmic. The curve and exposures are in `data/post_look.json`. Chosen: AgX (see `docs/DECISIONS.md`).
2. Glow (bloom) at a quarter of the frame size: bright cut and strength in `data/post_look.json`; off on the Low graphics preset (`glow` in `data/graphics_presets.json`).
3. Smooth edges: a small edge filter written for this game (not the FXAA code), on/off in the Video tab ("Smooth edges"), saved in settings. Old settings files load with it on.
4. Post order: 3D + sky/water/weather (HDR) -> glow -> curve + night vision -> (edge filter) -> egui -> window.
5. Golden pictures updated once for the planned look change (after the green-ground check passed). Limits in `data/golden_check.json` unchanged.

## Checks done (see Worker notes for numbers)
- Before pictures (before any code change, release build of HEAD 90ecf5a6): 5 golden scenes, lake, river, lake with rain, camp with rain. Kept in /tmp/r74/before.
- Three-curve sheet and before/after sheet: /tmp/r74/curves.jpg, /tmp/r74/sheet.jpg.

## Worker notes
- AgX constants are the published AgX approximation (inset matrix, log2 range, 6th-order sigmoid); the outset matrix is the computed inverse. ACES uses Stephen Hill's fitted matrices and RRT+ODT fit. Both are written here from the formulas; no code is copied.
- The FXAA name belongs to NVIDIA/Timothy Lottes code under a licence that is not on the allowed list, so the edge filter here is our own short version.
- The night-vision and water/rain blend order is unchanged from R73 (blend before the curve).
- Post look data is read once per run (no live reload with F6); the post shader is still reloaded by F6, but the glow and edge shaders are not.
- Not done here: a horizon light band with a gap in the rain picture (also in the before picture); cause not found.

## Gate report
- date: 2026-12-05
- base: main
- files changed (37): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/graphics_presets.json, data/post_look.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/blit.rs, engine/src/lib.rs, engine/src/render/bloom.rs, engine/src/render/bloom.wgsl, engine/src/render/curves.rs, engine/src/render/fullscreen.rs, engine/src/render/fxaa.rs, engine/src/render/fxaa.wgsl, engine/src/render/mod.rs, engine/src/render/post.rs, engine/src/render/post.wgsl, engine/src/target.rs, LICENSES.txt, model, rotland/src/app/render_frame/graphics.rs, rotland/src/app/render_frame/post.rs, rotland/src/app/render_frame.rs, rotland/src/app/state.rs, rotland_ui/src/graphics_presets.rs, rotland_ui/src/lib.rs, rotland_ui/src/menus/menus_draw/menus_draw_settings.rs, rotland_ui/src/menus/menus_tests.rs, rotland_ui/src/post_look.rs, rotland_ui/src/settings.rs, tasks/R74-round.md, tests/golden/camp.png, tests/golden/city.png, tests/golden/forest.png, tests/golden/night.png, tests/golden/zombie_fight.png, tools/README_TOOLS.md
- tests passed: 2961
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
