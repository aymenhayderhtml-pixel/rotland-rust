# R57-04: visible camp parts per level (floodlights, trader stall, gunsmith parts)

Wave 1. Read first: `tasks/R57-common.md` (facts: "What works today", design 2 and 6, data keys, shared names), `world/src/camp_layout/types.rs` (whole file), `world/src/camp_layout/buildings.rs` (whole file), `world/src/camp_layout/mod.rs`, `world/src/camp_layout/tests.rs` (existing layout tests; add to them), `data/camp_layout.json`, `tools/blender/buildings/camp_tower_metal.py` (spotlight and platform), `tools/blender/buildings/camp_workshop_1.py` (small-building style, budget), `tools/blender/buildings/kit.py` (the helper kit: `Kit`, `solid`, `box`, `empty`), `tools/blender/common.py` (`run_model`, `MODELS_DIR`), `game_camp/src/camp/npc.rs:113-124` (trader stands at local (-8.2, -7.7)), `world/src/camp_layout/tests.rs` `camp_layout_nothing_overlaps` (how overlap is checked).

Test: camp_parts

Files: world/src/camp_layout/types.rs, world/src/camp_layout/buildings.rs, world/src/camp_layout/mod.rs, world/src/camp_layout/tests.rs, data/camp_layout.json, tools/blender/buildings/camp_floodlight.py, tools/blender/buildings/camp_trader_stall.py, tools/blender/buildings/camp_gunsmith_press.py, tools/blender/buildings/camp_gunsmith_rack.py, tools/blender/buildings/camp_gunsmith_canopy.py, tasks/R57-04-camp-parts.md, assets/models/buildings/camp_floodlight.glb, assets/models/buildings/camp_trader_stall.glb, assets/models/buildings/camp_gunsmith_press.glb, assets/models/buildings/camp_gunsmith_rack.glb, assets/models/buildings/camp_gunsmith_canopy.glb

## Goal
Every upgrade level shows its part, as a detailed model placed by the same prop list (so it gets its collider too). Also the tower platform heights move to data for the guard wiring (R57-05).

## Do
1. Blender (one script each, `NAME, CATEGORY, BUDGET`, `build(model)`, `main()` like `camp_workshop_1.py`; run each with `flock /tmp/rotland-blender.lock blender -b --python tools/blender/buildings/<name>.py` and look at each preview under `assets/models/_previews/`):
   - `camp_floodlight.py` (`camp_floodlight`, budget 900): 6 m steel mast, base plate, cross-arm, lamp head with a glass front (bright palette colour, NO light object, NO emitter), cable, a bolt detail on the base. Solid colliders on the base and the mast only (`k.solid`).
   - `camp_trader_stall.py` (`camp_trader_stall`, budget 1800): plank counter, two posts, striped canvas awning (roof panels with a slope), price board, crate and sack props; solid counter and posts.
   - `camp_gunsmith_press.py` (`camp_gunsmith_press`, budget 1000): bench-mounted reloading press (frame, lever arm, die head, tray), solid base.
   - `camp_gunsmith_rack.py` (`camp_gunsmith_rack`, budget 1200): wall rack with 4 rifle shapes on hooks, shelf with boxes, solid frame.
   - `camp_gunsmith_canopy.py` (`camp_gunsmith_canopy`, budget 1500): timber canopy over the bench (4 posts, corrugated roof, a hanging lamp hook), solid posts.
   - Low-poly, many small parts, dirty and worn, never plain boxes (blender-art rules). Use the existing palette names (look at `camp_workshop_1.py` for colours). Keep each under its budget (the script fails when over).
   - Do NOT run `build_buildings.py` (it does not include camp models).
2. `types.rs`: new pub fields on `CampLayoutConfigData` with serde defaults equal to the values below (so the old JSON still loads):
   - `tower_wood_platform_y: f32` = 6.0 (`camp_tower_wood.py` PLATFORM_Z), `tower_metal_platform_y: f32` = 7.0 (`camp_tower_metal.py`).
   - `floodlight_corners: Vec<usize>` = `[0, 2]`.
   - `trader_stall_offset: [f32; 2]`, `trader_stall_yaw: f32`, `second_stall_offset: [f32; 2]`, `second_stall_yaw: f32`.
   - `gunsmith_press_offset: [f32; 2]`, `gunsmith_press_yaw: f32`, `gunsmith_rack_offset: [f32; 2]`, `gunsmith_rack_yaw: f32`, `gunsmith_canopy_offset: [f32; 2]`, `gunsmith_canopy_yaw: f32`.
   - Pick the offsets yourself from the layout (camp is 40 m square, wall radius 20). Stall: in the south-west quarter near the trader (local (-8.2, -7.7)), NOT on the gate lane (|x| < 4 at the north wall). Second stall: mirrored on the south-east. Press, rack, canopy: beside the gunsmith bench at (-14.0, -7.5), yaw PI, on the west side (x < -12). Floodlight corners use `tower_corners`, not offsets.
   - Every new key goes in `data/camp_layout.json` with the same values and `// data: camp_layout.json <key>` on the Rust default.
   - `floodlight_lens: [f32; 3]` (data key `floodlightLens`): the centre of the lamp glass in the floodlight model's local space (Y up), so R57-05 can draw a night glow there. Make the glass face the camp inside.
3. `buildings.rs`: placement per level (use the same `PropInstance::new(model, pos, yaw, 1.0)` pattern):
   - Guard towers: NO change here (tower models already placed; the guard NPCs come in R57-02/05).
   - Floodlights: at guards level 3 only, one `camp_floodlight` per index in `floodlight_corners` at `tower_corners[idx]`, yaw = `site.yaw + corner.yaw`, height 0.
   - Traders: level >= 1 adds `camp_trader_stall` at `trader_stall_offset`; level >= 4 adds a second `camp_trader_stall` at `second_stall_offset` (mirror yaw). Keep the existing doctor (>= 2) and mechanic (>= 3) code.
   - Gunsmith: level 1 adds `camp_gunsmith_press`; level 2 adds `camp_gunsmith_rack` (press stays); level 3 adds `camp_gunsmith_canopy` (press and rack stay). Bench is always placed (`camp_gunsmith_prop`, unchanged).
   - Walls: unchanged (already per tier).
4. `mod.rs`: no signature change to `camp_upgrade_props` / `camp_upgrade_props_with_config`. Re-export nothing new unless tests need it.
5. Tests (edit `world/src/camp_layout/tests.rs`; keep existing ones green):
   - Per line: guards level 3 has 2 floodlights at the two `floodlight_corners` positions; levels 0-2 have none. Floodlight count 0 at every other level.
   - Traders: level 0 has no stall; level 1 has 1 stall; level 4 has 2 stalls; doctor/mechanic counts unchanged (existing `camp_layout_trader_tiers`).
   - Gunsmith: level 0 has the bench only; 1 adds press; 2 adds rack; 3 adds canopy; each level keeps all earlier parts.
   - Walls: each wall tier 1, 2, 3 uses its own wall model (`camp_wall_wood`, `camp_wall_metal`, `camp_wall_concrete`) (new test, the ring model per level).
   - Overlap: extend `camp_layout_nothing_overlaps` so the new parts at the highest level are included and do not overlap each other or the bench, the trader, the bounty board, the towers.
   - Tower platform heights: defaults are 6.0 and 7.0 and a JSON file without the keys loads them.
   - Every model name placed by `camp_upgrade_props` at max level is in a const list in the test: `camp_wall_wood`, `camp_wall_metal`, `camp_wall_concrete`, `camp_gate_wood`, `camp_gate_metal`, `camp_gate_concrete`, `camp_tower_wood`, `camp_tower_metal`, `camp_workshop_1`, `camp_workshop_2`, `camp_workshop_3`, `camp_doctor`, `camp_mechanic`, `camp_floodlight`, `camp_trader_stall`, `camp_gunsmith_press`, `camp_gunsmith_rack`, `camp_gunsmith_canopy`, `gunsmith_bench`. The test checks names only; the file check under `assets/models/buildings/` is done by the lead in R57-06.

## Bake and check (you do this)
- After the four or five Blender runs, `flock /tmp/rotland-heavy.lock cargo run --release -p baker` (the pack is gitignored; do not commit it). The baker tests must stay green.
- Do NOT run the game in this task.

## Do not
- No changes to `rotland/`, `game_camp/`, `game/`, `rotland_ui/`, `data/camp_upgrades.json`.
- No light sources, no emissive shaders, no sounds.
- Solid parts: every solid part gets its collider from the model's own `k.solid` calls (not a second list).
- Files under ~300 lines. Scripts under ~250 lines each.

## Worker notes
Round 2 (rework after the lead's previews). Models rebuilt, data and types updated. NOT YET DONE: bake and full gate. The heavy lock is held by another worker's full `cargo test --no-fail-fast` (agent-a551ef8b4e04208ba, running 35+ min); my bake queued behind it and I stopped it. Re-run `flock /tmp/rotland-heavy.lock cargo run --release -p baker`, then `tools/gate.sh --task tasks/R57-04-camp-parts.md`, then commit. A typo in `types.rs` (unquoted serde default on `floodlight_lens_spacing`) was fixed; the world crate has not been compiled since.

Models (budget / tris):
- camp_floodlight.py: 1400 / 1376. Braced lattice mast (4 legs, ties, diagonal braces), solid base plate and mast core, wide cross-arm with centre post and tie beam, two hooded lamps (glass tilted 15 deg down, facing +Z in the model), ladder platform, cable, junction box. Preview camera (0.7, -1.0, 0.45) so the glass shows.
- camp_trader_stall.py: 1800 / 564. Rails now run along the roof edges (no overhang). Added a second sack and a crate beside the counter.
- camp_gunsmith_press.py: 1000 / 444. Removed the floating plank joints; the knob was misplaced at bench height and is fixed.
- camp_gunsmith_rack.py: 1200 / 768 (unchanged).
- camp_gunsmith_canopy.py: 1500 / 700. Added tie beams, four corner braces, a hanging lantern on a chain (visual only, no light). Low preview camera so the lantern shows.
- Previews checked: assets/models/_previews/camp_floodlight.png (glass visible), camp_trader_stall.png, camp_gunsmith_press.png, camp_gunsmith_canopy.png (lantern visible). The rack is unchanged.

Lens and data (`data/camp_layout.json`, `world/src/camp_layout/types.rs`):
- floodlightLens [0.0, 5.3581, 0.4629]: midpoint between the two glass centres, model space Y up. The glass centres are at x = -0.8 and x = +0.8, facing +Z and tilted down.
- floodlightLensSpacing 0.8: half the X distance between the two glass centres. New serde-default field; the test's removed-keys list includes it.
- Other keys unchanged from round 1 (platform heights 6.0 and 7.0, floodlightCorners [0, 2], stall, press, rack and canopy offsets and yaws).

Open questions for the lead:
1. Press, rack and canopy use yaw PI as the task says; check the rack back and the canopy at the gunsmith in game.
2. The floodlight glass faces the camp centre only through the -Y front and corner yaw; check at night.

## Gate report
- date: 2026-12-04
- base: main
- files changed (15): assets/models/buildings/camp_floodlight.glb, assets/models/buildings/camp_gunsmith_canopy.glb, assets/models/buildings/camp_gunsmith_press.glb, assets/models/buildings/camp_gunsmith_rack.glb, assets/models/buildings/camp_trader_stall.glb, data/camp_layout.json, tasks/R57-04-camp-parts.md, tools/blender/buildings/camp_floodlight.py, tools/blender/buildings/camp_gunsmith_canopy.py, tools/blender/buildings/camp_gunsmith_press.py, tools/blender/buildings/camp_gunsmith_rack.py, tools/blender/buildings/camp_trader_stall.py, world/src/camp_layout/buildings.rs, world/src/camp_layout/tests.rs, world/src/camp_layout/types.rs
- tests passed: 2486
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
