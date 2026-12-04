# R58-09: camp nights fix pass (3 faults from R58-08)

Read: `tasks/R58-common.md`, `## Worker notes` of R58-03, R58-07, R58-08.

Test: night_fix

Files: rotland/src/camp_night_view.rs, rotland/src/streaming_metro.rs, rotland/src/camp_upgrade_view.rs, rotland/src/app/render_frame/stream.rs, tools/blender/buildings/settlement.py, tools/blender/buildings/settlement_breached.py, assets/models/buildings/settlement.glb, assets/models/buildings/settlement_breached.glb, world/src/camp_layout/types.rs, world/src/camp_layout/night_tests.rs, data/camp_layout.json, rotland/src/app/frame_camp_nights.rs, game_camp/src/camp_nights/config.rs, game_camp/src/camp_nights/runtime.rs, game/tests/all/camp_nights_tests.rs, data/camp_nights.json, tools/README_TOOLS.md, tasks/R58-09-fix-pass.md

## Do
1. HUD panel covers the notification toasts. Move the camp-night panel to the top RIGHT corner, under the "Day N - hh:mm" text (a small right margin). It must not overlap the compass, the toasts, the minimap or the base-siege alert at 1920x1080 and 1280x720. Update the `night_hud_*` tests if they check the position.
2. A breached wall is not a real gap: the camp's own base palisade (model `settlement`, `tools/blender/buildings/settlement.py`) stays whole behind the two removed upgrade sections at x = +-6 on the north side. When the wall look is Breached, show a settlement model whose palisade is broken open at exactly those two spots (fallen, snapped logs on the ground, no collider in the gap, so player and zombies can walk through); otherwise the normal model. Add a new `settlement_breached` model built from the same script code (do not change how the normal one looks). Model and colliders must swap together, and swap back after repair. Find how the settlement model and its colliders are placed (`streaming_metro.rs` and whatever it feeds) first; if that needs a file not listed, say so in Worker notes and add only the smallest change. Check the swap also looks right at wall level 0.
3. `--camp-night=probe` fails: test mode multiplies wall damage by 10 for probes too. Make the multiplier apply to siege and breach only (a data switch or probe multiplier in `data/camp_nights.json` testMode). Then measure with a pure test using REAL data values how much level-1 wall HP (500) one full probe of 6 walkers can remove if no guard kills them (follow what the runtime really does: do attackers keep banging, or stop after the zombie Bang time?). Report the number in Worker notes. Do not change any real gameplay value.

## Checks
- Pictures (look at every one, folder /tmp/r58-09-pics): breached walls level 1, 2, 3 from the north pose (a see-through gap beside the gate), whole walls level 1 (no gap), the siege warning with a toast visible and the red smoke.
- Scripted runs siege, probe, breach (same command as R58-08): all `camp night: PASS`.
- Gate full: `GATE: PASS`.

## Do not
- No real save folders, no sounds, ground stays green.

## Worker notes
- **Fault 1 (HUD):** `rotland/src/camp_night_view.rs` panel now anchors top RIGHT under the clock (right margin 16, top 46, scaled). Picture `/tmp/r58-09-pics/warn_overview.png` (1920x980): no overlap with the toasts, compass, minimap or base alert. Test `night_fix_panel_top_right_under_clock`.
  - OPEN: the guild task tracker (`rotland/src/guild_task_view.rs`, TRACKER_TOP 46, right side) sits in the same corner. Both show together when a guild task is active, so they overlap. Not in my Files: fix needs the tracker moved down under the night panel (lead decision).
- **Fault 2 (breached palisade):**
  - New `tools/blender/buildings/settlement_breached.py` -> `assets/models/buildings/settlement_breached.glb` (6166 tris, budget 7200; 18 markers as normal; 75 colliders vs 73: north colliders cut at the two gaps x in [-8,-4] and [4,8]; no collider in the gaps; snapped stumps, fallen logs, broken rail, splinters on the ground). Preview checked (`assets/models/_previews/settlement_breached*.png`, small); in-game pictures checked.
  - `tools/blender/buildings/settlement.py`: `build(model, palisade_fn=None)` only; default path unchanged. Normal `settlement.glb` not re-exported. `settlement_parts.py` untouched (breached palisade is a copy with gaps in the new file).
  - Swap: `world/src/camp_layout/types.rs` `settlementModel` / `breachedSettlementModel` in `data/camp_layout.json`, `CampLayoutConfigData::settlement_model_for(wall)`. `rotland/src/app/render_frame/stream.rs` calls `streamer.set_camp_model(..)` each frame; `rotland/src/streaming_metro.rs` `set_camp_model` rebuilds the camp chunk (`reload_chunks`) on change; the chunk upload reads the model name.
  - NOT in my Files: I did not edit `rotland/src/streaming.rs` (the natural home for a field). The model name is kept in a static `CAMP_MODEL` in `streaming_metro.rs` instead (lead may move it to a Streamer field).
  - Level 0: the look is Whole (max wall HP 0), so the normal palisade with the gate shows at level 0. Picture `/tmp/r58-09-pics/walls0_breached_level0.png` checked.
  - `settlement_breached` not added to the `BUILDINGS` list in `build_buildings.py` (not in Files); run its script directly.
- **Fault 3 (probe multiplier):**
  - `data/camp_nights.json` testMode: new `probeWallDamageMult` 1.0. `wallDamageMult` 10 now applies to siege and breach only (`game_camp/src/camp_nights/runtime.rs`).
  - Measured with real data (test `night_fix_probe_real_wall_damage_one_probe`, `cargo test --release night_fix_probe_real -- --nocapture`): level-1 wall 500 HP, 6 walkers banging all the time, no guard kills. Spawn at 30.0 s (attackDelaySec), breach 83.3 s after spawn, 500 of 500 HP removed. 6 HP/s = 0.1 HP per frame at 60 fps.
  - Do the attackers keep banging? Yes: after the 20 s Bang the zombie wanders, then `should_reissue` (Idle/Wander/Eat) re-orders BangAt on the next frame. So 6 HP/s is an upper bound; the real duty cycle (walk-back time) is not measured in the pure test.
  - Scripted (same command as R58-08, guards level 0): siege `PASS` (`hp_min=450`), breach `PASS`, probe `FAIL: walls breached during probe` (`mode=probe t=150.0 attackers=6 hp_min=0 breached=true`): the real damage breaches the wall in about 83 s and the level-0 guards do not kill the walkers.
  - Diagnostic only (not the check): same probe with `--camp-levels=1,1,0,0,0` -> `camp night: PASS` (`hp_min=499`, `t=7.2`): guards level 1 kill them fast. So the probe check needs guards that shoot (owner/lead decision); I did not change any gameplay value.
- **Shared lines:** none.
- **Pictures** (`/tmp/r58-09-pics/`): `walls1_breached.png` (gap beside the gate on both sides, see-through), `walls2_breached.png`, `walls3_breached.png` (concrete; gap visible through the removed sections), `walls1_whole.png` (no gap), `walls0_breached_level0.png`, `warn_overview.png` (HUD panel top right, toasts and red smoke visible), `siege_view.png` (dark, before the attack: no danger panel in this shot).
- **Gate:** `--quick` PASS; full `GATE: PASS` (2604 tests).
- **Not checked:** FPS (not in this task's checks).
- **Open questions:** (1) guild tracker overlap (see Fault 1); (2) probe check vs real numbers (level-0 guards); (3) the probe with no guards breaches a level-1 wall in 83 s (design choice for the owner).

## Gate report
- date: 2026-12-04
- base: main
- files changed (13): assets/models/buildings/settlement_breached.glb, data/camp_layout.json, data/camp_nights.json, game_camp/src/camp_nights/config.rs, game_camp/src/camp_nights/runtime.rs, game/tests/all/camp_nights_tests.rs, rotland/src/app/render_frame/stream.rs, rotland/src/camp_night_view.rs, rotland/src/streaming_metro.rs, tools/blender/buildings/settlement_breached.py, tools/blender/buildings/settlement.py, world/src/camp_layout/night_tests.rs, world/src/camp_layout/types.rs
- tests passed: 2604
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
