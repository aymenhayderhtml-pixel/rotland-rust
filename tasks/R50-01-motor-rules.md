# R50-01: motor boat pure rules, numbers and save fields

Wave 1. Read first: `tasks/R50-common.md` (Shared names, Data keys table for `data/motor_boat.json`, Checked facts). Style: `tasks/R49-04-boat-logic.md`.

Test: motor

Files: data/motor_boat.json, game_player/src/boats/kind.rs, game_player/src/boats/motor_config.rs, game_player/src/boats/motor_state.rs, game_player/src/boats/motor_motion.rs, game_player/src/boats/motor_noise.rs, game_player/src/boats/motor_damage.rs, game_player/src/boats/motor_repair.rs, game_player/src/boats/mod.rs, game_player/src/boats/save.rs, game/tests/all/motor_boat_tests.rs, tasks/R50-01-motor-rules.md

## LEAD FIXES (these win over everything below)
Read "LEAD FIXES" in R50-common first. For this task:
- Step 5: paddling covers no fuel AND broken engine, forward, backward and turning. Fuel burn per step = `(idleLitresPerSec * dt) + (litresPerMetre * |moved_m| * speedFraction)`; none while paddling. `MotorStep` has `bump_speed`. A wreck never moves.
- Step 8: use `repair_cost` / `try_repair` from LEAD FIXES instead of `repair_needs` / `repair_step`. There is no `RepairResult`. `repairItems` is an ordered list.
- Step 2: also `pub const MOTOR_BOAT_ID: &str = "motor"` and `BoatKind::of(id)`.
- Step 10: the record id already says which kind it is, so do NOT save `kind`. A motor record saves `repaired`, `fuel`, `health`, `found`; rowing records must keep writing only id, x, z, yaw (use `skip_serializing_if` with an `Option`). `restore()` must not drop or reset rowing boats because a motor or river record is present or missing (read how it handles ids today and test all 3 cases).
- Extra tests: after running nose-first into a shore with no fuel, paddling backward gets the boat free; `try_repair` with one item missing returns None and changes nothing; a full-health boat uses no items; scrap is used before car parts.

## Goal
All motor boat rules as pure functions with tests: speed and inertia, turning, fuel, engine state, paddling, noise, damage, repair and the save record. No world, game loop, renderer or sound. You OWN `data/motor_boat.json`. Do not edit the rowing rules in `motion.rs`, `seat.rs` or `config.rs` (R49-04): the motor code calls `step`/`float_y` from them only where that is simpler, otherwise it writes its own step.

## Do
1. `data/motor_boat.json`: every key in the R50-common table (camelCase), a `"_why"` object with one source line per key (copy the sources from the table). `repairStart` and `repairItems` are objects of item id to count and HP.
2. `boats/kind.rs`: `pub enum BoatKind { #[default] Rowing, Motor }` with `Serialize, Deserialize` (`rename_all = "lowercase"`: "rowing", "motor").
3. `boats/motor_config.rs`: `MotorConfig` (serde `rename_all = "camelCase"`, `#[serde(default)]`, a `Default` impl with the same values and `// data: motor_boat.json <key>` tags). `from_repo()` reads `paths::repo_path("data/motor_boat.json")` like `game_player/src/boats/config.rs`. Nested structs only if needed. Test: `from_repo() == Default`.
4. `boats/motor_state.rs`: `MotorState { repaired, health, fuel, found }` (derives Clone, Debug, PartialEq, Serialize, Deserialize, `#[serde(default)]`). `wreck()`: repaired false, health 0, fuel 0, found false. `is_wrecked()` = `!repaired`. `engine_broken()` = `repaired && health <= 0`. `has_fuel()`. `add_fuel(litres, cfg) -> f32` (clamps to `tankLitres`, returns litres actually added). `burn(litres)`.
5. `boats/motor_motion.rs`: `pub fn motor_step(boat: &mut Boat, state: &mut MotorState, controls: BoatControls, dt: f32, lake: &LakeLayout, cfg: &MotorConfig) -> MotorStep`.
   - Engine on when `repaired && health > 0 && fuel > 0`. Engine on: speed moves to `topSpeedMps * row` (`accelMps2` up, `brakeMps2` down, reverse to `reverseSpeedMps`). Engine off with no fuel: speed decays by `coastDecelMps2` toward 0, no throttle. Broken engine (repaired, health 0): paddle at `paddleSpeedMps` forward only (controls.row > 0 or any turn); no fuel use. A wreck (not repaired): the boat cannot move (speed 0, returns `moved_m` 0).
   - Turn rate: `turnRateSlowDegPerSec` at speed 0 down to `turnRateFastDegPerSec` at `topSpeedMps` (linear in `|speed| / topSpeedMps`). Yaw change = `turn * rate * dt` (radians). Forward is `(-sin yaw, -cos yaw)` (AGENTS rule 7).
   - Move per axis exactly like `game_player/src/boats/motion.rs` `step` (you may call that function's helpers, do not change it): a blocked axis keeps the old value; `blocked` = `Some(StepEvent::BlockedShore)` or `BlockedDock`; a block sets speed to 0.
   - Fuel burn: `fuel -= (idleLitresPerSec + litresPerMetre * |moved_m| / dt * speedFraction) * dt` where `speedFraction = |speed| / topSpeedMps`. Clamp at 0. When fuel reaches 0 with the engine running set `out_of_fuel = true` once (the caller shows a notice).
   - Bump: when a blocked move happened at `|speed| >= bumpSpeedMps` (before the block set it to 0), return the bump in `MotorStep.bump_speed: f32` (the damage is computed by `motor_damage::bump_damage`).
   - `MotorStep { moved_m, blocked, engine_on, out_of_fuel, bump_speed }`.
6. `boats/motor_noise.rs`: `pub fn motor_noise(state: &MotorState, throttle: f32, pos: Vec3, cfg: &MotorConfig) -> Option<(Vec3, f32)>`. None when the engine is off (`engine_on` rule above, paddling is silent). Radius = `noiseRadiusIdleM + (noiseRadiusFullM - noiseRadiusIdleM) * |throttle|` (throttle in 0..1). The caller calls it every `noiseIntervalSec` (the interval timer is the caller's; do not add one here).
7. `boats/motor_damage.rs`: `pub fn zombie_damage(dt: f32, cfg: &MotorConfig) -> f32` = `zombieDamagePerSec * dt`; `pub fn bump_damage(bump_speed: f32, cfg: &MotorConfig) -> f32` = `bumpDamage` when `bump_speed >= bumpSpeedMps`, else 0. `pub fn apply_damage(state: &mut MotorState, amount: f32)` (health not below 0; never removes `repaired`).
8. `boats/motor_repair.rs`: `pub fn repair_needs(state: &MotorState, cfg: &MotorConfig) -> Vec<(String, u32)>`: when `is_wrecked()` the list is `repairStart` (items and counts); when repaired and health < maxHealth the list is one item per kind in `repairItems` with count 1 (the prompt shows one item at a time: the first in key order); else empty. `pub fn repair_step(state: &mut MotorState, item: &str, bag_count: u32, cfg) -> RepairResult` where `RepairResult { Used, NotNeeded, MissingItems }`. Wreck: the caller passes the full `repair_needs` list, checks counts, then calls `repair_step` with the wreck item; the first call on a wreck with all items sets `repaired = true` and health to `startRepairHealth`. Later repairs add `repairItems[item]` HP (cap at `maxHealth`). Pure: the caller removes the items from the bag.
   The test proves: a wreck needs all `repairStart` items; a repaired boat with 0 health gets its health back with a `repairItems` item.
9. `boats/mod.rs`: `pub mod kind; pub mod motor_config; pub mod motor_state; pub mod motor_motion; pub mod motor_noise; pub mod motor_damage; pub mod motor_repair;` plus re-exports. Keep the existing module lines.
10. `boats/save.rs`: `BoatRecord` gains `kind: BoatKind` (default Rowing), `repaired: bool`, `fuel: f32`, `health: f32`, `found: bool` (all `#[serde(default)]`). Rowing records keep working (old saves have only id, x, z, yaw). Add `pub fn motor_record(state: &MotorState, boat: &Boat) -> BoatRecord` and `pub fn motor_from_record(record: &BoatRecord) -> MotorState`. `restore()` keeps its signature: a save with no motor record gives a wreck at the island (the island spot is NOT known here: return the motor part as `None` and let the caller add the wreck, see R50-06a). Keep the round-trip test.

## Tests (names contain `motor`; file `game/tests/all/motor_boat_tests.rs`, add `mod motor_boat_tests;` via the lead)
- config: `MotorConfig::from_repo() == Default`; `topSpeedMps` is at least 2.5 times `boats.json` `cruiseSpeedMps` (read the value from `BoatConfig::from_repo()`).
- motion: full throttle reaches `topSpeedMps` within 1e-2 after enough time (dt 0.1, 60 s, open water away from shore); reverse caps at `reverseSpeedMps`; coasting with no fuel slows to 0 and does not go negative.
- turn: the turn at top speed is slower than at 0 speed (same yaw input).
- fuel: `add_fuel` clamps at `tankLitres`; running at full throttle burns fuel; the engine stops (`engine_on` false) at 0 fuel; `out_of_fuel` is true once.
- paddle: broken engine with 0 health moves at about `paddleSpeedMps` and uses no fuel.
- wreck: a wreck does not move and has no fuel use.
- shore: a motor boat rowed into the shore stops (speed 0, `BlockedShore`) and never NaN after 60 s.
- noise: none when the engine is off (no fuel, wreck, broken); radius at throttle 0 is `noiseRadiusIdleM`, at 1 is `noiseRadiusFullM`; the idle radius is smaller than full.
- damage: `zombie_damage` scales with dt; `bump_damage` is 0 below `bumpSpeedMps`; `apply_damage` never goes below 0 and does not change `repaired`.
- repair: `repair_needs` of a wreck lists the `repairStart` items; `repair_step` on a wreck with the full set sets `repaired` and `health == startRepairHealth`; a repair item adds its HP and caps at `maxHealth`.
- save: a motor record round trip keeps kind, repaired, fuel, health, found. An old rowing record (only id, x, z, yaw) loads as `BoatKind::Rowing` and its motor fields are unused. A garbage value does not panic.
- one test per rule above; names contain `motor`.

## Numbers
Every value is in `data/motor_boat.json`. Any new Rust number gets `// data: motor_boat.json <key>` or `// new: DECISIONS 2026-11-30 (why)`. The hull half width and length are read from `data/boats.json` through `BoatConfig` (not copied).

## Done when
`tools/gate.sh --task tasks/R50-01-motor-rules.md` ends `GATE: PASS`. Worker notes: the lines the lead must add (`pub mod boats` is already there; the test module line `mod motor_boat_tests;` in `game/tests/all/main.rs`); the save fields as written; the final `repair_needs` order; every `_why` source you could not verify.

## Worker notes
- Done: motor rules as pure functions, all in `game_player/src/boats/`: `kind.rs`, `motor_config.rs`, `motor_state.rs`, `motor_motion.rs`, `motor_noise.rs`, `motor_damage.rs`, `motor_repair.rs`, `save.rs` (motor fields), `mod.rs` (re-exports). Numbers in `data/motor_boat.json` (each has a `_why`). Tests in `game/tests/all/motor_boat_tests.rs` (25 tests, all names start `motor_`).
- Shared line the lead must add: `game/tests/all/main.rs` gets `mod motor_boat_tests;` (after `mod boats_tests;`). I added it only for the gate and reverted it before commit. Because of that the scope check fails on that one file in my gate run; every other check passes (clippy PASS, test PASS 1862, numbers PASS, unused PASS).
- LEAD FIXES followed: `repair_cost` / `try_repair` (no `repair_needs` / `repair_step`); `repairItems` is an ordered list (`scrap_metal` 25 HP, then `car_parts` 60 HP); `repairStart` is a map; `MOTOR_BOAT_ID` and `BoatKind::of(id)` in `kind.rs`; `MotorStep` has `bump_speed`; paddling covers no fuel AND broken engine (forward, back, turn; coasts down to paddle speed first; no fuel use); a rowing record still writes only id, x, z, yaw.
- Deviation for the hull size: `MotorConfig` has a `#[serde(skip)] pub hull: BoatConfig`. `from_repo()` fills it from `data/boats.json`, so the shore/dock test uses the same hull size as the rowing boat without copying the number. `motor_step` takes only `&MotorConfig`, as the shared signature says.
- Save (`save.rs`): `BoatRecord` gained `repaired`, `fuel`, `health`, `found` as `Option` fields with `skip_serializing_if`, read with a lenient deserializer (a bad motor value gives `None`, rowing boats are kept). `restore()` returns the motor boat as a normal `Boat` with id "motor" when the record exists. `restore_motor(save)` gives its `MotorState`, or `None` when there is no motor record (caller adds the wreck at the island). New `to_json_with_motor(boats, &MotorState)`; `to_json` kept for rowing boats.
- Open questions for the lead: (1) `repair_cost` for a damaged but repaired boat lists every `repairItems` entry with count 1, so the prompt design (R50-06b) decides what to show. (2) The `_why` lines cite "DECISIONS 2026-11-30": the lead must add those rows to `docs/DECISIONS.md` (R50-07). (3) `motor_noise` returns `(pos, radius)`; the caller owns the `noiseIntervalSec` timer.
- Game runs: none (rules only). No sounds, no real save folders touched.

## Gate report
- date: 2026-11-30
- base: r50
- files changed (12): data/motor_boat.json, game_player/src/boats/kind.rs, game_player/src/boats/mod.rs, game_player/src/boats/motor_config.rs, game_player/src/boats/motor_damage.rs, game_player/src/boats/motor_motion.rs, game_player/src/boats/motor_noise.rs, game_player/src/boats/motor_repair.rs, game_player/src/boats/motor_state.rs, game_player/src/boats/save.rs, game/tests/all/main.rs, game/tests/all/motor_boat_tests.rs
- tests passed: 1862
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
