# Plan v1.2: boats and the horse

**DONE: v1.2 tagged 2026-12-03 (R49-R54).**

Agreed with the owner 2026-11-29 (R48 weekly review). Choices are in `docs/DECISIONS.md` (2026-11-29 rows). Rounds use the `round` skill; Haiku helpers write the code (Neon was stopped 2026-11-30). Code facts below come from the R48 Haiku scout (by reading, not by running): re-check a line before relying on it.

## What the player gets (owner's choices)
- **Rowing boats** wait at docks: free, slow, quiet. Usable on the lake, and on rivers where they are deep and wide enough.
- **Motor boat**: a later goal. Fast, needs fuel, its noise attracts zombies.
- **Horse**: tame a wild one in the plains or buy one at a settlement. It needs food. Mainly quiet travel.
- **Riding and fighting**: one-handed melee weapons and the pistol work from the saddle. You get off to use two-handed weapons.
- **Danger**: zombies can hurt the horse. Badly hurt, it throws you off and runs away. It can be healed. At 0 health it **dies for good**.

## Rounds
| Round | What it does | Done when |
|---|---|---|
| **R49 Rowing boats** | One shared "what is the player riding" answer (nothing / car / boat / horse) used by every check that reads `driven_car_id` today. Rowing boat: floats, rows, turns, stops at shores, docks and posts. Sit + row animation, get in and out (dock, beach, water), chase camera, boats at the docks, saved where you leave them. Nobody swims or drowns while seated. Test flag `--boat=` in wave 1. | Test run: dock -> row -> other shore -> get out. Old save loads. Pictures |
| **R50 Motor boat + water places** | Motor boat as a goal (find it, repair it, fuel it), engine noise reaches zombies, health and repair. Lake places worth a trip (island, wrecks, loot). River boats: first measure depth, width and bridge clearance; place boats only on stretches that pass. | Motor noise wakes zombies in a test; island loot; a river trip or a written reason why not |
| **R51 The horse** | Detailed horse model + rig (its own rig, checked against `ANIMAL_CONTRACT.md`), 3-4 coats, clips: idle, graze, walk, trot, gallop, rear, hurt, die. Wild herds in the plains. Taming: slow approach + food. Test flag `--horse=` in wave 1. | Filmstrips approved; tame a wild horse in a test run |
| **R52 Riding** | Saddle + mount/dismount, gaits with stamina, slopes and shallow water, riding camera, feeding, name, whistle, buying at a settlement, map marker, its own save section. Team and dog keep up like with the car. | Ride camp -> town in a test run; save and load keeps the horse |
| **R53 Danger + saddle fighting** | Zombies target and hurt the horse; it throws you off and flees when badly hurt; healing; death for good. One-handed melee + pistol on the upper body over the riding pose. | Tests for damage, throw, flee, heal, death; pictures of both weapons |
| **R54 Polish + play test** | Owner's play test fixes, graphics presets (the setting exists but does nothing), long-file splits, then tag v1.2. | Owner says it's good |

## Known traps
1. **Swimming ignores height on the lake** (`frame_sim_player.rs` `step_water`, `lake/layout.rs` `zone_at`): a seated player over deep water counts as swimming and would drown. Docks are exempt (`swimming.rs`); riders need the same. Fishing rejects deep water too.
2. **About 25 places read `driven_car_id`**; there is no shared player flag. Do this first in R49, or boats and the horse both copy it. Reading the code, the gun-fire and melee paths have no car check, so firing from the car seat may work today. Prove it in a run before changing it.
3. **Car noise is made but nothing reads it** (`CarFrame.noise_events`). The motor boat needs a new link to the zombies' hearing. Also linking the car changes how the game feels: **ask the owner first**.
4. **No floating body exists**; the car is a wheel-ray body. Lake level is one constant; river level changes along the river. Rivers are about 0.8 m deep at the centre, 6-16 m wide, and no link to the lake was found. Bridge clearance has never been checked.
5. **Two-handed lists disagree**: `weapons.json` `twoHanded` is not read, `humanoid/src/weapon.rs` has its own shorter list (7 weapons differ). Fixing it changes how those weapons are held, so check pictures. R53 needs one correct list.
6. **Wild animals are not saved**, so a tamed horse needs its own save section (copy the dog's). Zombies only target the player; cars and teammates have separate damage passes (`frame_sim_actors.rs`, `frame_team.rs`).
7. Zombies have no water rule and walk along the lake bed. Decide in R49 what they do near a boat.

## Facts from R51 (for R52, R53, R54)
- **Horse data**: `data/horse.json` (taming, speeds, scare, follow; `game_world/src/horses/config.rs` `HorseConfig::from_repo`). Herd motion: `data/horse_herds.json` (`game_world/src/horse_herds/mod.rs` `HerdStepConfig::from_repo`). Herd placement: `world/src/horse_spots.rs` (`herd_spots_near`, `HerdPlaceConfig`), deterministic from the seed, plains only.
- **Saddle bone**: `tools/blender/animals/horse_rig.py` adds a `saddle` bone on `spine` (plus the 23 contract bones). It is listed in `docs/ANIMAL_CONTRACT.md` and is in `skins[0].joints` of all 4 horse models (the clip tests check it).
- **Tamed horse movement**: `game_world/src/horses/follow.rs` `follow_step` (target = 3.5 m from the player on the player-to-horse line; turns with `turn_towards`); `rotland/src/horse_tame_play/follow.rs` `step_tamed`, `free_spot`, `slide_xz`. Feet are set to the terrain height each frame (`HorseFrame.ground`); the physics mover only handles walls.
- **Clips and drawing**: `rotland/src/horse_view/clips.rs` (`pick_clip`, `clip_time`), `blend.rs` (clip blending), `sim.rs` `DrawHorse`. Rest pose when a model has no clip.
- **Save**: `systems.extra["horses"]` via `rotland/src/horse_save.rs` (`to_extra`, `restore`) over `game_world/src/horses/save.rs` (`to_save`, `from_save`, `HORSE_SAVE_ID`). Tamed wild ids are kept so a tamed horse never spawns wild again. Old saves load with 0 horses.
- **Scripted real-input runs**: `engine/src/input.rs` `script_hold`, `script_press`, `script_release_all`; `engine/src/app.rs` `Game::script_input` (called before `update`). Runs: `rotland/src/horse_tame_play/run.rs` (`--horse=tame`, `--horse=home`), `scare_drive.rs` + `scare_run.rs` (`--horse=scare`). Only these runs call it.
- **Known limits**: no riding (R52); zombies do not hurt horses (R53); wild horses are not blocked by trees, rocks, fences or cars (`horse_view/blocked.rs` covers water, buildings, towns, camp walls only); one tamed horse only; test pose `--horse=clips` shows one-shot clips frozen at their last frame.

## Rules that stay
Detail first, average FPS at least 20 in the changed area. No sounds (the owner adds their own). Never write to real save folders. Heavy commands under `flock /tmp/rotland-heavy.lock`. Never `pkill -f`. Only `main` remains after each round.
