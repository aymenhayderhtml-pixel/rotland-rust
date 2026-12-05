# R76 round: small lights

Plan: `docs/PLAN_2.0.md` (R76 row). Lead: one agent (main checkout, no worktree, no helper branches, no commit by the lead).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, data/golden_check.json, data/graphics_presets.json, data/lamps.json, data/scene_bench.json, data/scenes/night_camp.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/mod.rs, engine/src/render/pipelines.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/graphics.rs, rotland/src/app/start_world.rs, rotland/src/app/startup.rs, rotland/src/app/state.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/light_radii.rs, rotland/src/dev_panel/mod.rs, rotland/src/lamp_view.rs, rotland/src/light.rs, rotland/src/main.rs, rotland/src/props/library.rs, rotland/src/scene/golden.rs, rotland_ui/src/graphics_presets.rs, tests/golden/night.png, tests/golden/night_camp.png, tools/README_TOOLS.md, world/src/lamps.rs, world/src/lib.rs

Test: lamps

## Goal
1. Up to 32 small point lights (`MAX_LAMPS`) in a read-only storage buffer (binding 3 of the scene group). The lit shader loops over the first `lamp_info.x` of them: same range window and distance falloff as the spots, no cone, no shadows, no clustering.
2. Kinds: campfire (lit fires), street lamp (every `street_lamp` prop, 30% broken by a fixed hash), burning car (car wreck props, 15% burn; a flame model stands on the wreck). Numbers in `data/lamps.json`.
3. Count per graphics preset: `lampCount` 16 Low, 24 Medium, 32 High (`data/graphics_presets.json`).
4. Night only: the day factor fades all small lights and burning flames out, so daytime pictures do not change.
5. Flicker: sum of two sines driven by game time (repeats under `--fixed-dt`).
6. Lights sit on the same placed props as the models (street lamp head = prop base + facing x 1 m + 4.6 m up; campfire = fire base + 0.6 m; burning car = wreck base + 1.2 m).
7. F1 panel tick "Light radii (R76)": rings for the lights in view.
8. Scene `night_camp` (camp at 23:00, `--campfires=16`): golden picture and stress benchmark scene.
9. Unit tests for nearest pick, flicker, falloff, broken share, night strength, uniform sizes.

Not in R76: torches (no torch model yet), point-light shadows, clustered lighting, sounds.

## Checks (lead)
- After pictures: /tmp/r76/after. Sheet: /tmp/r76/sheet.jpg.
- Golden: the 4 day pictures must show 0.000% change; night (hour 23) changed and night_camp added, both looked at and copied.

## Worker notes
- Lead wrote the code (owner asked for one agent this round).
- Torches: not done (no torch model; needs a Blender script first).
- Street lamp head position is a guess from the prop's facing (no lamp glass glow mesh added): check by eye on the sheet.
- Flashlight, headlights and muzzle flash keep the three spot slots as before.

## Gate report
- date: 2026-12-05
- base: main
- files changed (34): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/golden_check.json, data/graphics_presets.json, data/lamps.json, data/scene_bench.json, data/scenes/night_camp.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/mod.rs, engine/src/render/pipelines.rs, model, rotland/src/app/render_frame/graphics.rs, rotland/src/app/render_frame.rs, rotland/src/app/startup.rs, rotland/src/app/start_world.rs, rotland/src/app/state.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/light_radii.rs, rotland/src/dev_panel/mod.rs, rotland/src/lamp_view.rs, rotland/src/light.rs, rotland/src/main.rs, rotland/src/props/library.rs, rotland/src/scene/golden.rs, rotland_ui/src/graphics_presets.rs, tasks/R76-round.md, tests/golden/night_camp.png, tests/golden/night.png, tools/README_TOOLS.md, world/src/lamps.rs, world/src/lib.rs
- tests passed: 2994
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
