# R58 round: camp nights

Rules: `tasks/LEAD.md`, `tasks/R58-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-03 "Camp nights" row; add the R58 row below at round start). Plan: `docs/PLAN_1.3.md` (R58 row, Known traps).

## Waves (no two tasks in one wave share a file; at most 4 helpers at once)
| Wave | Task | What | Files (short) | Slot |
|---|---|---|---|---|
| 1 | R58-01 | `--camp-night=`, `--wall-hp=`, pure scripted-run judge, `--camp-levels` wall HP fix | `rotland/src/app/test_flags/{camp_night,camp_night_tests,mod,apply,tick}.rs`, `rotland/src/camp.rs`, `rotland/src/camp/{persist,tests}.rs` | 1 |
| 1 | R58-02 | Pure core: rhythm, warning, spawn/away, wall damage, breach, repair maths, messages | `game_camp/src/camp_nights/*`, `data/camp_nights.json`, `game/tests/all/camp_nights_tests.rs` | 2 |
| 1 | R58-03 | Wall looks (whole/damaged/breached), red smoke prop, 4 Blender models | `world/src/camp_layout/{types,walls,mod,night_tests}.rs`, `data/camp_layout.json`, 4 scripts + 4 `.glb` | 3 |
| 1 | R58-05 | Director night horde off, `bang_at`, Guard teammates hold a post | `game_zombie/src/director/{config,system}.rs`, `data/director.json`, `director_tests.rs`, `brain_extras.rs`, `game_camp/src/guild/companion/{mod,squad,tick,guard_post}.rs`, `siege_hooks_tests.rs` | 4 |
| 1 | R58-04 | HUD panel + map warning (drawing only) | `rotland/src/camp_night_view.rs`, `rotland_ui/src/map_ui/{view,draw,draw_icons}.rs`, `rotland/src/app/frame_ui/hub.rs` | first free slot |
| 2 | R58-06 | Wiring A: state on `Camp`, save, spawning, wall damage, breach, safe zone, scripted run feed | `rotland/src/camp.rs`, `rotland/src/camp/{nights,persist,tests}.rs`, `rotland/src/play/spawn.rs`, `rotland/src/app/{frame_camp,frame_camp_nights,frame_sim}.rs`, `test_flags/tick.rs` | alone |
| 3 | R58-07 | Wiring B: looks, smoke, HUD, map, closed traders, E repair, guard anchor | `camp_upgrade_view.rs`, `render_frame/stream.rs`, `props/rules.rs`, `frame_ui/{hud,hub}.rs`, `frame_world.rs`, `frame_world/{npc_prompts,wall_repair_prompt}.rs`, `frame_team.rs` | alone |
| 4 | R58-08 | Docs, 11 pictures, 3 scripted runs, siege FPS, old save copy | `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md` | alone |

R58-04 is the smallest wave-1 task: start it when the first of 01/02/03/05 finishes.

## Overlap proof
- Wave 1: 01 owns `test_flags/*` (5 files), `camp.rs`, `camp/{persist,tests}.rs`; 02 owns `game_camp/src/camp_nights/*`, `data/camp_nights.json`, one new test file; 03 owns `world/src/camp_layout/{types,walls,mod,night_tests}.rs`, `data/camp_layout.json`, 4 new scripts/models; 04 owns `camp_night_view.rs`, `map_ui/{view,draw,draw_icons}.rs`, `frame_ui/hub.rs`; 05 owns director files, `data/director.json`, `director_tests.rs`, `brain_extras.rs`, `companion/{mod,squad,tick,guard_post}.rs`, one new test file. Pairwise disjoint: yes.
- `camp.rs`, `camp/persist.rs`, `camp/tests.rs`, `test_flags/tick.rs` are in 01 (wave 1) and 06 (wave 2). `frame_ui/hub.rs` is in 04 (wave 1) and 07 (wave 3). Different waves: no clash.
- Waves 2, 3, 4 have one task each.

## Lead-only shared lines (lead adds at merge, text in Worker notes)
- `game_camp/src/lib.rs`: `pub mod camp_nights;` after `pub mod camp_guards;` (02).
- `game/src/lib.rs`: add `camp_nights` to the `pub use game_camp::{...}` list (02).
- `game/tests/all/main.rs`: `mod camp_nights_tests;` (02), `mod siege_hooks_tests;` (05).
- `world/src/lib.rs`: add `camp_upgrade_props_night, CampNightLook, WallLook` to `pub use camp_layout::{...}` (03).
- `rotland/src/main.rs`: `mod camp_night_view;` next to `mod siege_view;` (04).
- `rotland/src/app/mod.rs`: `mod frame_camp_nights;` after `mod frame_camp_guards;` (06).
- `rotland/src/app/state.rs`: none expected.

## Merge order
1. Wave 1 (01, 02, 03, 05, then 04) as they finish; shared lines; bake models (`cargo run --release -p baker`); `tools/merge_wave.sh check`.
2. Wave 2 (06) + its `mod` line; `tools/merge_wave.sh check`; run the siege line from R58-06 once (under 3 min).
3. Wave 3 (07); `tools/merge_wave.sh check`; one damaged-wall picture.
4. Wave 4 (08); `tools/merge_wave.sh check`; `tools/merge_wave.sh clean`.

## Lead checks at the end (R58-08 runs them)
- Clippy 0 warnings; `cargo test` 0 failed; `cargo build --profile play`.
- 9 wall-look pictures + warn + siege_view, one sheet. Look at each.
- `camp night: PASS` for siege, probe and breach, each under 3 min.
- Siege FPS: `tools/perf_scenes.sh --set siege --seconds 30`: average at least 20.
- Old save COPY loads (real folder untouched). Then `docs/STATUS.md`, `docs/JESTER.md`, `docs/ISSUES.md` rows if any.

## Proposed DECISIONS row (lead pastes into `docs/DECISIONS.md` at round start)
| 2026-12-04 | R58 Camp nights (defaults in `data/camp_nights.json`; numbers tagged `// data:` or `// new: DECISIONS 2026-12-04`). A night = 20:00-06:00, belongs to the day it started. Every 5th night (`siegeEveryNights` 5; first = next multiple of 5 from today) is a SIEGE, the others are PROBES. Attack 30 s after nightfall. Player within 150 m of camp: zombies spawn 60 m from the camp centre (probe 6, siege 20 + 2 brutes); player away: probe nothing, siege takes half of the max wall HP but never below 1 (can be breached while away (owner 2026-12-04)). Attackers walk to the nearest wall spot 1.2 m outside and bang; each within 3 m does `wallDps` HP/s (walker 1, runner 0.8, crawler 0.5, screamer 0.4, brute 8, frozen 1, husk 0.6, bloater 1; others 0.8; max 24). Walls level 0 or 0 HP: attackers walk into the yard. Breach = walls 0 HP (or none) with a zombie inside the ring: traders and gunsmith closed, camp not a safe zone; clears when no zombie is inside; bank, board, doctor stay open. Warning 24 h before a siege: red smoke prop, HUD "Siege at nightfall in N h", red map rings. Wall looks: damaged below 50% HP (every 2nd section `camp_wall_<tier>_damaged`, same colliders); breached at 0 HP (all damaged, the 2 north sections at x = ±6 beside the gate gone: a real gap). Repair: E within 3 m of the wall, up to 5 items per press, wood (25 HP) first then scrap metal (50 HP). Guard-order teammates stand 3 m inside the gate during an attack or breach. Director night horde off (`nightHordeEnabled` false). Test mode (`--camp-night=`): attack after 3 s, spawn at 30 m, wall damage x10; scripted run limit 150 s, repair once walls lost 10%; breach run starts at 5% walls. HUD panel 118 px from the top. | Owner's camp-nights choice (2026-12-03); numbers are Claude defaults for the owner to tune after the play test |

## Defaults the owner may tune after play test
1. Siege every 5th night; probes 6 zombies, sieges 20 + 2 brutes.
2. Away during a siege: walls lose half of max HP and CAN break (owner chose 2026-12-04); see "Away breach" in R58-common.
3. Breach makes the camp unsafe (zombies can hurt you inside).
4. Guard teammates stand at the gate during attacks.
5. Repair: E at the wall, 5 items per press, wood first.

## Known risks
- Camp guards (line of sight, 40 m) may kill probes before they reach the walls: walls rarely lose HP at level 0-1 guards. The scripted siege uses wall level 1 + test x10 damage; owner's play test decides.
- The gate is a clear 6 m opening: attackers may walk into the yard through it. Breach rule needs walls 0 HP, so a zombie in the yard with walls up does not close traders (wanted).
- R58-06 and R58-07 are large for Haiku; the task files list every step. Check the `night_wiring` siege run before wave 3.
- `tick.rs` (364), `camp_upgrade_view.rs` (397), `frame_team.rs` (311) are over 300 lines already: tasks add only a few lines; split later.
- Red smoke must not cast a building shadow (07 step 1/3). R57 line numbers may shift: helpers grep first.
- Heavy-lock queueing (seen in R57): keep at most 4 helpers.

## Done when
- Owner plays: a siege warning a day ahead (smoke, HUD, map), probes most nights, a siege on night 5 with walls losing HP and 3 wall looks, repair with E and wood/scrap, a breach closes the traders until the yard is clear, Guard teammates at the gate, old saves load, average FPS at least 20 in the siege scene.
- Tests: `camp_nights_tests`, `siege_hooks_tests`, `world` `night_tests`, `camp_night_tests`, `night_hud_*`, `night_wiring_*`, `night_look_wiring_*`.

## Owner answers (2026-12-04)
Away sieges can break walls. A broken wall makes camp dangerous until cleared. Lead defaults (not asked): Guard teammates stand at the gate; E repairs up to 5 items per press, wood first.
