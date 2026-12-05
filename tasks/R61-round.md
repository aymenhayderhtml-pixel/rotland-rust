# R61 round: storage, heavy loot, noise (+ night stalker)

Rules: `tasks/LEAD.md`, `tasks/R61-common.md`. Plan: `docs/PLAN_1.3.md` (R61 row, Known traps). Audit: `docs/AUDIT_R59_R63.md` (R61 section). Decisions: the R61 row in `docs/DECISIONS.md`.

## Waves (no two tasks in one wave share a file; at most 5 helpers at once)
| Wave | Task | What | Files (short) |
|---|---|---|---|
| 1 | R61-01 | Storage target enum (pure), generic apply, view title | `game_player/src/storage.rs` (new), `rotland/src/trunk_play.rs`, `rotland_ui/src/hub_ui/{draw_trunk,view}.rs`, `game/tests/all/storage_tests.rs` (new) |
| 1 | R61-02 | Saddlebag and boat hold config, pure rules, optional save keys, old-save tests | `game_world/src/horses/{bags (new), mod}.rs`, `game_world/src/horses/save.rs`, `rotland/src/horse_save.rs`, `game_player/src/boats/{hold (new), mod, save}.rs`, `rotland/src/boat_save.rs`, `data/horse_care.json`, `data/motor_boat.json`, `game/tests/all/storage_save_tests.rs` (new) |
| 1 | R61-03 | `heavy` item flag, heavy carry rule (pure), data | `game_core/src/items/def.rs`, `data/items.json`, `data/carry.json` (new), `game_player/src/heavy_carry.rs` (new), `game/tests/all/heavy_tests.rs` (new) |
| 1 | R61-04 | Noise ring pool (pure), data | `game_camp/src/map/{noise_rings (new), mod}.rs`, `data/noise_rings.json` (new), `game/tests/all/noise_ring_tests.rs` (new) |
| 1 | R61-05 | Night stalker rules (pure), data rows, spawn cap | `game_zombie/src/zombie/{stalker (new), mod}.rs`, `data/zombies.json`, `data/special_zombies.json`, `data/spawning.json`, `game/tests/all/stalker_tests.rs` (new) |
| 2 | R61-06 | Stalker model: Blender body, glb, Rust eye glow mesh (pure, inline tests) | `tools/blender/characters/{stalker_details (new), build_characters}.py`, `assets/models/characters/zombie_stalker.glb` (new), `rotland/src/zombies/{stalker_eyes (new), mod}.rs` |
| 2 | R61-07 | Test flags parse only: `--storage=`, `--noise-demo` (inline tests) | `rotland/src/app/test_flags/{storage_flags (new), mod}.rs` |
| 3 | R61-08 | Storage wiring: horse and boat open the trunk screen; E prompts; close rule; saves wired; `--storage=` demo | `rotland/src/storage_play.rs` (new, tests inside), `rotland/src/app/frame_world/{horse_interact,car_interact}.rs`, `rotland/src/app/frame_camp.rs`, `rotland/src/app/frame_ui/hub.rs`, `rotland/src/app/test_flags/apply.rs`, `rotland/src/horse_save.rs`, `rotland/src/boat_save.rs`, `data/motor_boat.json`, horse state file, boat state file |
| 3 | R61-09 | Heavy wiring: walking slowdown in the on-foot branch | `rotland/src/app/frame_actors_move.rs`, `rotland/src/heavy_carry_play.rs` (new), `rotland/src/heavy_carry_play_tests.rs` (new) |
| 3 | R61-10 | Noise wiring: guns, car, scream feed the pool; minimap rings; `--noise-demo` | `rotland/src/app/frame_world/gun.rs`, `rotland/src/app/frame_cars.rs`, `rotland/src/zombies/mod.rs`, `rotland/src/app/minimap.rs`, `rotland/src/app/minimap_noise.rs` (new), `rotland/src/noise_wiring_tests.rs` (new), `rotland/src/app/test_flags/apply.rs` (one fn + one line) |
| 3 | R61-11 | Stalker wiring: brain, no scream, night spawn with cap, eye glow in the draw | `game_zombie/src/zombie/brain_stalker.rs` (new), `game_zombie/src/zombie/brain.rs`, `rotland/src/play/spawn.rs`, `rotland/src/zombies/{spawning,types,rendering}.rs`, `game/tests/all/stalker_wiring_tests.rs` (new) |
| 4 | R61-12 | Docs, old-save copy, pictures + sheet, stalker FPS, all round checks, JESTER log | `tools/perf_scenes.sh`, `docs/CODEMAP.md`, `docs/JESTER.md`, `rotland/src/r61_checks_tests.rs` (new) |

Wave 3 files overlap check: `apply.rs` is in 08 and 10. 08 owns the `storage` fn region, 10 owns the `noise demo` fn region, both add a new fn only, so the lead merges them by hand if they conflict (see Known risks). Every other file is in one task only.

## Overlap proof (wave 1)
- 01 owns `game_player/src/storage.rs`, `trunk_play.rs`, `hub_ui/{draw_trunk,view}.rs`. Nothing else.
- 02 owns the horse and boat save and config files. Nothing else in wave 1 touches `game_world/src/horses/` or `boats/`.
- 03 owns `game_core/src/items/def.rs`, `data/items.json`, `data/carry.json`, `heavy_carry.rs`.
- 04 owns `game_camp/src/map/{noise_rings,mod}.rs` and `data/noise_rings.json`. (`map/mod.rs` is not in any other wave 1 task.)
- 05 owns `game_zombie/src/zombie/{stalker,mod}.rs` and the three data JSON files. `data/zombies.json` and `data/spawning.json` are not used by wave 1 other tasks.
- Compile independence: 01-05 use only existing types plus the shared names; each has its own pure tests. Nothing calls another wave 1 task's new code.

## Lead-only shared lines (lead adds at merge; text is in each Worker notes)
- `game_player/src/lib.rs`: `pub mod storage;` (01), `pub mod heavy_carry;` (03).
- `game_camp/src/lib.rs` (only if needed): nothing expected; `map` already exists.
- `game_zombie/src/lib.rs`: nothing expected (the stalker module sits inside `zombie/mod.rs`).
- `game/src/lib.rs` facade: add `pub use` lines the tests need (each task says which).
- `game/tests/all/main.rs`: `mod storage_tests;` (01), `mod storage_save_tests;` (02), `mod heavy_tests;` (03), `mod noise_ring_tests;` (04), `mod stalker_tests;` (05), `mod stalker_wiring_tests;` (11).
- `rotland/src/main.rs`: `mod storage_play;` (08), `mod heavy_carry_play;` (09), `mod heavy_carry_play_tests;` (09), `mod minimap_noise;` and `mod noise_wiring_tests;` (10), `mod r61_checks_tests;` (12).
- `rotland/src/app/state.rs`: `pub noise_rings: game_camp::map::NoiseRings` on `ActorsState` (10), initialised in `start_world.rs` or its constructor (10 names the place in Worker notes). Lead edits `state.rs` (lead-only file).
- `rotland/src/app/mod.rs` only if a new module needs a `mod` line there (none planned).

## Merge order
1. Wave 1 (01-05) as each finishes; lead lines; `tools/merge_wave.sh check`.
2. Wave 2 (06, 07) + lead lines; `tools/merge_wave.sh check`. Lead runs the bake: `flock /tmp/rotland-heavy.lock cargo run --release -p baker` (writes `assets/models.pack`, gitignored).
3. Wave 3 (08-11) + lead lines (including `state.rs` for 10); `tools/merge_wave.sh check`.
4. Wave 4 (12): checks, pictures, FPS, old-save copy; then STATUS and DECISIONS by the lead; `tools/merge_wave.sh clean`.

## Lead checks at the end (12 runs them)
- Clippy 0 warnings; `cargo test` 0 failed; `cargo build --profile play`.
- Pictures (one sheet with `tools/pic_sheet.py`): saddlebags open at the horse, boat hold open, noise rings on the minimap (`--noise-demo`), stalker eyes at night (`--spawn-zombie=stalker --hour=23`). Look at each.
- Stalker night FPS: `tools/perf_scenes.sh --set stalker --seconds 30`; average at least 20.
- Old save COPY loads (copy of the owner's save folder in the scratchpad; the real folder is untouched). Pure test `storage_save_` passes.
- Log helper mistakes in `docs/JESTER.md`.

## Owner choices and lead defaults (the play test tunes them in data)
1. Saddlebags and boat hold ship now, ungated (owner, 2026-12-05). Old players keep them. Numbers in data: saddlebags 6 slots / 30 kg, hold 8 slots / 60 kg (new). Hold: motor boat only (lead default).
2. Heavy salvage: `car_parts` and `fuel_can` (lead default; not checked by the owner). Walking speed x0.8 (`heavySpeedMul`). Not applied while riding or driving.
3. Noise rings: guns, car engine and horn, any zombie scream. 24 rings max, 6 s each (new).
4. Stalker: rare (night table weight 0.03, new), at most 1 alive (`maxAlive`, new), moves while not looked at, freezes inside `lookAwayDeg`, rushes within `rushRange` (new numbers in `special_zombies.json`).

## Known risks
- The stalker is the biggest task (06 + 05 + 11). If 11 cannot land cleanly in this round, ship 06 and 05 as data only and say so in STATUS. Do not ship a stalker that walks through walls.
- Wave 3 task 08 and task 10 both add a fn inside `rotland/src/app/test_flags/apply.rs` (a file of ~500 lines). Each adds only its own new fn and one call line in the apply list. Lead merges by hand if git conflicts.
- Heavy wiring (09) is in `frame_actors_move.rs` (356 lines, over the limit): one call line plus `heavy_carry_play.rs`.
- Eye glow depends on the skinned path reading vertex alpha like the static path (`lit.wgsl` lines 177 and 269). Verified only by a picture (12).
- Horse save: the new `bags` key is written by `rotland/src/horse_save.rs` (rotland side). The horse record shape in `game_world` must not change (its tests compare it).
- Boat E prompt not located by the scout. 08 finds it; if the boat hold needs a new boat prompt, 08 says so in Worker notes.
- Storage key in `open_trunk` is a string: a bare car id (unchanged), `"horse"`, or `"boat:<id>"`. Car code keeps working because the car key has no prefix. Any code that assumes `open_trunk` is a car must check the key first (08 greps `open_trunk`).
- Gun noise (`gun.rs:135-139`) and car noise (`frame_cars.rs:65`) run while the game is paused in places: 10 pushes rings only in the same place the noise is pushed (no extra timing rule).

## Done when
- Saddlebags open with E at a stopped, saddled horse; boat hold opens at the motor boat; both use the trunk screen with their own title; old save loads (test `storage_save_` and the COPY).
- Heavy items slow walking by `heavySpeedMul`, never zero; not while riding or driving (tests `heavy_`).
- Minimap shows rings for a gunshot, a car horn and a scream; the pool never exceeds the cap (tests `noise_ring_`).
- Stalker: in the night table only; capped; creeps and rushes (tests `stalker_`); eyes glow in a picture.
- Clippy clean; all tests pass; pictures and sheet taken; stalker FPS average at least 20.
