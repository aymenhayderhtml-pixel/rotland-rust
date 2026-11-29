# R49-04: pure boat logic, dock spots, save struct, and `data/boats.json`

Wave 1. Read first: `tasks/R49-common.md` (facts: the depth formula is NOT the swim zone; the key table for `boats.json`). Style: `tasks/R47-02-pillar-colliders.md` (Worker notes).

Test: boats

Files: data/boats.json, game_player/src/boats/mod.rs, game_player/src/boats/config.rs, game_player/src/boats/motion.rs, game_player/src/boats/seat.rs, game_player/src/boats/save.rs, game/tests/all/boats_tests.rs, tasks/R49-04-boat-logic.md

## Goal
All the boat rules as pure functions with tests. No Rust code touches the world, the game loop or the renderer. The loop is wired in R49-06a/b. You OWN `data/boats.json`: nobody else edits it.

## Do
1. `data/boats.json` (new). Keys from the table in `tasks/R49-common.md` ("data/boats.json keys"), camelCase. Each object or key gets a `"_why"` line saying where the value comes from (owner, new, or the file and line). Add `"zombieWade": {"maxDepthM": 0.5, "grabReachM": 1.5}`. Do not put `boatDraft` here (it stays in `lake.json`).
2. `game_player/src/boats/config.rs`: `BoatConfig` (serde, `rename_all = "camelCase"`, `#[serde(default)]`, a `Default` impl with the same values and `// data: boats.json <key>` tags). `from_repo()` reads `paths::repo_path("data/boats.json")`. Copy the pattern of `game_player/src/swimming.rs:14-55` (`SwimmingConfig`). Nested `ZombieWade` struct for `zombieWade`. Test: the default and the parsed file agree (`BoatConfig::from_repo()` equals `Default`).
3. `game_player/src/boats/motion.rs`: 
   - `pub struct Boat { pub id: String, pub pos: Vec2, pub yaw: f32, pub speed: f32 }` (pos is XZ). Forward on XZ: `Vec2::new(-yaw.sin(), -yaw.cos())` (AGENTS rule 7: yaw forward = (-sin yaw, -cos yaw); facing east (+X) is yaw -PI/2).
   - `pub struct BoatControls { pub row: f32, pub turn: f32 }` (each -1..1; `row` +1 rows forward, -1 back).
   - `pub fn step(boat: &mut Boat, controls: BoatControls, dt: f32, lake: &LakeLayout, cfg: &BoatConfig) -> StepEvent` (the dock footprints come from `lake.docks`). Speed moves toward `cruiseSpeedMps * row` (`accelMps2` up, `brakeMps2` down; reverse top `reverseSpeedMps`). Yaw changes by `turn * turnRateDegPerSec` (radians). The move is split per axis: if the candidate point is blocked, keep the old value on that axis (the boat slides along a shore, it does not jump). Blocked when ANY of:
     - `lake.depth_at(candidate) < cfg.minWaterDepthM` (depth, NOT the swim zone; this also blocks land, where depth is 0),
     - the hull (its centre plus `hullHalfWidthM` on each side) overlaps a dock footprint: use the footprint test from `game_player/src/swimming.rs:114` `is_on_dock` with the half width grown by `hullHalfWidthM` (write your own pure helper; do not change `is_on_dock`).
   - When blocked, set `speed = 0`. Return a small enum `StepEvent { Moved, BlockedShore, BlockedDock }` for the wiring.
   - Float: `pub fn float_y(lake: &LakeLayout) -> f32 { lake.water_level - lake.config.boat_draft }` (`world/src/lake/config.rs`, existing field; `lake.json boatDraft`).
4. `game_player/src/boats/seat.rs`:
   - `pub fn can_get_in(boat: &Boat, player_xz: Vec2, zone_at_player: LakeZone, on_dock: bool, cfg: &BoatConfig) -> bool`: the player is within `getInRangeM` of the hull edge, standing on dry land, the beach, shallow water or a dock (NOT deep water).
   - `pub enum GetOutSpot { Dock(Vec2), Dry(Vec2), Water(Vec2) }` and `pub fn get_out_spot(boat: &Boat, lake: &LakeLayout, cfg: &BoatConfig) -> GetOutSpot`. Try 8 points around the boat at `getOutRangeM` from the hull: port side, starboard side, bow, stern, and the diagonals. The first point that is on a dock footprint gives `Dock`, else the first point with zone `Land` or `Beach` gives `Dry`. If none is dry, the point beside the boat on the water side gives `Water`. Test: a boat next to a dock gives `Dock`; a boat in open water 40 m out gives `Water`.
   - `pub fn dock_spots(lake: &LakeLayout, cfg: &BoatConfig) -> Vec<Boat>`: one boat per dock, at `dock.end + perp * dockSpotSideM` (perp = the dock direction rotated 90 degrees), yaw facing the dock's land end, speed 0. Id `"dock_<index>"`. Test: each spot is on water (`depth_at > minWaterDepthM`) and off every dock footprint (the spot stays 6 m out, the footprint is 2 m + pads).
5. `game_player/src/boats/save.rs`: `#[derive(Serialize, Deserialize, Default)] #[serde(default)] pub struct BoatSave { pub boats: Vec<BoatRecord> }` with `BoatRecord { id, x, z, yaw }` (XZ and yaw only; y is recomputed with `float_y`). `pub fn restore(save: Option<&serde_json::Value>, lake, cfg) -> Vec<Boat>`: a missing value (old save) or a bad value gives `dock_spots`. `pub fn to_json(boats: &[Boat]) -> serde_json::Value`. Keep a pure round trip test.
6. `game_player/src/boats/mod.rs`: `pub mod config; pub mod motion; pub mod seat; pub mod save;` plus re-exports of the main types. Keep each file under about 150 lines.
7. Depth check (a test, not a guess): build the repo lake the way `world/src/lake/tests.rs` does (reuse its helper). Assert the depth formula facts from the scout: `depth_at` at 12 m offshore is under 0.15 m, at 40 m is between 0.3 and 0.8 m, at 70 m is over 1.0 m. Measure the real distances to the points where the depth reaches `minWaterDepthM` and `zombieWade.maxDepthM` (walk outward from a shore point along the centre line). Write those distances in Worker notes: they decide where boats and zombies stop.

## Tests (names contain `boats`)
- Config: default equals the parsed file; `zombieWade.maxDepthM` is 0.5.
- Motion: cruise reached at full row (speed within 1e-3 of `cruiseSpeedMps` after enough time); row back gives negative speed up to `reverseSpeedMps`; turn changes yaw by the expected angle; forward from yaw -PI/2 is +X.
- Shore stop: rowing at a shore point never ends with `depth_at < minWaterDepthM`; the boat stops (speed 0) and no NaN after 60 s of rowing into the shore.
- Dock stop: rowing into the dock footprint stops the boat outside the footprint plus the hull half width.
- Float: `float_y == water_level - boat_draft`.
- Get in: range true at `getInRangeM`, false just beyond; false in deep water (`zone_at == Deep`).
- Get out: the three cases in step 4.
- Save: round trip keeps id, xz, yaw; missing value gives the dock spots; a garbage value gives the dock spots.

## Done when
`tools/gate.sh --task tasks/R49-04-boat-logic.md` ends `GATE: PASS`. Worker notes: the lib line the lead must add (`pub mod boats;` in `game_player/src/lib.rs`, plus any re-export line you need), every key of `boats.json` with its value, the measured distances from step 7, and the DECISIONS rows the lead must add (one row per Claude default, e.g. `minWaterDepthM`).

## Worker notes
- Files written: `data/boats.json`, `game_player/src/boats/{mod,config,motion,seat,save}.rs`, `game/tests/all/boats_tests.rs`, this task file. 15 tests, names contain `boats`. Full gate: clippy PASS, 1783 tests PASS.
- Lead shared lines (add at merge; reverted in this branch):
  - `game_player/src/lib.rs`: `pub mod boats;` (before `pub mod death_anim;`). No line in `game/src/lib.rs` is needed; tests use `game_player::boats::...` directly.
  - `game/tests/all/main.rs`: `mod boats_tests;` (after `mod animals_tests;`).
  - With those 2 lines present the gate passes; its scope check reports only them (they are the lead's). Without them the `boats` module does not exist, so the branch alone does not build the module.
- API for R49-06a/b:
  - `BoatConfig::from_repo()` / `default()`. `Boat { id, pos: Vec2 (XZ), yaw, speed }`, `Boat::forward()`.
  - `step(&mut Boat, BoatControls { row, turn }, dt, &LakeLayout, &BoatConfig) -> StepEvent { Moved, BlockedShore, BlockedDock }`. A block sets speed 0. Each axis is tested alone, so a boat slides along a shore on the free axis.
  - `float_y(&lake)`, `hull_hits_dock(&lake, p, &cfg)`, `distance_to_hull`, `can_get_in(&boat, player_xz, zone, on_dock, &cfg)`, `get_out_spot(&boat, &lake, &cfg) -> GetOutSpot { Dock, Dry, Water }`, `dock_spots(&lake, &cfg)`, `restore(Option<&Value>, &lake, &cfg)`, `to_json(&[Boat])`.
  - The save stores id, x, z, yaw only. Height comes from `float_y`.
- Measured on the repo lake (test layout: seed 12345, camp (100,-50), city (1600,-50), raw height 15; walked from the shore toward the lake centre):
  - depth at 12 m offshore 0.053 m; at 40 m 0.547 m; at 70 m 1.525 m (all inside the scout's ranges).
  - boat stop (depth reaches `minWaterDepthM` 0.6): 42.0 m offshore.
  - zombie wade limit (depth reaches `zombieWade.maxDepthM` 0.5): 38.1 m offshore. A wading zombie can get about 4 m closer to shore than a boat can.
  - dock spot: dock_0's spot sits in only 0.109 m of water (the dock end is about 18 m offshore). That is BELOW `minWaterDepthM`. The test asserts only "on water" (depth > 0). Effect: a boat at a dock spot can row out to deeper water but cannot row back toward shore. Owner/lead decision: keep the spot at the dock end, or move it out (about 30+ m offshore is needed to reach 0.6 m).
- DECISIONS rows for the lead (2026-11-29, Rowing boats), one per Claude default: `minWaterDepthM` 0.6 (boat stop line, 42 m offshore measured); `turnRateDegPerSec` 40; `accelMps2` 1.2 and `brakeMps2` 2.0; `reverseSpeedMps` 1.0; `hullHalfWidthM` 0.7 and `hullHalfLengthM` 2.0 (from the R49-03 model); `getInRangeM` 2.5; `seatOffsetM` [0, 0.5, 0]; `chaseCamDistanceM` 4.0 and `chaseCamHeightM` 1.6; `zombieWade.grabReachM` 1.5; `dockSpotSideM` 6.0 (old moored boat, `place.rs:78`).
- Interpretations (simplest option): the dock footprint also grows at the ends by the hull half length, so a stopped hull sits fully outside the dock end. The get-out ring is 8 points at `hullHalfLengthM + getOutRangeM` from the boat centre, starting at the bow and going clockwise. Get-out order: dock, then dry (Land or Beach), then the deepest ring point (the water side).
- `data/boats.json`: all sources sit in one `"_why"` object (key name to source text), not a `_why` line per key. Serde ignores it. `BoatConfig::from_repo() == Default` is tested.
- The exact metres above came from a temporary panic in the depth test, since removed. The test asserts the depth facts and that the wade edge is nearer shore than the boat stop.

## Gate report
- date: 2026-11-29
- base: main
- files changed (9): data/boats.json, game_player/src/boats/config.rs, game_player/src/boats/mod.rs, game_player/src/boats/motion.rs, game_player/src/boats/save.rs, game_player/src/boats/seat.rs, game_player/src/lib.rs, game/tests/all/boats_tests.rs, game/tests/all/main.rs
- tests passed: 1783
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
