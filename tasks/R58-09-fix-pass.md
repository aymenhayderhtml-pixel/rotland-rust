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
