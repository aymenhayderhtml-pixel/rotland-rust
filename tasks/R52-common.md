# R52 common: riding (saddle, gaits, obstacles, care, map)

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.2.md` (R52 row). Decisions: `docs/DECISIONS.md` (2026-12-02 R52 row). Previous round: `tasks/R51-common.md`.

## Owner choices (locked, 2026-12-02)
- **Controls, hold keys like on foot**: W = trot, W + Shift = gallop (uses horse stamina), W + C = walk, release W = stop, A/D = turn. C is crouch on foot (`game/src/input.rs:38`), Shift is sprint (`:36`). Use `keys.movement.*` in code and in scripted runs, never hard-coded keys.
- **Obstacles**: the ridden horse AND wild herds are blocked by trees, rocks, fences and cars, using the SAME colliders as the drawn models. Water, buildings and towns are already blocked (`horse_view/blocked.rs:8`). Gallop at 9 m/s must not tunnel through a thin fence.
- **Weapons while riding**: none (no fire, aim, melee, throw, reload). Items may be used. R53 adds one-handed melee and the pistol.
- R51 was played and is good. No R51 bugs to fix in R52.

## Lead defaults (technical; numbers go to data, see below)
- **Mount**: E within `mountRangeM` = 2.5 m of the tamed horse, horse saddled, horse speed <= 1.6 m/s. Takes 1.0 s (`ride_mount` clip). E while riding = dismount, allowed at <= 4.0 m/s (trot). At gallop: toast "Slow down first". Dismount takes 1.2 s; the player lands 1.0 m to the horse's left.
- **Gaits** (horse speeds from `data/horse.json`): idle 0, walk 1.6, trot 4.0, gallop 9.0 m/s. **Stamina** 0-100 (horse): gallop drains 10/s; trot holds; walk regains 6/s; idle 12/s. Starting a gallop needs 20 (else trot); a running gallop continues until stamina is 0, then falls to trot until it is back to 20. A full gallop from 100 lasts 10 s.
- **Slopes**: speed x clamp(1 - uphill_deg / 45, 0.5, 1.0). Slopes steeper than 35 deg block the horse.
- **Shallow water**: depth = `rivers.water_at` surface minus ground (or `lake depth_at`). Depth <= 0.6 m: speed x 0.6. Deeper: blocked for the horse, so the rider never swims (trap 2).
- **Riding camera**: 4.5 m back, 2.4 m up, aimed at a point 1.6 m above the horse's back. Same pattern as `boat_ride.rs:chase_camera_for`.
- **Saddle**: separate rigid mesh `horse_saddle` (not in the skin) drawn each frame at the `saddle` joint matrix. Shown only when `saddled`. Saddling: E at a stopped horse with a `saddle` item, 1.0 s.
- **Rider pose**: 6 player clips (`ride_idle`, `ride_walk`, `ride_trot`, `ride_gallop`, `ride_mount`, `ride_dismount`), 60 fps. The rider's pelvis sits at the saddle joint plus `riderSeatOffsetM` (data).
- **Feeding (care)**: horse `fed` 0-100, starts 70 when tamed, falls 1 per 30 s, gallop adds 0.5/s. Below 30 = hungry: no gallop. Feed with `apple` (+25), `carrot` (+25), `wheat` (+15) by E when standing near the horse with food in the bag and `fed < 100` (else E keeps toggling follow/stay, as now).
- **Name**: 8 names in `data/horse_care.json`; the dealer's horse gets one by seed. No typing.
- **Whistle**: H (free outside a car; the horn is H only inside a car, `frame_actors_move.rs:61`). The tamed horse trots to the player and stops `followDistanceM` away. Cooldown 8 s.
- **Buy**: a horse dealer NPC at one town (its gun-shop lot, `data/towns.json` spot). Price in `data/horse_care.json` (default horse $250, saddle $40, new). One horse at a time (like the dog breeder, `game_world/src/dogs/manager.rs:163`). Dealer sells the saddle as a `saddle` item.
- **Team and dog**: no car-specific or horse-specific follow code exists (grep found none). They keep up only by the existing out-of-view teleports: companions 45 m (`data/companions.json` teleportDistance, `game_camp/src/guild/companion/tick.rs:116-134`), dog 60 m (`data/dog.json`). At 9 m/s they teleport often. Decide in R52-07 by a run and report it.
- **Map**: the owned horse is a glyph on the mini-map and the full map (like the rowing boat line, `rotland/src/app/minimap_draw.rs:265`). Shown even when the horse is out of the loaded chunks.
- **Save**: extend `HorseRecord` (`game_world/src/horses/save.rs:14`) with serde-default fields `saddled` (false) and `fed` (70). No new key. Old R51 saves load with no saddle and `fed` 70. The rider is NOT saved: a load stands the player beside the horse.
- **Solids for horses** (wild AND ridden): move with the physics capsule mover (`CharacterMover::move_and_slide`, `physics/src/mover.rs`), the same as the tamed horse now. Wild herds get sub-steps of 0.25 m, so a 0.15 m-per-frame gallop cannot skip a 0.1 m fence. A point grid is rejected: a point test misses a thin rail. (Zombies use a cell grid from `game_zombie/src/flowfield_scan.rs:104`; it is private and not reused.)

## Facts checked (file:line; re-check before relying on one)
- `game_player/src/riding.rs`: `Riding::Horse(String)` exists, unused. `actors.riding` is set by boat code only.
- `rotland/src/horse_view/blocked.rs:8` `blocked_at`: water, indoors, towns, city, clear zone, metro. No trees, rocks, fences, cars.
- `rotland/src/horse_tame_play/follow.rs:56` `free_spot`; `:133` `horse_mover` (capsule 0.6 m radius, 1.6 m high); `:176` `step_tamed` (returns early when not `on_surface`).
- `game_world/src/horses/follow.rs` `follow_step`: tamed horse wish, catch-up teleport past 65 m out of view.
- `game_world/src/horse_herds/motion.rs:54` `step_move_avoiding_blocked`, `herd.rs:177`: herds steer around a 2D `blocked(x, z)` closure. Ask: is a physics answer cheap enough per horse per frame? Cache it.
- `physics/src/world.rs:330` `raycast` (ground and props). Props: `rotland/src/streaming_metro.rs:23` `shapes_of` (colliders from the pack model), `:125` one collider per tree prop. Parked cars: `rotland/src/car_solid.rs` (static boxes).
- `game_zombie/src/lib.rs:7` `mod flowfield_scan;` is PRIVATE. Do not edit `lib.rs` (lead only). Copy the constants.
- `tools/blender/animals/horse_rig.py:18` has the `saddle` bone. `tools/blender/animals/horse_mesh.py:757-759` has only a 2-tri hidden marker: NO saddle geometry yet.
- `tools/blender/animals/horse_mesh.py` 849 lines and `build_horse.py` 654 lines: over the ~300 rule. Put new saddle code in NEW files.
- `tools/blender/animals/build_horse.py:50` FPS = 60 (`fps_base` 1.0). `tools/blender/characters/build_characters.py:43` is `FPS = 30`. The R51 notes said 24 fps: UNVERIFIED. The helper must measure every baked clip length (1.25x fault check).
- `tools/blender/characters/poses_car.py` header: thigh X positive = forward; shin X negative = knee bends back; forearm X positive = elbow forward. Use these signs in `poses_ride.py`.
- `humanoid/src/car_anim.rs:109` `seat_world`, `:176` `set_sit_clip`; `humanoid/src/boat_anim.rs` names the boat clips.
- `rotland/src/boat_ride.rs:37` `rower_controls`, `:105` `exit_position`, `:252` `chase_camera_for`.
- `game_player/src/player.rs:112` `stamina` (player's own, separate from the horse's).
- `game_player/src/riding_water.rs:38` `swim_zone_for_seated(zone, seated_in_boat: bool)`: BOAT-only flag. The horse needs its own answer or a generalised one (trap 2).
- `world/src/rivers/mod.rs:160` `water_at` returns the water SURFACE height (`Option<f32>`). `world/src/lake/layout.rs:189` `depth_at` returns depth below the lake surface.
- `rotland/src/app/frame_world/horse_interact.rs` (`TAMED_REACH_M` 2.5): returns at once when `actors.riding` is not `None`. E toggles follow/stay for the tamed horse.
- `rotland/src/app/frame_world/npc_prompts.rs:38-60`: the dog breeder pattern (`[E] Buy...`, toast). `world/src/towns/mod.rs:175` `shopkeeper_spawn`; `data/towns.json:146` `shopkeeper` spot.
- `game/src/keybinds/actions.rs`: `interact` = E (`:77-81`). No `KeyH` binding.
- `rotland/src/app/minimap.rs:74` `boat_marks`, `:98-100` `MinimapShapes.boats`; `rotland/src/app/minimap_draw.rs:265`. `game_camp/src/map/markers.rs:13` `MapMarkerKind` (Camp, Building, Bounty, Death, Waypoint): no horse kind.
- `rotland/src/horse_save.rs` `to_extra` / `restore`; `game_world/src/horses/save.rs:67` `to_save`, `:76` `from_save`.
- `rotland/src/horse_view.rs:50` `FIRST_HORSE_ID`, `:59` `HorseView`, `:170` `pose` (joint matrices, for the saddle).
- NO stable, corral or paddock model exists (grep of `tools/blender` and `data` found none). The dealer's paddock needs art or a reuse of an existing fence model: UNVERIFIED which fence model is solid.

## Traps (read before your task)
1. `horse_interact.rs` returns at once while riding. Mount must be its own check, placed before it.
2. `riding_water.rs` takes a boat-only flag. Generalise it (one answer `seated_on_mount`), with a test that a rider on a horse over deep water is not swimming.
3. `frame_horses.rs` sets `on_surface` false while in a boat. The ridden horse must NOT freeze (it uses the rider's motion, not `step_tamed`).
4. The tamed horse's `TamedHorse` is the same struct when ridden. Do not add a `HorseMode` variant (it would change saves). Use a `mounted` flag on `HorseSim`.
5. A 9 m/s horse at 60 Hz moves 0.15 m per frame. Sub-divide. Test with a 0.1 m fence, not only a tree.
6. Trees felled by an axe are removed from physics (`streaming.rs:282`). The horse's solids must read the live physics world, not a copy made at load.
7. Scripted runs: `engine::Input::script_hold(keys.movement.move_forward, _)` etc. The W + Shift + C plan must use the bound keys.
8. The rider pose clips must be 60 fps and their lengths measured in the baked pack. Do not trust a header.
9. Every new number: `// data: horse_ride.json <key>` (or `horse_care.json`, `horse_solids.json`), or `// new: DECISIONS 2026-12-02 (why)`.

## Shared names & signatures (parallel tasks must match EXACTLY)
`game_world/src/horses/ride.rs` [R52-02] (pure):
- `pub enum Gait { Idle, Walk, Trot, Gallop }` with `pub fn clip(self) -> &'static str` ("idle", "walk", "trot", "gallop").
- `pub struct RideConfig` (`from_repo() -> Result<Self, String>`, `Default`, camelCase from `data/horse_ride.json`).
- `pub struct RideState { pub stamina: f32, pub gait: Gait }` (`Default`: stamina 100, Idle).
- `pub fn gait_from_keys(forward: bool, sprint: bool, walk: bool) -> Gait`: `forward && walk` = Walk; `forward && sprint` = Gallop; `forward` = Trot; else Idle. (Walk wins when W + C and Shift are both held.)
- `pub fn step_gait(state: &mut RideState, wanted: Gait, dt: f32, cfg: &RideConfig) -> Gait` (returns the gait actually used; gallop refused under 20 stamina).
- `pub fn speed_for(gait: Gait, cfg: &RideConfig) -> f32`; `pub fn slope_factor(uphill_deg: f32, cfg: &RideConfig) -> Option<f32>` (None = too steep); `pub fn water_factor(depth_m: f32, cfg: &RideConfig) -> Option<f32>` (None = too deep).
- `pub fn mount_check(horse_speed: f32, dist_m: f32, saddled: bool, cfg: &RideConfig) -> Result<(), &'static str>`; `pub fn dismount_check(horse_speed: f32, cfg: &RideConfig) -> Result<(), &'static str>`.

`game_world/src/horses/care.rs` [R52-06] (pure):
- `pub struct CareConfig` (`from_repo`, `Default`, from `data/horse_care.json`): names, prices, food values, whistle cooldown, hungry limit.
- `pub struct HorseCare { pub fed: f32, pub saddled: bool, pub name: String }`.
- `pub fn tick_fed(care: &mut HorseCare, dt: f32, galloping: bool, cfg: &CareConfig)`.
- `pub fn try_feed(care: &mut HorseCare, bag: &mut Inventory, cfg: &CareConfig) -> Result<String, &'static str>`; `pub fn try_saddle(care: &mut HorseCare, bag: &mut Inventory) -> Result<String, &'static str>`.
- `pub fn whistle_ready(cooldown_s: f32) -> bool`; `pub fn pick_name(seed: u64, cfg: &CareConfig) -> String`; `pub fn buy_horse(wallet: &mut Wallet, has_horse: bool, cfg: &CareConfig) -> Result<(), String>`.
- Save: `HorseRecord` gains `#[serde(default)] pub fed: f32` (70.0 via a named default fn) and `#[serde(default)] pub saddled: bool`.

`game_world/src/horse_herds/` [R52-05] (signature change, every caller updated):
- `step_herds(..., physics: &PhysicsWorld, body: &CharacterMover) -> Vec<u64>` (the R51 arguments stay in the same order, the two new ones go last). Wild horses move by `CharacterMover::move_and_slide` in sub-steps (`data/horse_solids.json` `subStepM` 0.25, `stuckFraction` 0.5, `stuckSteerSec` 1.0).
- Ridden and tamed horses use `horse_tame_play/follow.rs` `horse_mover()` (the same body).
- Data: `data/horse_solids.json` (R52-05 owns it).

`humanoid/src/ride_anim.rs` [R52-04]:
- `pub const RIDE_IDLE_CLIP: &str = "ride_idle";` (and `RIDE_WALK`, `RIDE_TROT`, `RIDE_GALLOP`, `RIDE_MOUNT`, `RIDE_DISMOUNT`, same pattern).
- `pub fn ride_clip_for(gait_clip: &str) -> &'static str` ("walk" -> `RIDE_WALK`, etc.; anything else -> `RIDE_IDLE_CLIP`).

`rotland/src/app/test_flags/horse.rs` [R52-01]: `HORSE_FLAG_NAMES = "herd|coats|clips|approach|feed|follow|stay|tame|home|scare|ride|mount|gaits|solid|care"`. `--horse-gait=idle|walk|trot|gallop` and `--horse-cam=side|front|back` (parse only in W1).

## Rules for R52 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md` in the FOREGROUND. `--quick` while fixing. Never run `cargo` or the game outside the gate unless your task says so.
- Shared files (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `game/tests/all/main.rs`, `game_world/src/horses/mod.rs`, `humanoid/src/lib.rs`, `Cargo.toml`) belong to the lead: revert them before commit; list the exact lines in `## Worker notes`.
- Every non-exempt number in `world/`, `game_world/`, `game/`, `humanoid/` and `rotland/` gets a source tag.
- Commit once to your own branch (`git add <your files>`); never push; never touch `main`, `.commandcode/`, `model`.
- Tests must be able to FAIL. Show the failing case first (one line in Worker notes). A contact test does not prove a pose looks right: a picture is required for every pose task.
- Say which direction joints bend, in signed degrees (sign rules in `poses_car.py` header). Give times and distances in rules, not only in words.
- Look at every picture you take. Report what you saw, not what you expected.
- No sounds, ever. No monitors, no wakeups, no background waits: run one check at a time and end the turn when done.
