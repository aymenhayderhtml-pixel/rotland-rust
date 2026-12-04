# R59 round: stable, kennel, squad

Rules: `tasks/LEAD.md`, `tasks/R59-common.md`. Decisions: `docs/DECISIONS.md` (the R59 row below, the lead pastes it at round start). Plan: `docs/PLAN_1.3.md` (R59 row, Known traps). Audit: `docs/AUDIT_R59_R63.md` (R59 section; corrected facts are in `tasks/R59-common.md`).

## Waves (no two tasks in one wave share a file; at most 4 helpers at once)
| Wave | Task | What | Files (short) | Slot |
|---|---|---|---|---|
| 1 | R59-01 | Stable + kennel models (Blender, colliders from the same list), `camp_layout.json` pen keys, pen placement + prop functions | `tools/blender/buildings/camp_{stable,kennel,pen_common}.py`, 2 `.glb`, `data/camp_layout.json`, `world/src/camp_layout/{pens,pens_tests,mod,types}.rs` | 1 |
| 1 | R59-02 | Pure pen rules: pen box, dog safe in kennel, pen heal, zombie bite number to data, horse stable heal | `game_world/src/pens/*`, `game_world/src/dogs/{combat,config,manager}.rs`, `game_world/src/horses/danger.rs`, `data/{dog,horse_danger}.json`, `game/tests/all/pen_rules_tests.rs` | 2 |
| 1 | R59-03 | Squad: Hold + StayBack orders and states, behaviour, revive by recruit, order keys (pure) | `game_camp/src/guild/recruits.rs`, `companion/{squad,tick,config}.rs`, `companion/{order_hold,order_keys}.rs` (new), `data/companions.json`, `game/tests/all/squad_order_tests.rs` | 3 |
| 1 | R59-04 | Test flags: HP, downed recruit, stable/kennel poses, pen run judge | `rotland/src/app/test_flags/{pen_run,pen_run_tests,squad_flags,squad_flags_tests,mod,apply,tick,camp_pose,camp_pen_pose}.rs` | 4 |
| 2 | R59-05 | Wiring: pen props, animals go in, pen feed, squad key, revive both ways, map labels, order buttons | 20+ files, see task (largest task; `frame_input.rs`, `frame_sim.rs`, `frame_team.rs`, `recruits_ui.rs` get one line each) | alone |
| 2 | R59-07 | Split from 05 by the lead: squad key, order buttons, revive both ways (05 keeps pens + map labels) | see task | parallel with 05 |
| 3 | R59-06 | Docs, 5 pictures + sheet, 2 scripted pen runs, camp FPS, old save COPY | `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md` | alone |

Wave 1 has 4 tasks, not 5: the owner's "map labels" moved to R59-05 (they need the pen centres from 01), and the poses in 04 read `stableOffset`/`kennelOffset` as JSON, so 04 compiles before 01 merges.

## Overlap proof (wave 1)
- 01 owns: `tools/blender/buildings/camp_{stable,kennel,pen_common}.py` (new), `assets/models/buildings/camp_{stable,kennel}.glb` (new), `data/camp_layout.json`, `world/src/camp_layout/{pens,pens_tests,mod,types}.rs`.
- 02 owns: `game_world/src/pens/` (new), `game_world/src/dogs/{combat,config,manager}.rs`, `game_world/src/horses/danger.rs`, `data/dog.json`, `data/horse_danger.json`, `game/tests/all/pen_rules_tests.rs` (new).
- 03 owns: `game_camp/src/guild/recruits.rs`, `game_camp/src/guild/companion/{squad,tick,config,order_hold,order_keys}.rs` (2 new), `data/companions.json`, `game/tests/all/squad_order_tests.rs` (new).
- 04 owns: `rotland/src/app/test_flags/*` (listed above; 3 new files, `camp_pen_pose.rs` new).
- Pairwise disjoint: yes. 02 and 03 both touch `game/tests/all/main.rs` only through the lead.

## Lead-only shared lines (lead adds at merge, text is in each Worker notes)
- `world/src/lib.rs`: `camp_pen_place, camp_pen_props, PenKind, PenPlace` in the `camp_layout` re-export (01).
- `game_world/src/lib.rs`: `pub mod pens;` (02).
- `game_camp/src/guild/companion/mod.rs`: `mod order_hold;`, `mod order_keys;` (03).
- `game/tests/all/main.rs`: `mod pen_rules_tests;` (02), `mod squad_order_tests;` (03).
- `game/src/lib.rs` facade: re-export any new `game_camp` public names that wiring needs (03), if the facade lists them.
- Wave 2 (05): `rotland/src/app/mod.rs` (`mod frame_pens; mod frame_squad_keys; mod frame_recruit_revive;`), `rotland/src/main.rs` if a new top-level module, `game_world/src/dogs/mod.rs` if a new file is added there.

## Merge order
1. Wave 1 (01, 02, 03, 04) as each finishes; lead lines; bake models (`flock /tmp/rotland-heavy.lock cargo run --release -p baker`) after 01; `tools/merge_wave.sh check`.
2. Wave 2 (05) + its mod lines; `tools/merge_wave.sh check`; the wave 2 helper runs the pen run once (`pen run: PASS`, or FAULT).
3. Wave 3 (06); `tools/merge_wave.sh check`.
4. `tools/merge_wave.sh clean`.

## Lead checks at the end (R59-06 runs them)
- Clippy 0 warnings; `cargo test` 0 failed; `cargo build --profile play`.
- Pictures (stable pose, kennel pose, stable at night, revive prompt, order panel) as one sheet. Look at each.
- `pen run: PASS` for horse and dog, each under 3 min.
- Camp FPS: `tools/perf_scenes.sh --set camp --seconds 30`: average at least 20.
- Old save COPY loads (real folder untouched). Then `docs/STATUS.md`, `docs/JESTER.md`, `docs/ISSUES.md` rows if any.

## Proposed DECISIONS row (the lead pastes it into `docs/DECISIONS.md`; it is already appended there)
| 2026-12-04 | R59 Stable, kennel, squad (defaults in `data/companions.json`, `data/dog.json`, `data/horse_danger.json`, `data/camp_layout.json`; numbers tagged `// data:` or `// new: DECISIONS 2026-12-04`). Stable and kennel stand on the south side of camp, away from the gate (offsets in `camp_layout.json`, pen boxes are the zone). When a camp night attack starts and the animal is in camp, a dog walks to the kennel (new `DogMode::Kennel`) and a loose horse walks to the stable; both are safe there (the dog cannot be bitten, the horse is not targeted), heal per second (dog 4 HP/s, horse 3 HP/s, `penHealPerSecond`, `stableHealPerSecond`) and come out when the attack ends. Outside camp both can still die for good. Zombie bite on the dog is 10 HP from `data/dog.json` `zombieBiteDamage` (moved from the code literal). Squad orders: Follow, Hold (stand at the point where the order was given), Stay back (follow about 14 m behind, fight only if attacked); old Stay (go to camp and idle) and Guard unchanged. One key N cycles Follow to Hold to Stay back to Follow for every recruit in range (25 m, `orderRangeM`) on those three orders, and shows a HUD message. A recruit on Follow, Hold or Stay back revives a downed player within 12 m (`teammateRange`). The player holds E beside a downed recruit (within 2.5 m, `recruitReviveReachM`) for `reviveSeconds` 4 s (`data/downed.json`); the recruit returns at half health (`recoverHealthFraction`). Dawn recovery unchanged. New enum variants only; old saves load. | Owner's R59 choices (2026-12-04): stable and kennel, one key for all squad orders, revive both ways. The numbers and the N key are Claude's defaults for the owner to tune after the play test. The dog's safety is kennel-only (owner said "inside camp pens"); the horse keeps the existing whole-camp rule.

## Owner choices (feel, for the play test)
1. Dog safety: kennel box only (proposed) or the whole camp at night? Horse keeps the whole camp (already shipped).
2. Squad key cycles the orders (proposed) instead of separate keys.
3. Heal rates: dog 4 HP/s, horse 3 HP/s (about 20 s and 33 s from zero).
4. Key N (proposed; free key, not used anywhere).

## Known risks
- R59-05 is the largest task (about 20 files). If Haiku cannot finish the horse walk or the E-hold prompt, split it into 05a (animals, pen feed, pictures) and 05b (keys, revive, labels) before wave 2 starts. The lead decides after wave 1.
- Horse walk: the code may already have a walk-to-point for a loose horse; if not, the helper writes the smallest straight walk, and the picture decides.
- A ridden horse is never sent to the stable (rule in 05).
- A downed recruit loads standing (squad `saved_health`, a known trap, `squad.rs:237`): the revive test covers it.
- Keybind count test: 32 becomes 33 (`keybinds_tests.rs:12`, updated in 05).
- Big files: `frame_input.rs` 493, `test_flags/mod.rs` 324, `tick.rs` 377, `recruits.rs` 304, `frame_sim.rs` 340, `downed_play.rs` 337: each gets one line or a new file.
- Pen offsets in `camp_layout.json` are the scout's guess (south side, about +/-13 m): the pictures decide; change the data, not the code.
- Stay back at 14 m is outside the 12 m revive range: a stay-back recruit only revives when it comes closer (intended, the owner asked for "sensible").

## Done when
- Owner plays: a camp night attack; the dog and horse walk into their pens by themselves, cannot be bitten there, heal, come out after; N cycles the squad orders with a HUD line; a downed player is revived by a Follow / Hold / Stay back recruit; a downed recruit is revived by holding E; old saves load; camp FPS average at least 20.
- Tests: `pen_rules_`, `squad_order_`, `pen_wiring_`, `order_wiring_`, `revive_wiring_`, `pen_model_`, `squad_flag_`.
