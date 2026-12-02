# R52-02: riding rules (gaits, stamina, slopes, shallow water, mount and dismount checks)

Wave 1 (pure logic, no window). Read first: `tasks/R52-common.md` (all of it), `game_world/src/horses/{mod,config,follow,state}.rs`, `data/horse.json`.

Test: ride_rules

Files: game_world/src/horses/ride.rs, game_world/src/horses/ride_tests.rs, data/horse_ride.json, game/tests/all/horse_ride_tests.rs, tasks/R52-02-ride-rules.md

## Goal
Pure rules for riding: which gait the owner's keys give, how stamina drains and refills, how slopes and shallow water change speed, and when a mount or dismount is allowed. Numbers come from `data/horse_ride.json`. Nothing here touches the game loop (R52-07 wires it).

## Do
1. `data/horse_ride.json` (new): camelCase keys, each with a `_why` line. Start from the Lead defaults in `R52-common.md`: `mountRangeM` 2.5, `mountSeconds` 1.0, `dismountSeconds` 1.2, `mountMaxSpeedMps` 1.6, `dismountMaxSpeedMps` 4.0, `gallopStaminaMin` 20.0, `gallopDrainPerSec` 10.0, `walkRegenPerSec` 6.0, `idleRegenPerSec` 12.0, `trotRegenPerSec` 0.0, `maxSlopeDeg` 35.0, `slopeSpeedDivisorDeg` 45.0, `slopeFloorFactor` 0.5, `shallowMaxDepthM` 0.6, `shallowSpeedFactor` 0.6, `riderSeatOffsetM` [0.0, 0.0, 0.0] (filled later by R52-07, leave zeros with a `_why` saying so), `riderSideOffsetM` 1.0, `turnDegPerSec` 90.0 (A/D turn rate of the ridden horse, new: DECISIONS 2026-12-02). Speeds are NOT here: they come from `data/horse.json` (`walkSpeedMps`, `trotSpeedMps`, `gallopSpeedMps`) via `RideConfig::from_repo` reading both files, or by passing them in. Choose one and say which in Worker notes.
2. `game_world/src/horses/ride.rs` (new, under ~250 lines): the API in `R52-common.md` exactly: `Gait`, `RideConfig`, `RideState`, `gait_from_keys`, `step_gait`, `speed_for`, `slope_factor`, `water_factor`, `mount_check`, `dismount_check`. Add `pub mod ride;` to `game_world/src/horses/mod.rs` ONLY in Worker notes (lead adds it; add locally for the gate, then revert).
3. `step_gait` rules: a gallop request under `gallopStaminaMin` returns Trot. Stamina drain and regen are per second times `dt`, clamped 0..100. Trot holds stamina. Idle or walk regen as in the data. Gallop drains `gallopDrainPerSec`. A horse at 0 stamina gallops never.
4. `slope_factor(uphill_deg)`: 1.0 on the flat, `clamp(1 - uphill / slopeSpeedDivisorDeg, slopeFloorFactor, 1.0)` uphill, `None` above `maxSlopeDeg`. Downhill is not slowed (negative `uphill_deg` gives 1.0).
5. `water_factor(depth_m)`: depth <= 0 gives 1.0; 0 < depth <= `shallowMaxDepthM` gives `shallowSpeedFactor`; deeper gives `None`.
6. `mount_check` / `dismount_check`: exactly the thresholds in data. Error strings are short English for a toast ("Get closer to the horse", "The horse needs a saddle", "Slow down first", "Stop the horse first"). Mount needs `saddled` true.
7. Tests in `game_world/src/horses/ride_tests.rs` (or in the game tests file) that can FAIL. Required:
   - `gait_from_keys`: the four cases in `R52-common.md`, plus W+C+Shift gives Walk;
   - a gallop of 10 s from 100 stamina ends near 0 (within 0.5 s of drain), and the gait becomes Trot below 20 (a gallop request at stamina 19.9 gives Trot, at 20.0 gives Gallop);
   - a walk from 0 stamina regains 100 in about 16.7 s (100 / 6 per s), within 0.1 s;
   - `slope_factor`: 0 deg = 1.0, 22.5 deg = 0.5 (floor is 0.5 at 22.5), 35.0 = not None, 35.1 = None, -10 deg = 1.0;
   - `water_factor`: 0.0 = 1.0, 0.6 = 0.6, 0.61 = None;
   - `mount_check`: saddled false is refused; speed 1.6 accepted, 1.61 refused; distance 2.5 accepted, 2.51 refused;
   - `dismount_check`: speed 4.0 accepted, 4.01 refused;
   - `RideConfig::from_repo()` loads and its values match the JSON (not defaults).
   - Show one assertion fail on purpose before you fix the code (one line in Worker notes). A test that cannot fail is a bug.
8. `game/tests/all/horse_ride_tests.rs` (new): re-export and integration of the rules through the `game` crate (`game::horses::...`). Lead adds `mod horse_ride_tests;` to `game/tests/all/main.rs`.

## Required checks
- `tools/gate.sh --task tasks/R52-02-ride-rules.md --quick` while fixing, then the full gate in the FOREGROUND, until `GATE: PASS`.
- No pictures, no game run.

## Do NOT touch
`rotland/`, `game_player/`, `humanoid/`, `world/`, `tools/`, `assets/`, `docs/`, `*/src/lib.rs`, `game_world/src/horses/mod.rs` (note only), `.commandcode/`, `model`. Do not change `data/horse.json` (R51 owns it).

## LEAD FIXES (these win over the rest of this file)
- The horse's speeds are read from `data/horse.json`, not copied. Trot is 4.0 (matches the player's walk, `game_player/src/player.rs:7`), gallop 9.0.
- `riderSeatOffsetM` is a placeholder. Do not guess a seat height: R52-07 measures it from the saddle joint in the picture.
- Keep `ride.rs` under ~300 lines. If it grows, split the stamina part into `ride_stamina.rs` (new file, same folder).

## Worker notes
- Files: `game_world/src/horses/ride.rs` (270 lines), `data/horse_ride.json`, `game/tests/all/horse_ride_tests.rs` (tests named `ride_rules_*`).
- Shared lines for the lead (added for the gate, then reverted before commit):
  - `game_world/src/horses/mod.rs`: add `pub mod ride;` right after `mod config;` (module must be public so `game::horses::ride::...` works).
  - `game/tests/all/main.rs`: add `mod horse_ride_tests;` after `mod horse_clip_tests;`.
- Speeds: chosen option is "read from `data/horse.json`". `RideConfig::from_repo()` reads `horse_ride.json` and then calls `HorseConfig::from_repo()` for walk 1.6, trot 4.0, gallop 9.0 (`set_speeds`). `RideConfig::from_json` (tests, no repo) takes the speeds from `HorseConfig::default()`. The three speed fields are `#[serde(skip)]`, so they are not in the JSON.
- Failing assertion shown on purpose: `ride_rules_water_factor_cases` with expected `Some(0.5)` at depth 0.6. Output: `left: Some(0.6) right: Some(0.5)`, GATE: FAIL (test). Expectation restored to `Some(0.6)`.
- Gallop rule (lead decision, applied): starting a gallop needs stamina >= 20; a running gallop continues while stamina > 0, then falls to trot until stamina is back to 20. A full gallop from 100 lasts 10 s. Tests: `ride_rules_full_gallop_from_100_lasts_10_seconds`, `ride_rules_start_gallop_at_19_9_from_trot_gives_trot`, `ride_rules_start_gallop_at_20_gives_gallop`, `ride_rules_ongoing_gallop_at_19_9_stays_gallop`, `ride_rules_after_empty_gallop_19_9_is_refused`. `tasks/R52-common.md` Gaits line and `data/horse_ride.json` `_why` updated to match. `R52-common.md` "Shared names" line for `step_gait` still says "gallop refused under 20 stamina"; left as is (outside the one-line edit asked).
- Gate with the shared lines added: clippy PASS, 2163 tests PASS. The scope check also lists `tasks/R52-common.md` (the lead's one-line edit).
- Also in the brief: `ride_tests.rs` is not used. All tests are in the game test file (the brief allowed this).
- Numbers: every number in `ride.rs` Default has a `// data: horse_ride.json <key>` or `// data: horse.json <key>` tag, except `// new: DECISIONS 2026-12-02` on the stamina default of 100 (the initial stamina). Clamp bounds 0..100 and the 0/1 limits in `validate` are structural, not tuning values. Gallop/slope/water logic uses only data keys.
- `riderSeatOffsetM` is zeros as the lead says (R52-07 fills it).
- Not done: no `docs/DECISIONS.md` row (lead's job; the "new" tags reference 2026-12-02). No pictures, no game run.
- Gate: quick and full runs: clippy PASS, 2160 tests PASS (`ride_rules` 13 passed). The only failing check is `scope` (the two shared lines above), which the lead adds.

## Gate report
- date: 2026-12-02
- base: main
- files changed (5): data/horse_ride.json, game/tests/all/horse_ride_tests.rs, game_world/src/horses/ride.rs, tasks/R52-02-ride-rules.md, tasks/R52-common.md
- tests passed: 2147
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
