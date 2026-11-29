# R49 common: rowing boats on the lake

Setup and lead loop: `tasks/LEAD.md`. Round plan: `tasks/R49-round.md`. Style: `tasks/R47-common.md`. Plan: `docs/PLAN_1.2.md` (R49 row, "Known traps"). Decision row: `docs/DECISIONS.md` (2026-11-29, Rowing boats).

## Goal
The player gets a free rowing boat at the lake docks. It is slow, quiet and floats. The player gets in and out with the interact key, rows, turns, and stops at the shores, docks and posts. Nobody swims while seated. Zombies wade knee-deep water. First, one shared answer to "what is the player riding" replaces the `driven_car_id` checks, so the horse (R51-53) can join later. Rivers are NOT in R49 (R50).

## Owner choices (decided 2026-11-29, do not ask again)
- One shared answer `game_player::Riding` = `None | Car(id) | Boat(id) | Horse(id)` (Horse unused yet). Every reader of `driven_car_id` or `driven_car()` uses it.
- Rowing boat: free, slow (about 2.5 m/s cruise), quiet (no noise events), floats at lake level. Rows forward and back, turns, stops at shores (too shallow), docks and posts (solid).
- Get in: interact key near a boat (from a dock, the beach, or shallow water). Get out: the nearest dock or dry spot within about 3 m; if none, into the water beside the boat.
- Sit + row pose (humanoid), chase camera lower than the car's.
- Boats at the existing lake docks, saved where the player leaves them. Old saves load: the field is optional, default = dock spots.
- Nobody swims or drowns while seated (swimming exemption).
- Zombies wade knee-deep water and can grab the player near the shore, but stop where it is deep.
- Weapons in the boat: pistol and one-handed melee work (rowing stops while aiming or swinging). Two-handed weapons need the player out.
- Every new number goes in `data/boats.json` (owned by R49-04 only). Model: detailed wooden rowing boat via Blender, no plain boxes.

## Facts (scout 2026-11-29, read in the code, NOT run; re-check the line before relying on it)
- `driven_car_id` readers (non-test): 22 lines in 8 files, plus 4 `driven_car()` calls. Full list in `R49-02`. Tests: `game/tests/all/vehicles_tests.rs` (9 lines).
- Melee swing is NOT gated by the car: `rotland/src/app/frame_actors_combat.rs:14-22` (`step_melee_and_respawn` has no `in_car`), called at `frame_actors.rs:167`. Gun fire is NOT gated either: `rotland/src/app/frame_world/gun.rs:23` (`in_car` only turns reload off, `:31`). Guard (`frame_actors_combat.rs:168`), throw and bow (`:231`, `:256`) ARE blocked in the car. So by reading, pistol and melee already work in a car. Proof by run: R49-07.
- Deep water (the swim rule) is decided by distance from shore, not depth. `world/src/lake/layout.rs:188` `zone_at`: Land beyond `beachWidth` 14 m, Beach 0-14 m, Shallow 0-12 m out (`shallowWidth` 12), Deep beyond 12 m. `layout.rs:169-185` `depth_at` uses a different formula (`fraction = d / r_shore`, depth = smoothstep(fraction) * `maxDepth` 8). By hand from that formula: about 0.05-0.08 m at 12 m from shore, about 0.5 m at 40 m, about 1.2-1.4 m at 70 m. So the "Deep" swim zone starts in water a few cm deep. Boat stop and zombie wade MUST use `depth_at` (R49-04 and R49-05 test this).
- Swim consumers: `rotland/src/app/frame_sim_player.rs:104-146` (`step_water`: zone `:118`, `on_dock` `:119`, `evaluate_water` `:128`, sets `play.water.in_deep` `:145`, `in_deep_water` `:147`); `game_player/src/swimming.rs:114` `is_on_dock`, `:143` `evaluate_water` (Deep branch `disarm_weapons: true` at `:202`); `game_player/src/fishing/mod.rs:21`; `rotland/src/app/frame_water.rs:72-74` (hand stowing), `:96`, `:119`, `:158` (warning); `game_player/src/swim_hands.rs:29`; `rotland/src/app/render_frame.rs:241` (`pose.swimming`); `rotland/src/app/state.rs:221`; `game_player/src/player.rs:161` `apply_water_movement`.
- Lake docks: `data/lake.json` `docks` (count 3, width 4.0, length 20.0, deckHeight 0.4). `world/src/lake/generate.rs:95-129` `generate_docks`: start = shore + 2 m inward (`:121`), deck_y = water + 0.4 (`:124`). `world/src/lake/types.rs:15` `Dock { start, end, yaw, deck_y }`. Dock footprint test: `is_on_dock` (`swimming.rs:114`, edge pad 0.5, end pad 1.0).
- Posts: the dock model has 4 pilings to -3 m (`tools/blender/props/dock_section.py:34-39`). They are visual only. No post collider exists; the solid rule uses the dock footprint.
- Water level: `world/src/lake/layout.rs:18` `water_level`; `data/lake.json` `waterLevelAboveShore` 0.3, `boatDraft` 0.18 (existing, reused for float height; do not copy it into boats.json).
- Existing static boat: `world/src/lake/place.rs:76-82` puts a `rowboat` prop at dock.end + 6 m sideways, y = water - boatDraft. It has a collider (`tools/blender/props/rowboat.py:148`). `rowboat_flipped` (beach, `place.rs:20`) stays. `world/src/lake/tests.rs:636-709` tests the static rowboat. R49-06a replaces the moored `rowboat` with the new boat.
- Zombies: `game_zombie/src/zombie/brain.rs:26` `BrainInput`, `:44` `world: &PhysicsWorld`. Steering `game_zombie/src/zombie/steering.rs:126` `follow` (feeler rays only). `KNEE_HEIGHT` = 0.5 at `steering.rs:13`. `walk_to` at `brain_actions.rs:295`. Built at `rotland/src/zombies/mod.rs:228`, `update_full` at `:140`, called from `rotland/src/app/frame_sim_zombies.rs:48`. `game_zombie` depends on `world` (`Cargo.toml:10`), so `LakeLayout` is usable there.
- Two-handed: `data/weapons.json` `twoHanded` is true on 15 weapons (bat, axe, shotgun, rifle, ak47, army_rifle, smg, crowbar, katana, spear, hammer, fire_axe, bow, hunting_rifle, crossbow). No Rust code reads the field. `humanoid/src/weapon.rs:48-50` `TWO_HANDED_WEAPONS` has 8 names; `is_two_handed` at `:53`; used by `humanoid/src/animator.rs:176`. 7 differ: army_rifle, spear, hammer, fire_axe, bow, hunting_rifle, crossbow.
- Melee start: `game_world/src/melee.rs:106` `try_start`; `rotland/src/combat.rs:155`; bash `rotland/src/combat_bash.rs:17`.
- Car seat pose: `humanoid/src/car_anim.rs:18` `CAR_SIT_DRIVE_CLIP`, `:109` `seat_world`; `data/car_anim.json` `seatOffset`; clip source `tools/blender/characters/poses_car.py:208-213`. Car render branch: `rotland/src/app/render_frame.rs:190-215`.
- Camera: `game/src/camera_rig.rs:52` `CameraRig`; the car chase camera is `game::CarCamera` (`rotland/src/app/state.rs:166`, used by `frame_cars.rs:25`, `frame_sim_actors.rs:160`).
- Get in/out: `rotland/src/app/frame_actors_move.rs` `drive_or_exit_car` (E key = `ui.keys.interact`); car prompt `rotland/src/app/frame_world/car_interact.rs:11-85`; enter/exit logic `game_player/src/vehicles/manager.rs` `try_enter` (3.5 m, facing check) and `exit`. `car.rs:117` `set_driven`, `:160` `exit_left_local`.
- Save: `rotland/src/app/save_load.rs:49-56` writes `systems.extra` keys ("cars", "dog", "street_herds", "metro_radio"); `start_world.rs:218` loads "cars", `:233` loads "street_herds" (the pattern to copy). New key: `"boats"`.
- Test flags: `rotland/src/app/test_flags/mod.rs` (module list `:3-16`, `TestFlags` `:31`, `metro` field `:45`, `from_args` `:70`). Metro spots: `rotland/src/app/metro_flags.rs:51` `MetroSpot`, `:398` `metro_pose`. F1 dev panel: `rotland/src/dev_panel/metro_spots.rs:13` `NEW_HALDEN_BUTTONS`; the lake row `rotland/src/dev_panel/mod.rs:221`.
- Perf: `tools/perf_scenes.sh` sets at `:71-77`, scene args at `:136-144` (`case "$scene"`). No lake scene yet.
- Blender pattern: `tools/blender/build_r46b_models.py` (groups + NAMES + "R46B BUILD OK"). Models: `assets/models.pack` is git-ignored (`.gitignore:4`).

## Shared names (every task uses these exactly)
- Test flag: `--boat=dock|rowing|shore|getout|wade` (R49-01 adds it; `dock` = on the dock deck at the end of dock 1; `rowing` = on the water beside dock 1's boat spot; `shore` = dry beach 3 m from the water; `getout` = standing on the dock, a boat beside it, the player is then expected to press E; `wade` = shallow water 6 m out, depth about knee high). Only R49-06b makes `rowing` and `getout` seat or unseat.
- `game_player::Riding` (R49-02): `None`, `Car(String)`, `Boat(String)`, `Horse(String)`. Methods: `car_id() -> Option<&str>`, `boat_id() -> Option<&str>`, `is_none()`.
- Boat model name: `rowing_boat` (R49-03). Not `rowboat`.
- Save key: `systems.extra["boats"]` (R49-06a). Missing key = default dock spots.
- Config file: `data/boats.json` (R49-04 writes it, nobody else edits it).
- Module homes: `game_player/src/riding.rs` (02), `game_player/src/riding_water.rs` (05), `game_player/src/boats/` (04), `game_zombie/src/zombie/water_rule.rs` (05), `rotland/src/app/test_flags/boat.rs` (01), `rotland/src/boat_*.rs` (06a, 06b).

## data/boats.json keys (R49-04 writes; values are Claude defaults unless marked; every value gets a `_why` line)
| Key | Value (start) | Source |
|---|---|---|
| `cruiseSpeedMps` | 2.5 | owner (about 2.5 m/s) |
| `turnRateDegPerSec` | 40 | new |
| `accelMps2`, `brakeMps2` | 1.2, 2.0 | new |
| `reverseSpeedMps` | 1.0 | new |
| `hullHalfWidthM`, `hullHalfLengthM` | 0.7, 2.0 | new (from the model, R49-03) |
| `minWaterDepthM` | 0.6 | new (stop where `depth_at` is under this; R49-04 test prints the real distance) |
| `getInRangeM` | 2.5 | new |
| `getOutRangeM` | 3.0 | owner (about 3 m) |
| `seatOffsetM` | [0.0, 0.5, 0.0] | new (local to the boat) |
| `chaseCamDistanceM`, `chaseCamHeightM` | 4.0, 1.6 | new (lower than the car: `vehicles.json` is the car, not the camera) |
| `noiseRadiusM` | 0 | owner (quiet) |
| `zombieWade.maxDepthM` | 0.5 | `steering.rs:13` `KNEE_HEIGHT` |
| `zombieWade.grabReachM` | 1.5 | new (the zombie can hit a seated or standing player from the water edge) |
| `dockSpotSideM` | 6.0 | `place.rs:78` old moored boat distance |

## Lead shared lines (`*/src/lib.rs`, `mod` lines, `state.rs`)
- Module lines (`game_player/src/lib.rs`, `game_zombie/src/lib.rs`, `game/src/lib.rs`, `game/tests/all/main.rs`, `world/src/lake/mod.rs`): the worker writes the exact line in `## Worker notes`, may add it locally to run the gate, then reverts it. The lead adds them at merge.
- `rotland/src/app/state.rs`: R49-02 adds ONE field `pub riding: game_player::Riding` to `ActorsState` (the struct derives `Default`, so no init changes). R49-06a adds `pub boats`. No other task touches `state.rs`.
- `docs/*`: the lead writes `STATUS.md` and `DECISIONS.md` rows. R49-07 may edit `docs/CODEMAP.md` only.

## Rules every R49 worker follows
- Read `AGENTS.md`, `tasks/LEAD.md`, this file and your task file. Open only the files your task names. Find code by grep, not by old line numbers.
- Check `git log --oneline -1` shows the commit the brief names (or later). If not, `git merge --ff-only origin/main` on your branch.
- Edit ONLY the files in your task's `Files:` line. A shared file (above) gets only the lines named here.
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing (ends `QUICK: PASS`). Full `tools/gate.sh --task tasks/<your task>.md` before committing (last line `GATE: PASS`). Never run `cargo` or the game outside the gate, except the picture runs your task names. Every cargo or game command runs under `flock /tmp/rotland-heavy.lock`.
- Do NOT set `CARGO_TARGET_DIR`. Run `tools/seed_target.sh` once in a new worktree first.
- Source tags: every number in Rust gets `// data: boats.json <key>` or `// new: DECISIONS 2026-11-29 (why)`. Data numbers go in `data/boats.json` (R49-04 only). Put the DECISIONS row text you need in Worker notes.
- Files under about 300 lines. Pure logic in library crates with unit tests (`game/tests/all/<name>.rs`, one test program per crate: add `mod <name>;` to `game/tests/all/main.rs` via the lead).
- No sounds. The owner removed all sounds 2026-11-22. Never add one. Boats are quiet.
- Game runs (pictures or stats): copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into your worktree's `assets/` first, run with `ROTLAND_REPO=$PWD`, and ALWAYS pass `--save-dir=/tmp/r49-saves`. Never write to the owner's real save folders.
- Pictures: `flock /tmp/rotland-heavy.lock cargo build --profile play`, then `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r49-saves --boat=<flag> --shot=/tmp/r49-pics/<name>.png`. Pack with `python3 tools/pic_sheet.py <dir>/sheet.jpg <dir>`. LOOK at every picture before you report.
- Never `pkill -f`. Never `git add -A` or `commit -a`: `git add <your files>` only.
- When done: commit once on your own task branch (never push, never touch `main`). Fill `## Worker notes` (what changed, shared lines, how to see it, open questions). Do not write your own claim of PASS; the gate writes `## Gate report`.
- Ambiguous? Write the question under `## Worker notes` and choose the simplest option that matches the existing code.

## Save and safety
- Scratch saves only: `--save-dir=/tmp/r49-saves`. One game window at a time (flock).
- Clippy clean: `cargo clippy --all-targets` shows 0 warnings (the gate checks).
- Ground stays green: no terrain or grass palette changes in R49.
- Muted runs: scripted runs are muted (AGENTS).

## Checks the lead runs at the end (after R49-07)
`tools/merge_wave.sh check`, one `cargo build --profile play`, `cargo run --release -p baker` on main (bakes `rowing_boat` into `assets/models.pack`), the round pictures as one sheet, FPS of the changed scene (`tools/perf_scenes.sh --set lake` from R49-07; average at least 20, 1% low is information only). The owner's real check is `tools/owner_fps.sh` (logged in `docs/OWNER_FPS.md`).

## Worker notes
