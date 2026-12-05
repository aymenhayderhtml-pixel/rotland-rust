# R77 round: many copies + free props

Plan: `docs/PLAN_2.0.md` (R77 row). Lead: one agent (main checkout, no worktree, no commit by the lead).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, LICENSES.txt, data/lamps.json, data/scatter.json, data/scatter_clutter.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/render/lit.rs, engine/src/render/lit/record.rs, engine/src/render/lit/types.rs, engine/src/render/lit/uniforms.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/torches.rs, rotland/src/lamp_view.rs, tests/golden/camp.png, tests/golden/forest.png, tests/golden/night_camp.png, tests/golden/zombie_fight.png, tools/README_TOOLS.md, tools/blender/props/torch.py, world/src/lamps.rs, world/src/generator_world.rs, world/src/scatter.rs, assets/models/props/torch.glb, assets/models/kenney/kenney_campfire_stones.glb, assets/models/kenney/kenney_flower_redA.glb, assets/models/kenney/kenney_grass_large.glb, assets/models/kenney/kenney_log_large.glb, assets/models/kenney/kenney_mushroom_red.glb, assets/models/kenney/kenney_plant_bushDetailed.glb, assets/models/kenney/kenney_plant_bushLarge.glb, assets/models/kenney/kenney_rock_largeA.glb, assets/models/kenney/kenney_rock_smallB.glb, assets/models/kenney/kenney_stump_round.glb, assets/models/kenney/kenney_tree_default.glb, assets/models/kenney/kenney_tree_fat.glb, assets/models/kenney/kenney_tree_oak.glb, assets/models/kenney/kenney_tree_pineRoundA.glb

Test: torch_bases

## Goal
1. GPU instancing for repeated props: already in place (one draw per model and LOD, `rotland/src/props/library.rs`). Measured, no new draw path. New clutter reuses it.
2. Denser forest clutter in `data/scatter.json` (grass, bush, fern counts up; Kenney models added). Plains and city unchanged.
3. First CC0 pack: Kenney Nature Kit 2.1 (CC0 1.0, licence read in the download). 14 `.glb` files in `assets/models/kenney/`, prefix `kenney_`. Entry in `LICENSES.txt`.
4. Torch model (`tools/blender/props/torch.py`, 98 tris) placed beside each lit camp fire; a `torch` light with flicker, night only. Numbers in `data/lamps.json` (`torch`, `offsets_m`).
5. `engine/src/render/lit.rs` split into `lit/types.rs`, `lit/uniforms.rs`, `lit/record.rs` (no behaviour change).
6. Golden pictures updated (camp, forest, zombie_fight, night_camp: planned change). Limits unchanged.

## Worker notes (lead)
- Draw calls (release, 1080p, 10 s, no picture): forest 75-76 before, 85 after (9 more models: the Kenney types); city 64-68, unchanged. Placed models: forest 7140 -> 8661.
- NOT done: per-preset density (Low not denser). Scatter is one data set for all presets; needs a world-generation switch.
- NOT done: city clutter (city.json has no scatter density; left unchanged).
- Kenney models have no palette: they use their own material colours (teal/brown), visibly different from the palette look. Used sparingly in the forest.
- Kenney models are not named by the forest rules: `kenney_grass_large` does not match `is_ground`, so it gets the prop visibility range (120 m) instead of the grass range.
- Golden flake: one city run gave 66% changed, the next run and the next check gave 0%. Not reproduced after that.
- Blender skill (`.claude/skills/blender-art/SKILL.md`) says "no asset packs"; the round brief allowed this one CC0 pack.

## Gate report
- date: 2026-12-05
- base: main
- files changed (40): assets/models/kenney/kenney_campfire_stones.glb, assets/models/kenney/kenney_flower_redA.glb, assets/models/kenney/kenney_grass_large.glb, assets/models/kenney/kenney_log_large.glb, assets/models/kenney/kenney_mushroom_red.glb, assets/models/kenney/kenney_plant_bushDetailed.glb, assets/models/kenney/kenney_plant_bushLarge.glb, assets/models/kenney/kenney_rock_largeA.glb, assets/models/kenney/kenney_rock_smallB.glb, assets/models/kenney/kenney_stump_round.glb, assets/models/kenney/kenney_tree_default.glb, assets/models/kenney/kenney_tree_fat.glb, assets/models/kenney/kenney_tree_oak.glb, assets/models/kenney/kenney_tree_pineRoundA.glb, assets/models/props/torch.glb, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/lamps.json, data/scatter_clutter.json, docs/CODEMAP.md, docs/DECISIONS.md, engine/src/render/lit/record.rs, engine/src/render/lit.rs, engine/src/render/lit/types.rs, engine/src/render/lit/uniforms.rs, LICENSES.txt, model, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/torches.rs, rotland/src/lamp_view.rs, tasks/R77-round.md, tests/golden/camp.png, tests/golden/forest.png, tests/golden/night_camp.png, tests/golden/zombie_fight.png, tools/blender/props/torch.py, tools/README_TOOLS.md, world/src/generator_world.rs, world/src/lamps.rs, world/src/scatter.rs
- tests passed: 2996
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
