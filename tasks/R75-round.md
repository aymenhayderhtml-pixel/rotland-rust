# R75 round: sharp upscale, stars, wind

Plan: `docs/PLAN_2.0.md` (R75 row). Lead: one agent (main checkout, no worktree, no helper branches, no commit by the lead).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, LICENSES.txt, data/scenes/night_sky.json, data/stars.json, data/upscale.json, data/wind.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/app.rs, engine/src/blit.rs, engine/src/capture.rs, engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/mod.rs, engine/src/render/sky.rs, engine/src/render/sky.wgsl, engine/src/render/skinned.rs, engine/src/render/upscale.rs, engine/src/render/upscale.wgsl, engine/src/target.rs, engine/src/ui.rs, rotland/src/app/render_frame.rs, rotland/src/light.rs, rotland/src/main.rs, rotland/src/props/library.rs, rotland/src/props/model.rs, rotland/src/sky_play.rs, rotland_ui/src/lib.rs, rotland_ui/src/stars.rs, rotland_ui/src/upscale_look.rs, rotland_ui/src/wind.rs, tasks/R75-round.md, tests/golden/camp.png, tests/golden/forest.png, tests/golden/night.png, tests/golden/zombie_fight.png, tools/README_TOOLS.md

Test: wind

## Goal
1. Before pictures first (5 golden scenes, a Low-preset picture, a night-sky picture looking up), kept in /tmp/r75/before.
2. Render scale below 1 (Low 0.6, Medium 0.75) draws the 3D frame small, then two passes (`upscale.wgsl`: Catmull-Rom "EASU-style", sharpen "RCAS-style") write the window-size image. The HUD (egui) is drawn on that image, so it stays sharp. Order: 3D + sky/water/weather -> glow -> AgX curve + night vision -> smooth edges -> upscale -> HUD -> window. Sharpness in `data/upscale.json`. High (scale 1.0) is unchanged.
3. Stars at night in the sky shader: fixed pattern in direction space (no time input), fade in as the sun sinks, hidden by cloud cover (rain counts as cover). Numbers in `data/stars.json`.
4. Wind sway for grass, bushes and leaves (props whose id starts with a prefix in `data/wind.json`): bends in the skinned vertex shader, shadows use the same offset. Trunks, buildings, rocks, ground chunks and characters do not move. Amplitude grows with weather wind. Game time drives it, so fixed-dt runs repeat.
5. Golden pictures updated once for the planned look change (grass sway, stars), after the green-ground check passed. Limits in `data/golden_check.json` unchanged.
6. Unit tests for the pure parts.

## Checks (lead)
- Before pictures: /tmp/r75/before (release build of HEAD 6dd19427).
- After pictures: /tmp/r75/after. Before/after sheet: /tmp/r75/sheet.jpg.
- Golden: 2 of 5 failed on the first run (forest 5.0%, zombie_fight 7.1% changed: grass sway); looked at both pictures, no torn plants, shadows fine; updated with `tools/golden_check.sh --update`; then PASS on three runs.

## Worker notes
- Lead wrote the code (no helpers this round; owner asked for one agent).
- FSR: the code is an own version of the two-pass idea (Catmull-Rom instead of AMD's edge-directed EASU kernel; RCAS-style sharpen with the local min/max limit). Not AMD's code. See LICENSES.txt.
- Stars: the 8-cell star loop is skipped when the star visibility is 0 (day). First benchmark had the loop running by day (siege 79.5 vs R74 88); fixed and measured again.
- Wind: tree leaves that are part of a tree model do not sway (the tree model is one mesh; no per-vertex leaf mask). Only leaf/grass/bush props sway.
- Rain: stars are hidden by the cloud cover value only (the sky does not know the rain kind).
- Screenshots of a scaled frame are now window size (the Low picture is 960x540 instead of 576x324).
- Not checked live in a window: the Low/Medium look on the owner's screen, the star look at a real night in a window, the sway in motion (only still pictures).

## Gate report
- date: 2026-12-05
- base: main
- files changed (39): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/scenes/night_sky.json, data/stars.json, data/upscale.json, data/wind.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/app.rs, engine/src/blit.rs, engine/src/capture.rs, engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/mod.rs, engine/src/render/skinned.rs, engine/src/render/sky.rs, engine/src/render/sky.wgsl, engine/src/render/upscale.rs, engine/src/render/upscale.wgsl, engine/src/target.rs, engine/src/ui.rs, LICENSES.txt, model, rotland/src/app/render_frame.rs, rotland/src/light.rs, rotland/src/main.rs, rotland/src/props/library.rs, rotland/src/props/model.rs, rotland/src/sky_play.rs, rotland_ui/src/lib.rs, rotland_ui/src/stars.rs, rotland_ui/src/upscale_look.rs, rotland_ui/src/wind.rs, tasks/R75-round.md, tests/golden/camp.png, tests/golden/forest.png, tests/golden/night.png, tests/golden/zombie_fight.png, tools/README_TOOLS.md
- tests passed: 2978
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
