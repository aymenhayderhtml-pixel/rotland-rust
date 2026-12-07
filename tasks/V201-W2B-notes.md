# v2.0.1 Wave 2-B Notes

## Entries

- **B008 — Fixed** (`game_camp/src/map/compass.rs`):
  Re-exported `HALF_VIEW_DEG`, `bearing_to_view_deg`, `direction_name`, and `marker_x` from `game_core::hud_math`, deleted the duplicate `DIRECTION_NAMES` and `pos_mod_f32` helpers, and made `relative_angle_deg(from: Vec3, target: Vec3, yaw_rad: f32)` a thin wrapper over `game_core::hud_math::relative_angle_deg`.
  - Unit test added in `game_camp/src/map/compass.rs`: `relative_angle_deg_matches_hud_math`.

- **B010 — Fixed** (`game_core/src/fire/grid.rs`):
  Counted `burning` once before the `ignite_area` loop and before the `step` spread-insertion loop (when `lit` is non-empty), incrementing `burning` on each `CellState::Burning` insert instead of calling `self.counts()` per candidate cell.
  - Unit tests added in `game_core/src/fire/grid.rs`: `burning_cap_is_respected`, `cached_burning_count_matches_uncached_on_small_grid` (compares cell map, burnt deque, and counts against the uncached `counts().burning` reference across `ignite_area` and 30 `step` ticks).

- **B011 — Fixed** (`game_zombie/src/horde_tactics/pile.rs`):
  Removed the unused `active_crossing` binding and the no-op `if self.climbed_over_count + active_total >= cfg.max_climb_overs_per_siege` block in `try_promote_climbers`.
  - Covered by existing `horde_tactics` tests.

- **B012 — Fixed** (`game_zombie/src/horde_tactics/pile.rs`):
  Removed the unused `members: &[PileMember]` parameter from `try_promote_climbers`, its argument in `PileTracker::step`, and `let _ = members;`.
  - Covered by existing `horde_tactics` tests.

- **B013 — Fixed** (`game_zombie/src/horde_tactics/pile.rs`):
  Removed the unread `side: CampSide` field from `PileRole::Rising` and `PileRole::Crossing` and updated every destructuring and construction site in `pile.rs`.
  - Covered by existing `horde_tactics` tests.

- **B016 — Fixed** (`game_zombie/src/wandering_herds/state.rs`):
  Kept the zero-length guard (`dir.length_squared() < 1e-8`) in `yaw_from_dir` and delegated the non-zero branch to `game_core::dir::yaw_facing(dir)`.
  - Unit test added in `game_zombie/src/wandering_herds/state.rs`: `yaw_from_dir_matches_yaw_facing`.

- **B017 — Fixed** (`game_camp/src/camp/math.rs`):
  Replaced `CampMath::yaw_toward` body with `game_core::dir::yaw_facing(Vec2::new(to.x - from.x, to.z - from.z))`.
  - Unit test added in `game_camp/src/camp/math.rs`: `yaw_toward_matches_yaw_facing`.

- **B018 — Fixed** (`game_camp/src/guild/companion/geometry.rs`):
  Kept the finite / `EPSILON_SQ` guard and fallback in `yaw_from_xz` and delegated the non-zero branch to `game_core::dir::yaw_facing(dir_xz)`.
  - Unit test added in `game_camp/src/guild/companion/geometry.rs`: `yaw_from_xz_matches_yaw_facing_and_guards_degenerate`.

- **Skipped entries:** None.

## Verification

- Command: `tools/gate.sh`
- Clippy: `clippy: PASS`
- Tests: `test: PASS (3273 passed)`
- Checks: `scope: SKIP (no task Files: line)`, `numbers: PASS (0 checked)`, `unused: PASS`
- Gate result: `GATE: PASS`
