# R51 common: the horse (model, coats, clips, wild herds, taming)

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.2.md` (R51 row, trap 6). Decisions: `docs/DECISIONS.md` (2026-12-01 row).

## Owner choices (locked)
- Taming = one careful visit of about 1-2 minutes: crouch or walk slowly, feed it 3 times, a trust bar fills. Running or noise scares it off and lowers trust.
- Wild herds are COMMON: 3-5 horses each, and you see a herd on most trips through the plains.
- A tamed horse follows you; `E` switches follow/stay; it is saved. No riding yet (R52). No zombie damage to horses yet (R53). No sounds, ever.

## Lead defaults
- Model: one detailed low-poly horse mesh (~1.5 m at the withers, 2500-4000 tris, shaped parts, never plain boxes), 4 coats (`bay`, `chestnut`, `black`, `dapple`). Own rig keeping the 23 contract bone names + `saddle` bone on `spine` for R52.
- Clips: `idle` (2.0 s loop), `graze` (3.0 s loop), `walk` (1.0 s loop, 1.6 m/s), `trot` (0.7 s loop, 4.0 m/s), `gallop` (0.5 s loop, 9.0 m/s), `rear` (0.9 s once), `hurt` (0.5 s once), `die` (1.2 s once). 60 fps export (no 1.25x fault).
- Herds: plains only, deterministic from seed, never in water/buildings/towns/roads; graze, wander, flee together; throttled/skipped when far.
- Taming: trust 0-100 per horse, food = `apple`, `carrot`, `wheat`; `E` feeds within 2.5 m (6 s eat pause, then 14 s wait), 3 feeds + trust 100 to tame. Sprinting/loud noise/shots lower trust and trigger rear (if close) + flee.
- One tamed horse for now, saved as a list (`extra["horses"]`) + `tamed_wild_ids` so a tamed horse never spawns wild again. Old saves load with 0 horses. Catches up; teleports only behind/out of view. Wild horses can be shot (hurt/die, no drops); tamed horse takes no damage.
- `--horse=herd|coats|clips|approach|feed|follow|stay|tame` + F1 horse row. `tame` runs the real taming rules and prints `horse tame: PASS` or `FAIL`.

## Checked facts (file:line)
- `data/items.json:4` (`apple`), `:72` (`wheat`), `:76` (`carrot`). `data/budgets.json:8` (`"animals": 4000`).
- `data/world_layout.json:2-3`: plains only inside core (`core_radius` 2200 m, `blend_band` 400 m). `world/src/generator.rs:315` `biome(x,z)`, `:111` `indoors(x,z)`, `:290` `height(x,z)`.
- `world/src/roads/mod.rs:114` `distance_to_road`, `world/src/rivers/mod.rs:160` `water_at`, `world/src/lake/layout.rs:179` `shore_distance`, `world/src/settlement.rs:158` `SettlementGround::in_clear_zone`.
- `tools/blender/animals/build_wild.py:38` sets `scene.render.fps = FPS` (60) and `fps_base = 1.0`, avoiding the `tools/blender/characters/build_characters.py:43` 24-fps 1.25x bug.
- `tools/blender/palette.py:6-7`: Sheets A and B are frozen; `:76-77` have `horse_brown`, `horse_dark`; Sheet C (`:108-140`) has greys/whites/browns.
- `baker/src/skeleton.rs:13`: bakes `skin.joints()`; `engine/src/anim.rs:124` `Rig::joint_index`.
- `game_player/src/player.rs:7-9`: `WALK_SPEED=4.0`, `SPRINT_SPEED=7.0`, `CROUCH_SPEED=2.0`; `:109` `crouching`, `:110` `is_sprinting`, `:177` `horizontal_speed()`.
- `rotland/src/wildlife.rs:21` `FIRST_ANIMAL_ID = 1 << 32`, `:154` `Prey`; `rotland/src/app/frame_world/gun.rs:116` `c.noises`; `rotland/src/app/frame_sim.rs:24` `noises_scratch`.
- `rotland/src/app/frame_world.rs:107-113`: prompt chain (`read_focus -> car_block -> corpse_block -> fire_block -> world_block -> npc_block`).
- `rotland/src/dog_view.rs:22` `DogView`, `rotland_ui/src/hud/vitals.rs:333` `draw_dog_hud`, `save/src/file.rs:70` `systems.extra`.
- UNPROVEN: whether Blender glTF exports an unweighted `saddle` bone inside `skin.joints()` (R51-01 verifies and updates `docs/ANIMAL_CONTRACT.md`); exact plains FPS with herd in view (R51-07 measures).

## Shared names & signatures (parallel tasks must match EXACTLY)
`game_world/src/horses/` [R51-02]:
- `pub enum HorseCoat { Bay, Chestnut, Black, Dapple }` (`HorseCoat::model_name(&self) -> &'static str`: `"horse_bay"|"horse_chestnut"|"horse_black"|"horse_dapple"`, `label(&self)`).
- `pub enum HorseMode { Follow, Stay }` (`#[default] Follow`).
- `pub struct HorseConfig` (`from_repo() -> Result<Self, String>`, `Default`, camelCase JSON from `data/horse.json`).
- `pub struct TamedHorse { pub id: u64, pub wild_uid: Option<u64>, pub coat: HorseCoat, pub name: String, pub mode: HorseMode, pub position: Vec3, pub yaw: f32, pub clip: String, pub speed: f32 }`
- `pub struct WildTameState { pub trust: f32, pub feeds: u32, pub eat_timer: f32, pub feed_cooldown: f32, pub calm_trust: f32, pub spooked: bool, pub spook_timer: f32 }`
- `pub enum TameOutcome { None, Eating, Fed { trust: f32, feeds: u32 }, Tamed, Spooked { rear: bool, trust: f32 } }`
- Pure fns: `tame_tick(state: &mut WildTameState, horse_pos: Vec3, player_pos: Vec3, crouching: bool, sprinting: bool, speed: f32, noises: &[(Vec3, f32)], dt: f32, cfg: &HorseConfig) -> TameOutcome`; `try_feed(state: &mut WildTameState, dist: f32, bag: &mut Inventory, cfg: &HorseConfig) -> Result<String, &'static str>`; `follow_step(horse: &mut TamedHorse, player_pos: Vec3, camera_forward: Vec3, free_spot: &dyn Fn(Vec3) -> Option<Vec3>, cfg: &HorseConfig) -> Vec3` (LEAD FIXES 13).
- Save (`horses/save.rs`): `pub const HORSE_SAVE_ID: &str = "horses";`; `pub struct HorseSaveData { pub horses: Vec<HorseRecord>, pub tamed_wild_ids: Vec<u64> }`; `to_save(horses: &[TamedHorse], tamed_wild_ids: &[u64]) -> serde_json::Value`; `from_save(val: &serde_json::Value) -> HorseSaveData`.

`world/src/horse_spots.rs` [R51-03]:
- `pub struct HerdPlaceConfig` (`cell_size_m: 260.0, spawn_chance: 0.85, herd_min: 3, herd_max: 5, core_margin_m: 2400.0, sight_range_m: 110.0, road_pad_m: 10.0`).
- `pub struct HerdSpot { pub herd_uid: u64, pub center: Vec3, pub member_offsets: Vec<(u64, Vec3, u8)> }` (`u8` = coat index 0..4).
- `pub fn herd_spots_near(gen: &WorldGenerator, center_xz: Vec2, radius_m: f32, cfg: &HerdPlaceConfig) -> Vec<HerdSpot>`.
- `pub fn plains_trip_sight_rate(gen: &WorldGenerator, trips: usize, trip_len_m: f32, cfg: &HerdPlaceConfig) -> f32`.

`game_world/src/horse_herds/` [R51-03]:
- `pub struct HerdStepConfig` (`Default`, wired from `HorseConfig` in R51-06a), `pub struct WildHorse { pub id: u64, pub wild_uid: u64, pub herd_uid: u64, pub coat_idx: u8, pub position: Vec3, pub yaw: f32, pub health: Health, pub clip: String, ... }`, `pub struct HorseHerds`.
- `HorseHerds::step_herds(&mut self, dt: f32, player_pos: Vec3, player_crouch: bool, player_sprint: bool, player_speed: f32, noises: &[(Vec3, f32)], ground: &dyn Fn(f32, f32) -> f32)`.

`rotland` `--horse=` [R51-04]: `HORSE_FLAG_NAMES = "herd|coats|clips|approach|feed|follow|stay|tame"`, `pub enum HorseFlag`.

## Data keys (`data/horse.json`, R51-02 owns)
`foodItems: ["apple", "carrot", "wheat"]`, `feedsNeeded: 3`, `feedRangeM: 2.5`, `feedTrustGain: 25.0`, `eatSeconds: 6.0`, `feedCooldownSec: 14.0` (starts when eating ends), `calmTrustMax: 25.0`, `calmDownSec: 12.0`, `approachRangeM: 12.0`, `crouchTrustPerSec: 0.5`, `walkTrustPerSec: 0.35`, `sprintThresholdMps: 4.8`, `scareSprintRangeM: 16.0`, `loudNoiseMinRadiusM: 12.0`, `scareTrustLoss: 25.0`, `shotTrustLoss: 45.0`, `rearRangeM: 7.0`, `rearSeconds: 0.9`, `fleeSeconds: 6.0`, `walkSpeedMps: 1.6`, `trotSpeedMps: 4.0`, `gallopSpeedMps: 9.0`, `followDistanceM: 3.5`, `stopDistanceM: 1.2`, `catchUpDistanceM: 10.0`, `teleportDistanceM: 65.0`, `teleportBehindM: 6.0`, `activeRadiusM: 180.0`, `throttleRadiusM: 90.0`, `throttleStepSec: 0.25`, `maxHealth: 100.0`, `hudShowRangeM: 15.0`.

## LEAD FIXES (these win over the rest of this file and the task files)
1. **Visit time 1-2 minutes.** Trust = feeds (25 each) + calm time (at most `calmTrustMax` in total, tracked in `calm_trust`). By hand: crouching about 68 s, walking about 89 s. Tests must check that both take 60-120 s. Feeding is still allowed after the third feed, so a scared horse can always be won back.
2. **Walking is fine, running is not.** Normal walking is 4.0 m/s (`player.rs:7`). Scared by running = `sprinting && speed > sprintThresholdMps` (AND, so speed boosts don't turn walking into running). Calm = not sprinting. There is no `slowWalkMaxMps`.
3. **Noise:** scares when `radius >= loudNoiseMinRadiusM` and `dist <= radius`. There is no `scareNoiseRangeM`.
4. **One scare costs trust once.** A scare sets `spook_timer = fleeSeconds + calmDownSec`. While it runs, another scare only refreshes the timer and takes no more trust. At 0, `spooked` is cleared and feeding works again. Shared fn in `taming.rs`: `scare(state: &mut WildTameState, loss: f32, dist: f32, cfg: &HorseConfig) -> TameOutcome` (used by `tame_tick` and `apply_shot_scare`). For a shot, call `apply_shot_scare` BEFORE `tame_tick`, so the same shot's noise doesn't count twice.
5. **Herds [R51-03] expose exactly these** (06a and 06b may not edit `game_world/`):
   - `sync_spots(&mut self, spots: &[HerdSpot], skip: &HashSet<u64>, player_pos: Vec3)` (LEAD FIXES 14): `skip` = tamed `wild_uid`s. Horses killed this session don't come back.
   - `step_herds(&mut self, dt: f32, player_pos: Vec3, player_crouch: bool, player_sprint: bool, player_speed: f32, noises: &[(Vec3, f32)], ground: &dyn Fn(f32, f32) -> f32, blocked: &dyn Fn(f32, f32) -> bool) -> Vec<u64>`: returns the `herd_uid`s that were scared in this call. 06b calls `scare` for every horse with a tame state in those herds.
   - `set_calm_hold(&mut self, id: u64, hold: bool)`: the horse stands (idle or graze) while a calm player is near or it eats. A scare ends the hold.
   - `spook_herd(&mut self, herd_uid: u64, from: Vec3)`, `take(&mut self, id: u64) -> Option<WildHorse>` (for a newly tamed horse), `hit_wild(..)`, `horses(&self) -> impl Iterator<Item = &WildHorse>`.
   - The running and noise rules and their values match fixes 2-3. Noises last one frame, so check them EVERY frame for every active herd, even when its movement is throttled.
   - Horses never step onto a `blocked` spot (water, building). They steer around it; if boxed in, they stop.
   - A calm player can walk right up to a herd: crouching or walking never makes it flee.
6. **Herd placement numbers live in `data/horse_herds.json`** (R51-03 owns it; `HerdPlaceConfig::from_repo()`, camelCase, a `_why` line per value), not in Rust. If `world` can't use the `paths` crate, load it the way `world/src/lake/config.rs` loads its data.
7. **One bone per vertex.** The baker keeps ONE bone per vertex (`baker/src/mesh.rs:123`), so blended weights are lost and a one-piece skin tears at the joints. Build overlapping rigid parts with rounded joints (shoulder, elbow, knee, hock, fetlock, hip, neck base, poll) that stay closed when bent. R51-01 checks this with a bend picture, R51-05 with the filmstrips.
8. **No clips yet = rest pose, not invisible.** `dog_view.rs` skips a model that has no clips. With Bake #1 the horses have none, so `HorseView` must draw them in the rest pose (identity bones).
9. **More than one noise list.** `noises_scratch` (`frame_sim.rs:22-25`) starts with combat noises only; car and boat engine noise takes the `scream_noises` route (see R50-round). 06a must find both and pass both to the herds, with a test that an engine noise scares a herd. 06b uses the same combined list for taming.
10. **F1 buttons must not lead to empty fields.** F1 has ONE horse button, "Wild herd". It and `--horse=herd` go to the nearest REAL herd from `herd_spots_near` (06a connects them). The other spots are only for flags.
11. Helper pictures use the normal dev build (`flock /tmp/rotland-heavy.lock cargo build`, then `target/debug/rotland`). Only R51-07's FPS run uses the play build.
12. Report only what you checked. If something failed or you skipped it, say so in Worker notes. If a test can't pass as written, don't weaken it: say why.

13. **Following (found when reviewing R51-02).** The horse follows the PLAYER, not the view: its target is the point `followDistanceM` from the player on the player-to-horse line, so turning the camera never moves it. `camera_forward` is used only for the "never teleport in view" check and to pick a spot out of view. Gaits use separate up and down distances, so they don't flicker. A catch-up teleport only goes to a spot `free_spot` accepts (it returns the point on dry, open, unblocked ground, or `None` = no teleport this frame). 06b supplies a real `free_spot` (ground height, water, buildings, solid things).

14. **Herd behaviour (found when reviewing R51-03).** A herd stays while its spot is in the list OR any of its horses is within `activeRadiusM` + `despawnPadM` of the player, so a herd that ran off never vanishes beside the player or reappears at its spot. Fleeing uses ONE direction for the whole herd. Only calm herds are throttled; rearing, fleeing and hurt herds move every frame. Horses keep at least `minSpacingM` apart. Yaw turns at `turnRateDegPerSec`, never instantly, through the shared pub fn `turn_towards(yaw: f32, wanted: f32, max_delta: f32) -> f32` in `horse_herds`. 06b uses it for the tamed horse: `follow_step` sets the WANTED yaw, and 06b keeps the drawn yaw and turns it towards that. Herd behaviour values come from `data/horse_herds.json` (`HerdStepConfig::from_repo()`); 06a fills the values shared with `horse.json` from `HorseConfig`.

## Rules for R51 helpers
- Run `tools/gate.sh --task tasks/<your task>.md` in the **FOREGROUND** and wait for `GATE: PASS` (`--quick` while fixing). Never run `cargo`/game outside the gate unless your task asks for pictures/tame run.
- Shared files (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `game/tests/all/main.rs`, `Cargo.toml`) belong to the lead: revert them before commit and list the exact lines in `## Worker notes`.
- Every non-exempt Rust number in `world/`, `game_world/`, `game/`, `humanoid/` needs `// data: horse.json <key>` or `// new: DECISIONS 2026-12-01 (why)`.
- Commit once to your own branch (`git add <your files>`); never push; never touch `main`, `.commandcode/`, or `model`.
