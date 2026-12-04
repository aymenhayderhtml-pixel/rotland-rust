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
- What changed:
  - `game_camp/src/camp_nights/config.rs`: new field `probe_bangs_once` (default true, data `probeBangsOnce`).
  - `data/camp_nights.json`: `"probeBangsOnce": true`.
  - `game_camp/src/camp_nights/rules.rs`: new `bang_wall_damage` (one attacker's wall damage this frame; same rules as before, moved out of runtime).
  - `game_camp/src/camp_nights/runtime.rs`: field `banged` (ids that started their one bang, cleared per night and on `set_attackers`). Probe attackers that have banged are no longer ordered; their bang still does damage; when the bang ends they leave the attack. Siege path unchanged.
  - `game/tests/all/camp_nights_tests.rs`: the R58-09 probe tests assumed zombies bang forever (they breached in 83 s). Replaced with `night_probe_*` tests that run a sim of the real brain: Walk 2 s (test constant), Bang `bangSeconds` (read from `data/zombies.json` `behaviour`), Wander, re-order only in Wander (as `should_reissue`).
  - `rotland/src/camp_night_view.rs`: `draw_camp_night_panel` returns the panel's bottom edge (`None` when nothing drawn).
  - `rotland/src/guild_task_view.rs`: `draw_task_tracker(ctx, rows, below)`; `tracker_top_y` puts the tracker under the panel (gap = `ROW_GAP`, no new number). Test `night_probe_tracker_sits_under_night_panel`.
  - `rotland/src/app/frame_ui/hud.rs`: passes the panel bottom to the tracker.
  - `tools/blender/buildings/build_buildings.py`: `"settlement_breached"` added after `"settlement"` in `BUILDINGS` (module imports by name; no model rebuilt).
  - `docs/DECISIONS.md`: one 2026-12-04 row "R58 probes only scratch...".
  - Path check: the batch file is `tools/blender/buildings/build_buildings.py` (as the task says).
- Shared lines: none added. `mod camp_nights_tests;`, `pub mod camp_nights;` and the `game/src/lib.rs` export were already in place.
- Numbers (real data): pure test `night_probe_six_walkers_bang_once_real_data` prints `HP lost 120.10 of 500, reorders 0`, no breach. A siege in the same sim re-orders (test `night_probe_siege_still_reorders`); a second probe night bangs again (`night_probe_second_night_bangs_again`); switch off restores the old repeat banging (`night_probe_switch_off_restores_repeat_banging`).
- Scripted runs (`ROTLAND_REPO=$PWD`, `--save-dir=/tmp/r58-10-saves`, `--camp-levels=1,0,0,0,0 --hour=21 --camp-pose=inside --give=wood:20 --seconds=170`):
  - probe: `camp night: mode=probe t=27.9 attackers=6 hp_start=500 hp_min=404 repair=0->0 breached=false traders_closed=false` / `camp night: PASS`
  - siege: `camp night: mode=siege t=5.3 attackers=22 hp_start=500 hp_min=450 repair=450->500 breached=false traders_closed=false` / `camp night: PASS` (same as R58-06)
  - breach: `camp night: mode=breach t=4.9 attackers=22 hp_start=25 hp_min=0 repair=0->0 breached=true traders_closed=true` / `camp night: PASS` (same as R58-06)
- Test mode: `probe_wall_damage_mult` stays 1.0, siege/breach keep x10. Probe output shows no test multiplier.
- Not checked: no pictures of the tracker under the panel (not in Checks). FPS not checked.
- Open questions:
  1. The scripted probe prints PASS at t=27.9 with 6 attackers and hp 404: the check ends shortly after the attack starts, before the 20 s bangs finish. I did not change the check. Owner or lead may want a full-run probe check.
  2. The tracker-under-panel layout is by reading code and the unit test; a picture would confirm there is no gap or overlap at 1920x1080.

## Gate report
- date: 2026-12-04
- base: main
- files changed (10): data/camp_nights.json, docs/DECISIONS.md, game_camp/src/camp_nights/config.rs, game_camp/src/camp_nights/rules.rs, game_camp/src/camp_nights/runtime.rs, game/tests/all/camp_nights_tests.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/camp_night_view.rs, rotland/src/guild_task_view.rs, tools/blender/buildings/build_buildings.py
- tests passed: 2609
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
