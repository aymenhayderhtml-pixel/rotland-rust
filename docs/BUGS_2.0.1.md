# Bugs and code-quality findings for v2.0.1

Date: 2026-12-07. Scope: every crate under `/home/aymen/Documents/rotland-rust` (Rust sources, `data/*.json`, `tools/`, tests), read-only audit.

How I searched: read `AGENTS.md`, `docs/CODEMAP.md` and `docs/AUDIT_2.0.1.md` first; then read the small crates (`paths`, `crash_report`, `save`, `pack`, `audio`, `physics`) in full; then read the pure-logic modules of `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world` and `world`; then grepped the whole tree for the risk patterns the task lists (`.unwrap`/`.expect`, `let _ =`, `unwrap_or_default`, `atan2`, `acos`, `as u32`, `env!("CARGO_MANIFEST_DIR")`, relative `data/` paths, `TODO`, duplicated helper names) and checked every hit in context. No cargo, no game run, no git command that changes anything.

Totals: **45 entries** - bug 5, crash-risk 1, data-mismatch 2, hardcoded-number 5, duplicate 12, dead-code 5, long-file 11, weak-test 2, perf 1, comment 1 (an entry's kind is the main one). A complete inventory of the remaining long files and long functions is in the appendix, and questionable items are in "Unsure".

## Progress
- Wave 1 (2026-12-07) FIXED: B001, B002, B003, B004, B005, B006, B029, B030, B032, B033, B034; B007 minimal fix (test keeps labels equal to data/difficulty.json). Owner decision done: "Keep half" keeps the bigger half (rounds up).
- Wave 2 (2026-12-07) FIXED: B008-B023 (shared helpers in world/src/math.rs, game_core/src/dir.rs, rotland_ui/src/color.rs, save civil date; flat_world copies outside game/tests/all left).
- Wave 3 + 4-A (2026-12-07) FIXED: B024-B028 (numbers get a source), B035, B037, B043 (splits).
- Wave 4 done (2026-12-07): B036, B038-B042, B044, B045 split. All 45 entries are now fixed or decided.
- Extra (beyond the list): waves 5-7 split the other files over 400 lines and the longest functions.
- WON'T FIX: B031 (sounds are the owner's to add).

---

## B001 Camp layout reads `data/camp_layout.json` relative to the current folder

- Kind: bug
- Where: world/src/camp_layout/types.rs:377-384
- Problem: `load_default` opens `data/camp_layout.json` relative to the working directory instead of using `paths::repo_path`. It is used in production (camp prop placement), so when the game runs from any folder other than the repo root the file is silently not found and the compiled defaults are used: camp buildings/pens are placed with default numbers, not the real layout.
- Proof:
  ```
  377: pub fn load_default() -> Self {
  378:     let path = Path::new("data/camp_layout.json");
  379:     if path.is_file() {
  380:         Self::load_from_file(path).unwrap_or_default()
  ```
  Production callers: `world/src/camp_layout/mod.rs:27` and `world/src/camp_layout/buildings.rs:160`.
- Fix: replace line 378 with `let path = paths::repo_path("data/camp_layout.json");` and log the error instead of `unwrap_or_default()` (e.g. `Self::load_from_file(&path).unwrap_or_else(|e| { log::error!("camp_layout.json: {e}"); Self::default() })`).
- Files to touch: world/src/camp_layout/types.rs
- Test: `load_default_uses_the_repo_layout` - load it and assert a non-default value (e.g. `wallRadius` value from the JSON) is present.
- Size: XS
- Depends on: none

## B002 Save capture silently wipes campfires and fallen trees when a value fails to convert

- Kind: bug
- Where: rotland/src/session.rs:251-253
- Problem: `serde_json::from_value(...).unwrap_or_default()` replaces the saved campfires (and fallen trees) with an empty list if the conversion ever fails. The player would lose every placed campfire or felled tree with no message. A damaged value should keep the old saved data and warn, not erase it.
- Proof:
  ```
  251: ws.campfires = serde_json::from_value(s.play.camp.campfires.to_save()).unwrap_or_default();
  252: if let Some(trees) = s.trees {
  253:     ws.fallen_trees = serde_json::from_value(trees.to_save()["fallen_trees"].clone()).unwrap_or_default();
  ```
- Fix: only assign on success and log otherwise, e.g. `match serde_json::from_value(..) { Ok(v) => ws.campfires = v, Err(e) => log::warn!("campfires not saved: {e}") }` (same for trees). The old `ws` value from the base save stays.
- Files to touch: rotland/src/session.rs
- Test: none (defensive: no current input produces the failing value; a unit test would need a fake serializer).
- Size: XS
- Depends on: none

## B003 Tunnel centreline divides by zero on two equal points

- Kind: crash-risk
- Where: world/src/metro/tunnel_path.rs:38-50
- Problem: `runs` divides by the segment length without checking it. Two identical consecutive centreline points (e.g. `mouthLeadM` = 0 in data, or two stations at the same spot) give `len == 0`, so `dir`/`lat` become NaN; every later `run_for`, `locate` and `world` call then returns NaN positions.
- Proof:
  ```
  42: let len = d.length();
  43: let dir = d / len;
  ```
- Fix: skip degenerate segments before pushing: `if len <= f32::EPSILON { continue; }` (arc length is unchanged because the segment is zero length).
- Files to touch: world/src/metro/tunnel_path.rs
- Test: `zero_length_segment_is_skipped` - `runs(&[Vec3::ZERO, Vec3::ZERO, Vec3::X])` has one run, and its `dir` is finite.
- Size: XS
- Depends on: none

## B004 `From<(u64, Vec3, bool)>` for `ActiveZombie` ignores the bool

- Kind: bug
- Where: game_zombie/src/spawner.rs:273-283
- Problem: The conversion is documented as `(id, position, is_chasing)` but it always builds a non-chasing zombie. A chasing zombie converted this way despawns at the normal distance instead of the 1.5x chase distance. It is latent today (no production caller) but the type promises the opposite.
- Proof:
  ```
  277: impl From<(u64, Vec3, bool)> for ActiveZombie {
  278:     fn from((id, position, _is_chasing): (u64, Vec3, bool)) -> Self {
  279:         Self::new(id, position)
  ```
- Fix: `let (id, position, is_chasing) = ...; Self { id, position, is_chasing }` (or call `Self::chasing` when true).
- Files to touch: game_zombie/src/spawner.rs
- Test: `tuple_from_keeps_chasing` - `assert!(ActiveZombie::from((1, Vec3::ZERO, true)).is_chasing)` and false for `false`.
- Size: XS
- Depends on: none

## B005 Buying ignores whether the wallet spend succeeded

- Kind: bug
- Where: game_camp/src/economy/rules.rs:124-155
- Problem: `buy` computes the cost, calls `wallet.try_spend(total_cost)` and throws away the returned `bool`, then always adds the items and takes them off the shelf. If the spend ever fails (future wallet rules, rounding change), the player gets the items for free.
- Proof:
  ```
  150: let total_cost = (price as u32 * n) as i32;
  151: wallet.try_spend(total_cost);
  152: bag.add_with_registry(id, n, registry);
  153: stock.take(id, n);
  ```
- Fix: `if !wallet.try_spend(total_cost) { return 0; }` before adding the items.
- Files to touch: game_camp/src/economy/rules.rs
- Test: none (the failure cannot happen with today's wallet; the guard is defensive).
- Size: XS
- Depends on: none

## B006 `impl Eq for TraderStock` is not justified

- Kind: bug
- Where: game_camp/src/economy/trader.rs:33-34
- Problem: The comment says equality is total because the restock multiplier is always finite, but `TraderStock` also holds `supply: SupplyDemand`, which is a `PartialEq` struct of `f32`s (`min_mult`, `max_mult`, ...). `Eq` promises reflexivity, which NaN breaks. Any code that assumes `Eq` (hashing, sorting, `assert_eq` contracts) can misbehave if a NaN ever reaches the config.
- Proof:
  ```
  33: // The multiplier is always a finite positive number, so equality is total.
  34: impl Eq for TraderStock {}
  ```
- Fix: remove the `impl Eq` line (and the comment) unless something needs it; `assert_eq!` and `==` only need `PartialEq`.
- Files to touch: game_camp/src/economy/trader.rs
- Test: none (compile-time cleanup; `cargo test` proves nothing else needed `Eq`).
- Size: XS
- Depends on: none

## B007 Save-slot difficulty label hardcodes the preset table from `data/difficulty.json`

- Kind: data-mismatch
- Where: save/src/systems/difficulty.rs:92-107, save/src/slots.rs:237
- Problem: `DifficultySaveData::label` matches the numbers 0.5/1.5/0.5/KeepAll, 1/1/1/LoseAll and 1.5/0.75/1.5/LoseAll directly in the save crate, while the real presets live in `data/difficulty.json`. If a preset number changes, the save-slot picker shows the wrong difficulty name, and the game and the picker disagree.
- Proof:
  ```
  save/src/systems/difficulty.rs:95: if (self.zombies - 0.5).abs() < EPS
  save/src/systems/difficulty.rs:96:     && (self.loot - 1.5).abs() < EPS
  save/src/slots.rs:237: .map(|d| d.label())
  ```
  `data/difficulty.json` has the same presets `{ "zombies": 0.5, "loot": 1.5, "damage": 0.5, "death": "keep_all" }` etc.
- Fix: keep one source of truth - the minimal safe fix is a test that compares every preset in `data/difficulty.json` with `DifficultySaveData::label` (via `game_core::DifficultySettings::label`); the proper fix is to delete `DifficultySaveData::label`, carry the raw numbers in `SlotInfo`, and let the UI label them with `DifficultySettings::label(&config)`.
- Files to touch: save/src/systems/difficulty.rs, save/src/slots.rs
- Test: `save_slot_label_matches_difficulty_presets` in game/tests/all - for each preset in `data/difficulty.json`, build `DifficultySaveData` and assert its label equals the preset name.
- Size: M
- Depends on: none

## B008 Compass math is written twice

- Kind: duplicate
- Where: game_camp/src/map/compass.rs:8-55, game_core/src/hud_math.rs:17-81
- Problem: `HALF_VIEW_DEG`, `DIRECTION_NAMES`, `relative_angle_deg`, `bearing_to_view_deg`, `marker_x`, `direction_name` and `pos_mod_f32` are a near-exact second copy of the HUD compass functions in `game_core/src/hud_math.rs` (only the input type differs: `Vec2`/`Vec3` vs x/z floats). Two implementations drift apart.
- Proof: `game_camp/src/map/compass.rs:17 pub fn relative_angle_deg(from: Vec3, target: Vec3, yaw_rad: f32) -> f32` vs `game_core/src/hud_math.rs:46 pub fn relative_angle_deg(from_x: f32, from_z: f32, target_x: f32, target_z: f32, yaw_rad: f32) -> f32` - same forward/right vectors and `atan2`.
- Fix: keep the `game_core::hud_math` versions; make `game_camp::map::compass` re-export them or thin wrappers that call them with `Vec2::new`.
- Files to touch: game_camp/src/map/compass.rs
- Test: the existing compass tests keep passing; add one asserting the wrapper equals `hud_math::relative_angle_deg` for a Vec3.
- Size: S
- Depends on: none

## B009 Civil-date algorithm copied between `save` and `crash_report`

- Kind: duplicate
- Where: save/src/file.rs:29-41, crash_report/src/folder.rs:32-45
- Problem: Howard Hinnant's days-to-civil algorithm is implemented twice (once returning an ISO string, once `(year, month, day)`). A fix to one (leap years, negative time) will miss the other.
- Proof:
  ```
  save/src/file.rs:30: let z = days + 719468;
  save/src/file.rs:31: let era = if z >= 0 { z } else { z - 146096 } / 146097;
  crash_report/src/folder.rs:34: let z = days + 719468;
  crash_report/src/folder.rs:35: let era = if z >= 0 { z } else { z - 146096 } / 146097;
  ```
- Fix: keep one implementation. `crash_report` is the lowest crate, so make its `civil_from_days` `pub`, call it from `save` (add `crash_report` to save/Cargo.toml), and delete the copy in save/src/file.rs. If a save -> crash_report dependency is unwanted, add a cross-reference comment to both copies instead and close this as "won't fix".
- Files to touch: save/src/file.rs, crash_report/src/folder.rs, save/Cargo.toml
- Test: existing date tests in both crates must still pass; add one shared test `civil_from_days_matches_known_dates`.
- Size: S
- Depends on: none

## B010 Fire grid recounts every cell inside its own loops

- Kind: perf
- Where: game_core/src/fire/grid.rs:161-163, 246-248
- Problem: `self.counts()` walks the whole cell map, and it is called once per candidate cell inside a nested loop (ignite) and once per spread entry (step). That is O(cells²) every frame while a large fire burns.
- Proof:
  ```
  161: if self.counts().burning >= self.cfg.max_burning {
  246: for (nb, burn_s) in lit {
  247:     if self.cells.contains_key(&nb) || self.counts().burning >= self.cfg.max_burning {
  ```
- Fix: count burning once before each loop into a `let mut burning = self.counts().burning;`, increment it on every insert, compare against that, and (in `step`) re-check only once per insert.
- Files to touch: game_core/src/fire/grid.rs
- Test: `burning_cap_is_respected` - with `max_burning = 2`, ignite a big area and assert `counts().burning <= 2` (existing behaviour) and a `large_fire_stays_under_cap` test that the count is unchanged after the refactor.
- Size: S
- Depends on: none

## B011 Pile tracker has a no-op `if` block and a variable only it uses

- Kind: dead-code
- Where: game_zombie/src/horde_tactics/pile.rs:304-313
- Problem: When the climb-over cap is reached the code computes `active_crossing` and then does nothing. The comment claims it "still reports spots for the F1 view", but the spots are pushed later regardless; the `if` has no effect.
- Proof:
  ```
  305: let active_crossing = self
  ...
  310: if self.climbed_over_count + active_total >= cfg.max_climb_overs_per_siege {
  311:     // Even when climb-over cap is reached, still report spots for F1 view
  312:     let _ = active_crossing;
  313: }
  ```
- Fix: delete lines 305-309 (the `active_crossing` binding) and the whole `if` block 310-313.
- Files to touch: game_zombie/src/horde_tactics/pile.rs
- Test: none (pure deletion; existing horde_tactics tests must still pass).
- Size: XS
- Depends on: none

## B012 `try_promote_climbers` takes an unused `members` parameter

- Kind: dead-code
- Where: game_zombie/src/horde_tactics/pile.rs:170-179, 294-303, 371
- Problem: The function never uses `members`; the `let _ = members;` line only silences the warning. The caller passes it for nothing.
- Proof:
  ```
  171: members,
  ...
  294: fn try_promote_climbers(
  295:     &mut self,
  296:     members: &[PileMember],
  ...
  371: let _ = members;
  ```
- Fix: remove the parameter at 296, the argument at 171 and line 371.
- Files to touch: game_zombie/src/horde_tactics/pile.rs
- Test: none (pure deletion; tests must still pass).
- Size: XS
- Depends on: B011

## B013 `PileRole` stores a `side` field nothing reads

- Kind: dead-code
- Where: game_zombie/src/horde_tactics/pile.rs:34, 42, 216, 234, 243, 249, 253, 266, 377
- Problem: `side: CampSide` is carried in `Rising` and `Crossing`, copied through every state transition, and never read anywhere in the workspace (`grep -n 'side' game_zombie/src/horde_tactics/pile.rs` shows only destructuring and construction; `CampSide` is only used locally at 334-340).
- Proof: `29-38 PileRole::Rising { wall_spot, inside_spot, side, ... }` (side is line 34) and `243 updates.push((id, Some(PileRole::Crossing { inside_spot, side, climb_y })))`.
- Fix: remove `side` from both variants and from every construction/destructuring.
- Files to touch: game_zombie/src/horde_tactics/pile.rs
- Test: none (pure deletion; tests must still pass).
- Size: S
- Depends on: B012

## B014 `parse_hex_color` is identical in `camp_ui` and `hub_ui`

- Kind: duplicate
- Where: rotland_ui/src/camp_ui/draw.rs:26-38, rotland_ui/src/hub_ui/draw.rs:23-35
- Problem: The same 12-line function is copied. (`hud/config.rs:8` and `shop_ui/mod.rs:23` are variants with alpha/fallback, not identical.)
- Proof: both bodies start `let s = hex.trim_start_matches('#'); if s.len() == 6 && let Ok(r) = u8::from_str_radix(&s[0..2], 16) ...`.
- Fix: keep one `pub fn parse_hex_color` in a shared `rotland_ui` module (e.g. `rotland_ui/src/color.rs`) and re-export or call it from both.
- Files to touch: rotland_ui/src/camp_ui/draw.rs, rotland_ui/src/hub_ui/draw.rs
- Test: `parse_hex_color_reads_six_digits_and_defaults` in the shared module (valid `#8a5a2b`, invalid `xyz` -> grey).
- Size: S
- Depends on: none

## B015 `yaw_facing` is reimplemented in `world/src/lake/island_spots.rs`

- Kind: duplicate
- Where: world/src/lake/island_spots.rs:48-50
- Problem: The same formula now lives in `game_core::dir::yaw_facing` (added by v2.0.1 job A), but `world` is a lower crate and cannot use `game_core`. So the copy stays until the helper moves down into `world`.
- Proof: `48: pub fn yaw_facing(dir: Vec2) -> f32 { 49: (-dir.x).atan2(-dir.y) 50: }` vs game_core/src/dir.rs:34.
- Fix: move the helper into `world/src/math.rs` as `pub fn yaw_facing`, have `game_core::dir::yaw_facing` call it (or re-export it), then delete the island_spots copy and import the shared one.
- Files to touch: world/src/lake/island_spots.rs, world/src/math.rs, game_core/src/dir.rs
- Test: existing island-spot tests must pass; add one asserting the same yaw for a diagonal direction from both paths.
- Size: S
- Depends on: none

## B016 `yaw_from_dir` is a third copy of `yaw_facing`

- Kind: duplicate
- Where: game_zombie/src/wandering_herds/state.rs:71-76
- Problem: It is `(-dir.x).atan2(-dir.y)` with a zero guard; `game_core::dir::yaw_facing` already exists, and callers can keep the guard where needed.
- Proof: `75: (-dir.x).atan2(-dir.y)`.
- Fix: replace the body with `game_core::dir::yaw_facing(dir)` (or delete it and update its callers in the same crate).
- Files to touch: game_zombie/src/wandering_herds/state.rs
- Test: `yaw_from_dir_matches_yaw_facing` for a few directions.
- Size: XS
- Depends on: none

## B017 `CampMath::yaw_toward` is the same yaw formula

- Kind: duplicate
- Where: game_camp/src/camp/math.rs:12-16
- Problem: `(-(to.x - from.x)).atan2(-(to.z - from.z))` is `yaw_facing` on the flat delta, written out again.
- Proof: `15: (-(to.x - from.x)).atan2(-(to.z - from.z))`.
- Fix: `game_core::dir::yaw_facing(glam::Vec2::new(to.x - from.x, to.z - from.z))`.
- Files to touch: game_camp/src/camp/math.rs
- Test: existing camp math tests must pass; add one comparing both for a diagonal.
- Size: XS
- Depends on: none

## B018 Inline yaw formula in companion geometry

- Kind: duplicate
- Where: game_camp/src/guild/companion/geometry.rs:36
- Problem: `(-dir_xz.x).atan2(-dir_xz.y)` is the shared helper again, inline.
- Proof: `36: (-dir_xz.x).atan2(-dir_xz.y)`.
- Fix: use `game_core::dir::yaw_facing(dir_xz)`.
- Files to touch: game_camp/src/guild/companion/geometry.rs
- Test: existing geometry tests must pass.
- Size: XS
- Depends on: none

## B019 `flat_world()` test fixture still copied in twelve files

- Kind: duplicate
- Where: game/tests/all/spawner_tests.rs:8, dogs_tests.rs:8, animals_tests.rs:9, spawner_city_tests.rs:10, flowfield_tests.rs:8, pen_rules_tests.rs:12, towns_gameplay_tests.rs:21, vehicles_tests.rs:5, v201_wiring_tests.rs:15, plus rotland/src/combat.rs:265, rotland/src/shooting/tests_helpers.rs:46 and game_player/src/vehicles/camera.rs:253
- Problem: v2.0.1 job B added `game/tests/all/test_util.rs:7 pub fn flat_world`, but these copies were not switched to it (the integration-test ones can `use crate::test_util::flat_world`).
- Proof: `grep -rn 'fn flat_world' --include='*.rs' . | grep -v target` lists 13 definitions, including the shared one.
- Fix: delete each local copy and import the shared one (for the two `rotland/src` copies, move the helper into a `#[cfg(test)]` module both can use, or leave them and fix only the `game/tests` ones).
- Files to touch: game/tests/all/test_util.rs, game/tests/all/spawner_tests.rs, game/tests/all/dogs_tests.rs (repeat for the others)
- Test: the existing tests using them must still pass.
- Size: S
- Depends on: none

## B020 `smoothstep` and `lerp` are reimplemented next to `world::math`

- Kind: duplicate
- Where: world/src/weather/mod.rs:406-414, rotland/src/car_visuals.rs:378-381, world/src/math.rs:4-27
- Problem: `world::math` already has `lerp` and `smooth_step`, but the weather module defines its own `lerp_f32` and `smoothstep_01`, and `car_visuals` defines another `smoothstep`. Three copies of the same easing curve.
- Proof: `world/src/math.rs:11 pub fn smooth_step(from, to, s)`, `world/src/weather/mod.rs:410 fn smoothstep_01(t: f32)` and `rotland/src/car_visuals.rs:378 fn smoothstep(edge0, edge1, x)`, each ending `t * t * (3.0 - 2.0 * t)`.
- Fix: in weather call `crate::math::{lerp, smooth_step}` (delete both local functions); in car_visuals call `world::math::smooth_step(edge0, edge1, x)` and delete the local one.
- Files to touch: world/src/weather/mod.rs, rotland/src/car_visuals.rs
- Test: `smooth_step_matches_endpoints_and_midpoint` in world/src/math.rs (0 at from, 1 at to, 0.5 in the middle); existing weather and car tests must pass.
- Size: XS
- Depends on: none

## B021 Metro has three copies of `yaw_for_x`

- Kind: duplicate
- Where: world/src/metro/damage.rs:265, world/src/metro/life_wires.rs:63, world/src/metro/tunnel_path.rs:85
- Problem: The yaw that turns model +X onto a direction is written three times under three names.
- Proof:
  ```
  damage.rs:265: pub(super) fn yaw_for_x(dir: Vec2) -> f32 { (-dir.y).atan2(dir.x) }
  tunnel_path.rs:85: pub(crate) fn yaw_for_dir(dir: Vec2) -> f32 { (-dir.y).atan2(dir.x) }
  life_wires.rs:63: fn yaw_for_x(dir_w: Vec2) -> f32 {
      (-dir_w.y).atan2(dir_w.x)
  }
  ```
- Fix: keep one `pub(crate) fn yaw_for_x` in `world/src/metro/mod.rs` (or `metro/geometry.rs`) and have all three call it.
- Files to touch: world/src/metro/damage.rs, world/src/metro/life_wires.rs, world/src/metro/tunnel_path.rs
- Test: `yaw_for_x_turns_plus_x_onto_dir` (dir = -Y gives yaw 0, dir = +X gives -PI/2).
- Size: S
- Depends on: none

## B022 Metro has three copies of `right_of`

- Kind: duplicate
- Where: world/src/metro/jam.rs:153, world/src/metro/traces.rs:126, world/src/metro/army_line.rs:295
- Problem: Same perpendicular helper (`Vec2::new(-d.y, d.x)` or equivalent) in three files.
- Proof: `grep -n 'fn right_of' world/src/metro/*.rs` lists the three.
- Fix: one shared `pub(crate) fn right_of(d: Vec2)` in `world/src/metro/mod.rs`.
- Files to touch: world/src/metro/jam.rs, world/src/metro/traces.rs, world/src/metro/army_line.rs
- Test: `right_of_is_perpendicular_and_unit` for a unit input.
- Size: S
- Depends on: none

## B023 `traces::forward_of` duplicates the flat part of `yaw_forward`

- Kind: duplicate
- Where: world/src/metro/traces.rs:122-124
- Problem: `Vec2::new(-yaw.sin(), -yaw.cos())` is the flat part of `yaw_forward`. `world` cannot depend on `game_core`, so the shared helper belongs in `world` (the same move as B015).
- Proof: `122: pub(super) fn forward_of(yaw: f32) -> Vec2 { 123: Vec2::new(-yaw.sin(), -yaw.cos()) 124: }`.
- Fix: add `pub fn yaw_forward_xz(yaw: f32) -> Vec2` to `world/src/math.rs`, call it here, and make `game_core::dir::yaw_forward` use it too (or just call the new helper here if B015 is not taken).
- Files to touch: world/src/metro/traces.rs, world/src/math.rs
- Test: existing trace tests must pass; add `yaw_forward_xz_matches_godot_cardinals` (yaw 0 -> (0,-1), -PI/2 -> (1,0)).
- Size: XS
- Depends on: B015 (same shared module)

## B024 Motor-boat engine sound numbers are hardcoded with no source

- Kind: hardcoded-number
- Where: audio/src/lib.rs:225-228
- Problem: The load-to-volume and load-to-pitch mapping (`-7.0 + rpm * 6.5`, `0.72 + rpm * 1.18`) and the 80 ms tween are magic numbers in Rust with no `// data:` or `// new: DECISIONS` tag, so nobody can tell where they came from or tune them without a code change.
- Proof: `225: let load_db = -7.0 + rpm * 6.5; 226: let rate = 0.72 + rpm * 1.18;`.
- Fix: add `carEngineVolumeDbMin`, `carEngineVolumeDbRange`, `carEngineRateMin`, `carEngineRateRange` and a tween duration to `data/sounds.json` (or a new block) and read them; if they are lead guesses, tag them `// new: DECISIONS 2026-12-07 (lead default)` and add a DECISIONS row instead.
- Files to touch: audio/src/lib.rs
- Test: `car_engine_rate_stays_in_range` - at rpm 0 and 1 the rate is the configured min/max.
- Size: S
- Depends on: none

## B025 Day/night boundary and footstep timers are hardcoded

- Kind: hardcoded-number
- Where: rotland/src/app/frame_audio.rs:17, 43
- Problem: Footstep intervals 0.33/0.5 s and the night hours (6 and 20) are written in Rust with no source tag.
- Proof: `17: *step_timer = if player_ctrl.is_sprinting { 0.33 } else { 0.5 };` and `43: a.tick(dt, !(6.0..20.0).contains(&play.hour));`.
- Fix: move them to `data/hud.json` (or `data/sounds.json`) and read them, or tag each with `// new: DECISIONS 2026-12-07` plus a DECISIONS row.
- Files to touch: rotland/src/app/frame_audio.rs
- Test: `night_starts_at_the_configured_hours` on the pure helper (extract `is_night(hour, start, end)`).
- Size: S
- Depends on: none

## B026 Car body tuning numbers are untagged magic constants

- Kind: hardcoded-number
- Where: game_player/src/vehicles/body.rs:12-16, 123, 143, 163-199, 219-234
- Problem: `HUB_REST`, `ANTI_ROLL_STIFFNESS: 9500.0`, grip 1.05/1.0, lateral damping 14.0/12.0, slip factors 4.5/2.5/0.85/0.65, drag 0.35, angular damping 1.6/2.5, the inertia box 1.72/1.24/3.92 and the friction circle 1.15 are all in Rust without source tags or data keys. `data/vehicles.json` exists for vehicle numbers.
- Proof: `16: const ANTI_ROLL_STIFFNESS: f32 = 9500.0;` and `219: net_force += -self.linear_velocity * speed * 0.35;`.
- Fix: move them into `data/vehicles.json` (a `body` block) with the same values, or tag each with its Godot source (`// godot: CarDrive.cs:LINE`) - a pure move, no value changes.
- Files to touch: game_player/src/vehicles/body.rs, data/vehicles.json
- Test: `body_config_matches_defaults` - the loaded config equals the old constants.
- Size: M
- Depends on: none

## B027 Run-over knockback numbers are hardcoded

- Kind: hardcoded-number
- Where: game_player/src/vehicles/run_over.rs:67-68
- Problem: `0.16`, `1.5`, `0.025` and `3.5` shape the knockback but have no tag and are not in `data/vehicles.json`.
- Proof: `67: let kb_speed = cfg.run_over_knockback_mps.max(speed_kmh * 0.16); 68: let kb_up = (1.5 + speed_kmh * 0.025).min(3.5);`.
- Fix: add `runOverKnockbackPerKmh`, `runOverKnockUpBase`, `runOverKnockUpPerKmh`, `runOverKnockUpMax` to `data/vehicles.json` and read them from `cfg`.
- Files to touch: game_player/src/vehicles/run_over.rs, game_player/src/vehicles/config.rs, data/vehicles.json
- Test: `run_over_knockback_uses_config` - a fake config gives the expected vector.
- Size: S
- Depends on: none

## B028 Interactable cone of 35 degrees is hardcoded

- Kind: hardcoded-number
- Where: game_camp/src/camp/director.rs:349
- Problem: The prompt cone half-angle is a literal with no source or data key.
- Proof: `349: if angle <= 35.0 && angle < *best_angle {`.
- Fix: add `interactAngleDeg` to the camp/NPC data (or tag it `// new: DECISIONS 2026-12-07` with a DECISIONS row).
- Files to touch: game_camp/src/camp/director.rs
- Test: `interact_cone_uses_config_angle` on a helper that takes the angle as a parameter.
- Size: XS
- Depends on: none

## B029 Spawner look test compares a call with itself

- Kind: weak-test
- Where: rotland/src/zombies/spawning.rs:323-332
- Problem: `plain` and `with_none` call `pick_spawn` with exactly the same arguments, so `assert_eq!(plain, with_none)` can never fail. The test name says "without model is a plain spawn", but nothing is compared against a with-model call.
- Proof:
  ```
  328: let plain = pick_spawn("walker", &kinds, &gaits(), None, rolls);
  329: let with_none = pick_spawn("walker", &kinds, &gaits(), None, rolls);
  330: assert_eq!(plain, with_none);
  ```
- Fix: make the second call use `Some("zombie_02")` and assert the look is that model, or delete the tautological assert and keep the look-name assert.
- Files to touch: rotland/src/zombies/spawning.rs
- Test: this is the test fix itself.
- Size: XS
- Depends on: none

## B030 Bug-snapshot ring test never checks what its name says

- Kind: weak-test
- Where: rotland/src/bug_snapshot/events.rs:92-97
- Problem: `global_ring_is_empty_before_init_and_never_panics` calls `push` and then throws away `recent_now`. It never asserts that the ring is empty (and another test may have initialized it, so it could not). It only checks "does not panic".
- Proof:
  ```
  93: push("ignored".to_string());
  95: let _ = recent_now(Duration::from_secs(10));
  ```
- Fix: rename to `global_ring_push_and_read_never_panic` (the honest claim) or assert the returned lines are a subset of what was pushed.
- Files to touch: rotland/src/bug_snapshot/events.rs
- Test: this is the test fix itself.
- Size: XS
- Depends on: none

## B031 `ui_click` sound is defined but nothing plays it

- Kind: data-mismatch
- Where: data/sounds.json:59-62
- Problem: The sound id exists in the data, but `grep -rn 'ui_click' --include='*.rs' .` has no hit: no UI ever plays it. Either the UI click sound was meant to be wired or the entry is dead data.
- Proof: `grep -rn 'ui_click' --include='*.rs' --include='*.json' .` returns only `data/sounds.json:59`.
- Fix: either call `audio.play_ui("ui_click")` where menu buttons are pressed, or delete the entry. (Sound only, no gameplay change.)
- Files to touch: data/sounds.json (or the menu button code)
- Test: `ui_click_plays_on_button` in the UI test if wired, or the existing sounds.json load test if deleted.
- Size: XS
- Depends on: none

## B032 `spawn_tick` builds and returns an event list nobody uses

- Kind: dead-code
- Where: rotland/src/play/spawn.rs:127-139, 208; rotland/src/app/frame_world.rs:139
- Problem: `spawn_tick` returns `Vec<HordeEvent>` and pushes every HUD event into `frame_events`, but the only caller drops the return value. The same events are also pushed to `pending_horde_events`, which is what the HUD actually consumes, so the returned list is dead work and a second source of truth.
- Proof: `frame_world.rs:139: play_state.spawn_tick(dt, actors.player, forward, night, z, &world.physics, w, noise_events);` (no use of the value).
- Fix: make `spawn_tick` return `()` and delete `frame_events` (keep `pending_horde_events`).
- Files to touch: rotland/src/play/spawn.rs, rotland/src/app/frame_world.rs
- Test: none (pure deletion; existing horde tests must pass).
- Size: S
- Depends on: none

## B033 Start inventory marks itself changed twice

- Kind: dead-code
- Where: game_core/src/items/start.rs:72-73
- Problem: `clear_changed()` immediately followed by `set_changed()` makes the first call pointless (the net effect is "changed"). Worse, `add` already queued `InventoryEvent::Changed` entries that `clear_changed` does not drain (only `drain_events` does), so the intent is unclear.
- Proof:
  ```
  72: inventory.clear_changed();
  73: inventory.set_changed();
  ```
- Fix: delete both lines (the adds already raised the change) or replace them with one `inventory.clear_changed()` if the start inventory should load quiet.
- Files to touch: game_core/src/items/start.rs
- Test: `start_inventory_loads_quiet` if the quiet behaviour is wanted (assert `drain_events` is empty), else none.
- Size: XS
- Depends on: none

## B034 Three stale `TODO(R11)` comments

- Kind: comment
- Where: rotland/src/app/frame_cars.rs:8, rotland/src/app/frame_actors.rs:29, rotland/src/app/frame_audio.rs:5
- Problem: `// TODO(R11): move to game/ with tests` is still in three files long after R11; either the move was done elsewhere or nobody is tracking it. Stale TODOs mislead the next reader.
- Proof: `grep -rn -w TODO --include='*.rs' .` gives exactly these three.
- Fix: delete the comments (the work is either done or tracked in the round docs), or open a real task and reference it.
- Files to touch: rotland/src/app/frame_cars.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_audio.rs
- Test: none (comment only).
- Size: XS
- Depends on: none

## B035 Long file: `rotland/src/app/frame_input.rs` (506 lines)

- Kind: long-file
- Where: rotland/src/app/frame_input.rs:1-506
- Problem: One file over the 400-line limit holds keys/actions, hotbar and equipment handling.
- Proof: `wc -l` = 506.
- Fix: split by topic (e.g. `frame_input/keys.rs`, `frame_input/hotbar.rs`, `frame_input/equipment.rs`) with no behaviour change.
- Files to touch: rotland/src/app/frame_input.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B036 Long file: `rotland_ui/src/gunsmith_ui/draw_upgrade.rs` (503 lines)

- Kind: long-file
- Where: rotland_ui/src/gunsmith_ui/draw_upgrade.rs:1-503
- Problem: Over 400 lines (layout, cards, footer/buttons in one file).
- Proof: `wc -l` = 503.
- Fix: split into `draw_upgrade/layout.rs`, `cards.rs`, `footer.rs`.
- Files to touch: rotland_ui/src/gunsmith_ui/draw_upgrade.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B037 Long file: `rotland/src/app/state.rs` (503 lines)

- Kind: long-file
- Where: rotland/src/app/state.rs:1-503
- Problem: One file holds all state groups.
- Proof: `wc -l` = 503.
- Fix: move each group into a submodule (`state/player.rs`, `state/world.rs`, `state/camp.rs`, `state/ui.rs`) with `pub use`.
- Files to touch: rotland/src/app/state.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B038 Long file: `rotland_ui/src/menus/menus_draw/menus_draw_settings.rs` (496 lines)

- Kind: long-file
- Where: rotland_ui/src/menus/menus_draw/menus_draw_settings.rs:1-496
- Problem: One file for every settings tab.
- Proof: `wc -l` = 496.
- Fix: one file per tab (video, audio, controls, gameplay) called from `draw_settings`.
- Files to touch: rotland_ui/src/menus/menus_draw/menus_draw_settings.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B039 Long file: `game_camp/src/gunsmith/actions.rs` (490 lines)

- Kind: long-file
- Where: game_camp/src/gunsmith/actions.rs:1-490
- Problem: Buy, sell, repair and upgrade in one file.
- Proof: `wc -l` = 490.
- Fix: split into `gunsmith/actions/{buy,sell,repair,upgrade}.rs`.
- Files to touch: game_camp/src/gunsmith/actions.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B040 Long file: `game_zombie/src/poi_zombies/manager.rs` (473 lines)

- Kind: long-file
- Where: game_zombie/src/poi_zombies/manager.rs:1-473
- Problem: Spawn/wake, clear tracking and save in one file.
- Proof: `wc -l` = 473.
- Fix: split into `manager/spawn.rs`, `manager/clear.rs`, `manager/save.rs`.
- Files to touch: game_zombie/src/poi_zombies/manager.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B041 Long function: `tick_smart` (420 lines)

- Kind: long-file
- Where: game_camp/src/guild/companion/tick.rs:43-462
- Problem: One function is 420 lines (targeting, movement, combat, regen all inline). The file itself is 473 lines, so splitting the function also fixes the long file.
- Proof: brace-matched length = 420.
- Fix: extract the four phases into small private functions called in order, no behaviour change.
- Files to touch: game_camp/src/guild/companion/tick.rs
- Test: none (pure move; existing companion tests must pass).
- Size: M
- Depends on: none

## B042 Long function: `update_sim` (346 lines)

- Kind: long-file
- Where: rotland/src/app/frame_sim.rs:43-388
- Problem: 346-line function.
- Proof: brace-matched length = 346.
- Fix: split into named steps (input, player, zombies, actors, events) called from a short `update_sim`.
- Files to touch: rotland/src/app/frame_sim.rs
- Test: none (pure move; existing tests must pass).
- Size: M
- Depends on: none

## B043 Long function: `get_stats` (338 lines)

- Kind: long-file
- Where: rotland/src/app/stats.rs:35-372
- Problem: 338-line function building the stats JSON.
- Proof: brace-matched length = 338.
- Fix: one small function per stats group, each returning its JSON value.
- Files to touch: rotland/src/app/stats.rs
- Test: none (pure move; the stats snapshot test must pass).
- Size: M
- Depends on: none

## B044 Long function: `update_camp_nights` (328 lines)

- Kind: long-file
- Where: rotland/src/app/frame_camp_nights.rs:35-362
- Problem: 328-line function.
- Proof: brace-matched length = 328.
- Fix: split into rhythm/warning, attack, breach, messages and save steps.
- Files to touch: rotland/src/app/frame_camp_nights.rs
- Test: none (pure move; existing camp-night tests must pass).
- Size: M
- Depends on: none

## B045 Long function: `update_world` (302 lines)

- Kind: long-file
- Where: rotland/src/zombies/step.rs:30-331
- Problem: 302-line function.
- Proof: brace-matched length = 302.
- Fix: split into flow-field, far-LOD, near update and HUD-event steps.
- Files to touch: rotland/src/zombies/step.rs
- Test: none (pure move; existing zombie tests must pass).
- Size: M
- Depends on: none

---

## Appendix: complete long-file / long-function inventory

Files over 400 lines still in the tree (54). The ones marked (Bxxx) are entries above; the rest are listed here with their line count so the lead can turn them into fixer entries:

`rotland/src/horse_tame_play/tests.rs` 554, `rotland/src/boat_world/motor_ride_tests.rs` 525, `humanoid/src/core_tests.rs` 520, `world/src/camp_layout/tests.rs` 512, `world/examples/worldmap.rs` 510, `rotland/src/app/frame_input.rs` 506 (B035), `rotland_ui/src/gunsmith_ui/draw_upgrade.rs` 503 (B036), `rotland/src/app/state.rs` 503 (B037), `rotland_ui/src/menus/menus_draw/menus_draw_settings.rs` 496 (B038), `world/src/scatter.rs` 491, `game_camp/src/gunsmith/actions.rs` 490 (B039), `game/tests/all/companion_tests.rs` 490, `game/tests/all/guild_tests.rs` 484, `rotland/src/explosion_view.rs` 482, `game/tests/all/fishing_tests.rs` 481, `rotland/src/app/anim_shot.rs` 480, `game/tests/all/motor_boat_tests.rs` 480, `game_zombie/src/poi_zombies/manager.rs` 473 (B040), `game_camp/src/guild/companion/tick.rs` 473 (B041), `world/src/generator.rs` 472, `game/tests/all/camp_tests.rs` 471, `world/src/generator_contents.rs` 465, `game_camp/src/building/siege.rs` 464, `game_zombie/src/horde_tactics/pile.rs` 462, `rotland/src/camp_upgrade_view.rs` 460, `world/src/generator_world.rs` 456, `rotland/src/streaming_metro.rs` 456, `rotland/src/app/minimap_draw.rs` 455, `game/tests/all/dogs_tests.rs` 448, `rotland/src/region_banner.rs` 447, `game_zombie/src/horde_tactics/tactics.rs` 439, `rotland_ui/src/menus/theme.rs` 436, `game_zombie/src/zombie/brain.rs` 436, `world/src/metro/config.rs` 432, `rotland/src/boat_river_tests.rs` 431, `game/tests/all/camp_upgrades_tests.rs` 426, `world/src/metro/damage_tests.rs` 423, `game_camp/src/guild/companion/squad.rs` 423, `humanoid/src/aim.rs` 422, `rotland_ui/src/hub_ui/tests.rs` 421, `game/tests/all/economy_tests.rs` 421, `rotland/src/car_visuals.rs` 419, `rotland/src/app/bench.rs` 418, `rotland/src/app/frame_sim_zombies.rs` 416, `world/src/weather/mod.rs` 414, `game_camp/src/camp_nights/runtime.rs` 413, `game/tests/all/zombie_brain_tests.rs` 411, `humanoid/src/grip.rs` 409, `world/src/terrain_paint.rs` 408, `rotland_ui/src/metro_ui/draw_map.rs` 407, `rotland/src/boat_world.rs` 407, `game_player/src/vehicles/body.rs` 405, `game/tests/all/ride_clip_tests.rs` 402, `rotland/src/storage_play.rs` 401.

Functions over 80 lines: 219 were measured (brace-matched); the five largest are entries B041-B045. The next largest are `humanoid/src/boat_anim_tests.rs:56` and `:65` (test helpers, 337/328), `world/src/city/lots.rs:36 generate_lots` (265), `world/src/city/place.rs:101 place_street_props` (243), `rotland/src/app/frame_actors_combat/ranged.rs:5 step_ranged_and_projectiles` (236), `rotland/src/app/frame_actors.rs:84 update_actors` (234), `rotland/src/app/startup.rs:12 init` (229), `rotland/src/app/frame_ui/hub.rs:11 hub_panel` (229), `game_player/src/vehicles/body.rs:105 substep` (228), `rotland_ui/src/hud/draw.rs:9 draw_hud` (219), `rotland_ui/src/map_ui/draw.rs:45 draw_map` (218).

## Unsure (needs a check)

- `game_core/src/items/inventory.rs:245-247`: `remove(id, 0)` returns `false` while `remove_from_slot(index, 0)` (line 293) removes the whole stack. Which is intended? A caller doing `if inv.remove(id, n)` with `n == 0` sees a failure. Check the Godot `Inventory.cs` before changing.
- `game_player/src/survival/settings` / `data/survival.json`: `NeedStat::set` (need.rs:54) clamps with `value.clamp(0.0, self.def.max)`; if a data edit ever sets `max` below 0 this panics. Not a bug today.
- `game_world/src/horses/save.rs:120-137`: `to_save_with_health` writes the same `fed`/`saddled`/`hp`/`dead`/`flee_s` into every horse record and `from_save` reads care from the first. Today the game has one tamed horse; with two, the second would share the first's care. Not sure whether multiple horses are planned.
- `game_zombie/src/spawner.rs:211-213`: `scaled_max_active` treats `zombie_amount <= 0.0` as 1.0, so a 0 zombie difficulty still spawns one zombie's worth. Deliberate floor or bug? Owner call.
- `game_core/src/health.rs:68-72`: `set_current(0.0)` sets full health (a revive). Loading a save of a dead player would bring them back at full health. Intentional per the comment, but worth confirming with the load path.
- `game_core/src/loot/roller.rs:46-52`: `scale_rolls` with a negative `amount` still returns at least 1 roll. A negative loot multiplier is not expected from data, but the clamp hides it.
- `audio/src/library.rs:64-74`: the weapon-sound fallback returns `"pistol_shot"` / `"swing_light"` as ids; nothing checks those ids exist in `sounds.json`. If one is renamed the fallback is silent.
- `data/sounds.json` `car_door`, `car_horn`, `car_impact`, `dog_bark`, `zombie_attack`, `hit_wood`, `footstep_grass` are referenced from Rust by name fragments I did not fully trace; I only confirmed `ui_click` has no reference at all (B031).

## Owner decisions needed

- **"Keep half" on death keeps 2 of 5 stacks** (`game_core/src/difficulty/death_rule.rs:70-83`): `keep = len / 2` then `skip(keep)` removes the rest, so 5 stacks lose 3. Is that what "Keep half" should do (keep rounded down), or should it lose half (keep rounded up)?
