# R57 round: camp upgrades for real

Rules: `tasks/LEAD.md`, `tasks/R57-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-04 R57 row). Plan: `docs/PLAN_1.3.md` (R57 row).

## Waves (no two tasks in one wave share a file; at most 4 helpers at once)
| Wave | Task | What | Files (short) | Slot |
|---|---|---|---|---|
| 1 | R57-01 | `--camp-levels=max`, `--camp-pose=` camera poses with a HUD label | `rotland/src/app/test_flags/{camp_pose,camp_pose_tests,mod,apply}.rs`, `rotland/src/camp_upgrade_view.rs` | 1 |
| 1 | R57-02 | Guard count = 2 + one per guard tower; tower guard positions; tests per level | `game_camp/src/camp/{guard_posts,mod,npc,director}.rs`, `game/tests/all/camp_guard_posts_tests.rs` | 2 |
| 1 | R57-03 | Trader stock slots (12 + bonuses), stock tier restock x2, doctor/mechanic numbers to data | `data/camp_upgrades.json`, `game_camp/src/camp_upgrades/*`, `game_camp/src/economy/trader.rs`, `rotland/src/camp.rs`, `rotland/src/camp/upgrades.rs`, `rotland/src/app/frame_ui/camp.rs`, `rotland_ui/src/camp_ui/{view,draw_shop}.rs`, `rotland_ui/src/camp_ui/upgrades/{chrome,tests}.rs`, `rotland_ui/src/camp_ui/guild/tests.rs`, `game/tests/all/{camp_upgrades,economy}_tests.rs` | 3 |
| 1 | R57-04 | Visible parts: floodlights (L3), trader stalls (L1, L4), gunsmith press/rack/canopy (L1-3); tower heights to data; layout tests | `world/src/camp_layout/*`, `data/camp_layout.json`, five Blender scripts in `tools/blender/buildings/` | 4 |
| 2 | R57-05 | Tower guards appear when the guards level changes (cached layout, per-frame sync, save load applies) | `rotland/src/app/frame_camp.rs`, `rotland/src/camp_upgrade_view.rs`, `rotland/src/camp_npcs.rs`, `rotland/src/app/frame_camp_guards.rs` | alone after wave 1 |
| 3 | R57-06 | Docs, every picture per level, FPS (`camp_max`), old save copy, all checks | `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`, `tasks/R57-06-docs-checks.md` | alone after wave 2 |

## Overlap proof
- 01 owns `test_flags/{camp_pose*,mod,apply}.rs` and `camp_upgrade_view.rs` (max preset).
- 02 owns `game_camp/src/camp/*` (guard posts, npc, director) and one game test file.
- 03 owns the trader and upgrade-view files, `game_camp/src/economy/trader.rs`, `rotland/src/camp.rs`, `rotland/src/camp/upgrades.rs`, `frame_ui/camp.rs`, and existing game test files.
- 04 owns `world/src/camp_layout/*`, `data/camp_layout.json`, five new Blender scripts.
- Pairwise disjoint: yes. `rotland/src/camp_upgrade_view.rs` is in 01 (max preset) and 05 (layout cache): they are in different waves, so no clash. `rotland/src/app/frame_ui/camp.rs` is only in 03. `rotland/src/camp/upgrades.rs` is only in 03.
- The shared names are in `tasks/R57-common.md`; 05 uses 02's and 04's API from their Worker notes.

## Lead-only shared lines (lead adds at merge, text in Worker notes)
- `rotland/src/main.rs`: `mod floodlight_glow;` (05).
- `game/tests/all/main.rs`: `mod camp_guard_posts_tests;` (02).
- `rotland/src/app/mod.rs`: `mod frame_camp_guards;` (05).
- `rotland/src/app/state.rs`: none expected. If a worker asks for a field, add it here and say so.
- `game_camp/src/camp/mod.rs`: owned by 02 (listed), no shared line.

## Merge order
1. Wave 1 (01, 02, 03, 04) as they finish. Merge all four plus shared lines. `tools/merge_wave.sh check`.
2. Wave 2 (05). Merge the `mod` line. `tools/merge_wave.sh check`.
3. Wave 3 (06). Merge. `tools/merge_wave.sh check`. Then `tools/merge_wave.sh clean`.

## Lead checks at the end (R57-06 runs them)
- `cargo clippy --all-targets` 0 warnings; `cargo test` 0 failed; `cargo build --profile play`.
- Pictures per level (11 picture sets, listed in R57-06 step 4), one sheet with `tools/pic_sheet.py`. Look at each.
- Camp FPS: `tools/perf_scenes.sh --set camp_max --seconds 30`: average at least 20 at 1080p.
- Old save COPY loads (real folder untouched, sha256 unchanged).
- `docs/STATUS.md` R57 row (owner play test), `docs/JESTER.md` for helper slips, `docs/DECISIONS.md` row (done with this scout pass).

## Defaults the owner may tune after play test
1. Trader shows 12 kinds at level 0 (was 24): the biggest feel change. Upgrades add 4, 4, 6, 8.
2. Stock tier at "Second Trader" doubles the restock. No second trader NPC is built.
3. Guards: one more guard per guard tower (3, 3, 4).
4. Floodlight masts only at the L3 Twin Towers; no real light (no shadows); the lamp glass glows at night.
5. Gunsmith parts at L1, L2, L3; stall at L1 and L4.
6. Doctor $30, mechanic $50 and +300 repair: same numbers, now in data.

## Known risks
- Wall HP (+500/+1200/+2500 in the text) does nothing until R58. The owner will see "0 / 500" style numbers in the upgrade screen. Tell the owner.
- Traders at level 0 lose 12 visible kinds for old saves (a visible change, not a loss of items).
- Guard tower NPCs: if the figure system does not rebuild from `fixed_npcs` every frame, the guards do not show (R57-05 checks it).
- The new Blender parts add draw calls at camp: keep budgets small (900-1800 each) and check the camp FPS.
- `CampLayoutConfigData` is read from file in `camp_upgrades`/`camp_layout` loaders: cache it (05), never per frame.

## Done when
- Owner plays: each upgrade line does what its text says; each level shows its part; guards count goes up with the guards upgrade and they stand on the towers; trader list grows with the upgrade; doctor and mechanic work; old saves load; average FPS at least 20 in the camp_max scene.
- Tests: one test group per upgrade line (guards: `camp_guard_posts_tests`; traders: `camp_upgrades_tests`, `economy_tests`, `rotland_ui` upgrade tests; layout and visible parts: `world` camp_layout tests; flags: `camp_pose_tests`).
