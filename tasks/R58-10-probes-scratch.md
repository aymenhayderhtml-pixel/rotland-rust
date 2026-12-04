# R58-10: probes only scratch the walls (owner choice 2026-12-04) + two small fixes

Read: `tasks/R58-common.md`, `## Worker notes` of R58-02, R58-06, R58-09.

Test: night_probe

Files: game_camp/src/camp_nights/runtime.rs, game_camp/src/camp_nights/state.rs, game_camp/src/camp_nights/rules.rs, game_camp/src/camp_nights/config.rs, game_camp/src/camp_nights/mod.rs, data/camp_nights.json, game/tests/all/camp_nights_tests.rs, rotland/src/app/frame_camp_nights.rs, rotland/src/guild_task_view.rs, rotland/src/camp_night_view.rs, rotland/src/app/frame_ui/hud.rs, tools/blender/buildings/build_buildings.py, docs/DECISIONS.md, tasks/R58-10-probes-scratch.md

## Do
1. OWNER CHOICE: in a PROBE each attacker bangs the wall only ONCE (one Bang of about 20 s, `bangSeconds` in `data/zombies.json`), then gives up: it is never ordered to the wall again and does no more wall damage. An attacker still walking to the wall keeps its order until it has had its one bang. SIEGES are unchanged (keep banging). A data switch in `data/camp_nights.json` (for example `probeBangsOnce`: true), serde default so nothing breaks. Real damage values do not change. Expected: 6 walkers with no guard kills remove about 120 of 500 wall HP in one probe.
2. Pure tests: real data, 6 walkers, no kills, simulate the zombie states as the real brain does (walk, Bang for bangSeconds, wander): wall loss is about 120 and never a breach; a siege still re-orders. A second probe on a later night bangs again (per-night memory is cleared).
3. The guild task tracker (`guild_task_view.rs`) sits in the same top-right corner as the night panel and overlaps it. Draw the tracker under the night panel when the panel is shown; unchanged otherwise.
4. Add `settlement_breached` to the batch list in `tools/blender/buildings/build_buildings.py` if that list builds the other buildings this way (do not rebuild models).
5. `docs/DECISIONS.md`: add one row dated 2026-12-04 "R58 probes only scratch: each probe zombie bangs once then gives up (owner choice)". If the file `tools/blender/buildings/build_buildings.py` has a different path, say so in Worker notes.

## Checks
- Scripted probe (same command as R58-08, `--camp-levels=1,0,0,0,0 --camp-night=probe`, `--save-dir=/tmp/r58-10-saves`): `camp night: PASS`. Test mode must still show some wall damage only if it did before; probe multiplier stays 1. Report the line. Siege and breach runs: still PASS.
- Gate full: `GATE: PASS`.

## Do not
- No real save folders, no sounds.

## Worker notes
