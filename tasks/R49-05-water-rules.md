# R49-05: no swimming while seated, and the zombie wade rule (pure functions)

Wave 1. Read first: `tasks/R49-common.md` (facts: swim consumers in `frame_sim_player.rs:104-146`, zombie brain in `game_zombie/src/zombie/brain.rs`). Traps 1 and 7 in `docs/PLAN_1.2.md`.

Test: water_rule

Files: game_player/src/riding_water.rs, game_zombie/src/zombie/water_rule.rs, game_zombie/src/zombie/mod.rs, game/tests/all/water_rule_tests.rs, tasks/R49-05-water-rules.md

## Goal
Two pure rules, both with tests and no wiring:
1. A seated player (in a boat) is never "swimming": no float, no stamina drain, no drowning, no weapon stow, no sprint loss, no in-deep warning. The water code sees dry land.
2. Zombies wade only into knee-deep water (`depth <= maxDepthM`). Deeper cells are blocked for them.
The wiring (calling these from the frame loop and from the steering code) is R49-06a/b. You do not edit the frame files.

## Do
1. `game_player/src/riding_water.rs` (new):
   - `pub fn seated_water_result(zone: LakeZone, seated_in_boat: bool, base: WaterMovementResult) -> WaterMovementResult`. When `seated_in_boat` is false, return `base` unchanged. When true, return the dry-land result: `zone` kept as given (so the caller can still see the zone), `speed_multiplier: 1.0`, `can_sprint: true`, `can_jump: false` (a seated player does not jump: keep `can_jump` false, write that in Worker notes), `stamina_drain: 0.0`, `drowning_damage: 0.0`, `float_y: None`, `disarm_weapons: false`.
   - `pub fn swim_zone_for_seated(zone: LakeZone, seated_in_boat: bool) -> LakeZone`: returns `LakeZone::Land` when seated, else `zone`. The fishing and `in_deep` checks use this.
   - Read `game_player/src/swimming.rs:14-55` (config) and `:143-205` (`evaluate_water`) first. Do NOT change `evaluate_water` or `is_on_dock`. The new functions wrap them.
2. `game_zombie/src/zombie/water_rule.rs` (new):
   - `pub struct ZombieWade { pub max_depth_m: f32, pub grab_reach_m: f32 }` with `Default` = `max_depth_m: 0.5` (`// data: boats.json zombieWade.maxDepthM` and a note that it equals the knee height `KNEE_HEIGHT` in `game_zombie/src/zombie/steering.rs:13`) and `grab_reach_m: 1.5` (`// data: boats.json zombieWade.grabReachM`). Do NOT read the json (R49-04 writes it and it is not merged yet): the Rust default carries the number, and the Worker notes say the two must match.
   - `pub fn water_step_allowed(depth_at_target_m: f32, wade: &ZombieWade) -> bool`: `depth <= max_depth_m` (inclusive). Land (depth 0) is allowed.
   - `pub fn can_strike_from_water(zombie_depth_m: f32, player_dist_m: f32, wade: &ZombieWade) -> bool`: the zombie may hit when it is within `grab_reach_m` of the player and the water under it is allowed (so a zombie in knee water can grab a player on the shore, a zombie in deep water cannot). Returns false when `zombie_depth_m > max_depth_m`.
   - Add `pub mod water_rule;` to `game_zombie/src/zombie/mod.rs` (this file is yours for that one line).
3. Do NOT edit `steering.rs`, `brain.rs`, `frame_sim_zombies.rs` or any rotland file. R49-06 hooks these in.

## Tests (names contain `water_rule`)
- `seated_water_result`: seated in Deep gives speed 1.0, can_sprint true, stamina_drain 0, drowning 0, float None, disarm false. Not seated returns the input unchanged (use a `WaterMovementResult` from `evaluate_water` for the input, both for Deep and for Shallow).
- `swim_zone_for_seated`: Deep + seated is Land; Deep + not seated is Deep.
- `water_step_allowed`: 0.0 true; 0.49 true; 0.5 true; 0.51 false; 8.0 false.
- `can_strike_from_water`: knee water (0.4) and player 1.0 m away true; same depth and player 2.0 m away false; depth 0.6 false even at 0.5 m away; a zombie on land (0.0) at 1.0 m true.
- Default `ZombieWade` equals `max_depth_m 0.5`, `grab_reach_m 1.5`.
- Use the lake depth as the test input where it helps: the test helper from `world/src/lake/tests.rs` may build a real `LakeLayout`. If you use it, check that a shore point 12 m out is under 0.15 m deep and a point 70 m out is over 1.0 m (the depth numbers from the scout). Note the actual values.

## Done when
`tools/gate.sh --task tasks/R49-05-water-rules.md` ends `GATE: PASS`. Worker notes: the one lib line the lead must add (`pub mod riding_water;` in `game_player/src/lib.rs`; the `zombie/mod.rs` line is yours and needs no lead step), the Rust defaults you used (`0.5`, `1.5`) so R49-04 can match them, and the depth values you measured.

## Worker notes
