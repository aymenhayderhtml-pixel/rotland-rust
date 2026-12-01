# R51-02: horse config (`data/horse.json`), taming rules, follow/stay, save list

Wave 1. Read first: `tasks/R51-common.md`, `game_world/src/dogs/{dog,dog_update,food,mode,save}.rs`, `data/items.json`.

Test: horse_taming

Files: data/horse.json, game_world/src/horses/mod.rs, game_world/src/horses/config.rs, game_world/src/horses/state.rs, game_world/src/horses/taming.rs, game_world/src/horses/follow.rs, game_world/src/horses/save.rs, game/tests/all/horse_taming_tests.rs, tasks/R51-02-taming-rules.md

## Goal
Create `data/horse.json` and pure, thoroughly tested Rust rules in `game_world/src/horses/` for horse coats, taming (careful approach, 3 feeds with `apple`/`carrot`/`wheat`, trust 0-100, eat pause, sprinting/noise scare + rear/flee), follow/stay + out-of-view catch-up teleport, and list-based saving.

## Do
1. `data/horse.json`: add every key from the `R51-common.md` Data keys table plus a `"_why"` object citing `DECISIONS 2026-12-01` or `items.json`.
2. `horses/config.rs`: `HorseConfig` (`Deserialize`, `#[serde(rename_all = "camelCase", default)]`, `Default` matching `data/horse.json` with `// data: horse.json <key>` tags, `from_repo() -> Result<Self, String>` using `paths::repo_path("data/horse.json")`). Validate ranges (`feeds_needed > 0`, `walk_speed_mps > 0.0`, etc.).
3. `horses/state.rs`: `HorseCoat { Bay, Chestnut, Black, Dapple }` (`model_name`, `label`, `from_str_loose`, `all()`), `HorseMode { #[default] Follow, Stay }`, `TamedHorse`, `WildTameState { trust: f32, feeds: u32, eat_timer: f32, feed_cooldown: f32, calm_trust: f32, spooked: bool, spook_timer: f32 }`, `TameOutcome`.
4. `horses/taming.rs`:
   - `try_feed(state, dist, bag, cfg) -> Result<String, &'static str>`: checks `dist <= cfg.feed_range_m`, `!state.spooked`, `state.eat_timer <= 0.0`, `state.feed_cooldown <= 0.0`; removes 1 item from `cfg.food_items` (`apple`, `carrot`, `wheat`) using `bag.has`/`bag.remove`; increments `state.feeds`, sets `eat_timer = cfg.eat_seconds`, `feed_cooldown = cfg.feed_cooldown_sec`, adds `cfg.feed_trust_gain` (clamped 0..=100). Returns the consumed item id.
   - `tame_tick(...) -> TameOutcome`: ticks `eat_timer`, then `feed_cooldown` (only after eating ends) and `spook_timer`. Scares (running, noise) are checked even while it eats and go through `scare(...)` (common LEAD FIXES 2-4); `rear` = `dist <= cfg.rear_range_m`. If it isn't scared or eating, and the player is calm within `cfg.approach_range_m`, it gains `crouch_trust_per_sec` or `walk_trust_per_sec` up to `calm_trust_max` in total. When it isn't eating, `feeds >= feeds_needed` and `trust >= 100.0`, returns `Tamed`.
   - `apply_shot_scare(state, dist, cfg) -> TameOutcome`: lowers trust by `cfg.shot_trust_loss` and returns `Spooked`.
5. `horses/follow.rs`: `follow_step(horse: &mut TamedHorse, player_pos: Vec3, player_forward: Vec3, dt: f32, cfg: &HorseConfig) -> Vec3`:
   - `Stay`: velocity 0, clip `"idle"`.
   - `Follow`: target = `behind_player(player_pos, player_forward, cfg.follow_distance_m)`. If `dist_to_player > cfg.teleport_distance_m`: teleport **only** if horse is NOT in front of the player (`(horse.position - player_pos).normalize_or_zero().dot(flat_fwd) < 0.35`); place at `player_pos - flat_fwd * cfg.teleport_behind_m` (never in view!). When moving: use `walk_speed_mps` (`"walk"`), `trot_speed_mps` (`"trot"`), or `gallop_speed_mps` (`"gallop"`) beyond `catch_up_distance_m`.
6. `horses/save.rs`: `HORSE_SAVE_ID = "horses"`, `HorseSaveData { horses: Vec<HorseRecord>, tamed_wild_ids: Vec<u64> }`, `to_save`, `from_save` (handles empty/missing/garbage safely, preserves list).
7. `game/tests/all/horse_taming_tests.rs`: test `from_repo() == Default`, all food items exist in `data/items.json`, careful 3-feed tame takes 60-120 s of sim time both crouching and walking, sprinting & gunshot lower trust and trigger `Spooked { rear: true }` when close and `rear: false` when far, missing food/out-of-range refuses feed without consuming items, follow catches up, teleport NEVER fires when horse is in front of view and always lands behind player, save round-trip & missing/old save returns empty list.

## Shared lines (revert before commit; list in Worker notes)
- `game_world/src/lib.rs`: `pub mod horses;` and `pub use horses::*;`
- `game/src/lib.rs`: `pub use game_world::horses;` and `pub use game_world::horses::*;`
- `game/tests/all/main.rs`: `mod horse_taming_tests;`

## Required checks
- `tools/gate.sh --task tasks/R51-02-taming-rules.md` in FOREGROUND -> `GATE: PASS` (every new `pub` item used/tested).

## Do NOT touch
`world/`, `rotland/`, `rotland_ui/`, `tools/blender/`, `assets/`, `data/items.json`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Follow `R51-common.md` LEAD FIXES 1-4 (trust, running, noise, one scare = one loss, `scare`). They replace the scare and calm rules in step 4.
- Extra tests: sprinting beside the horse for 5 s costs `scareTrustLoss` only once; `spooked` clears after the timer and feeding works again; a horse scared after 3 feeds can still be tamed with more food; calm time alone never gives more than `calmTrustMax`; walking at 5.5 m/s with `sprinting = false` doesn't scare it; a shot plus its own noise in the same frame costs `shotTrustLoss` only.
- The "in view" check in `follow_step` uses the forward vector it is given. 06b passes the CAMERA's forward, so write that in the doc comment.

## Worker notes
- **Files added/changed:**
  - `data/horse.json`: 32 original keys + 5 gait hysteresis keys (`walkStartDistanceM: 2.2`, `trotDownDistanceM: 2.4`, `trotUpDistanceM: 8.2`, `gallopDownDistanceM: 9.0`, `gallopUpDistanceM: 16.0`) + `"_why"` citing `DECISIONS 2026-12-01` and `data/items.json`.
  - `game_world/src/horses/config.rs`: `HorseConfig` (`camelCase`, `Default` matching `data/horse.json` with `// data: horse.json <key>` tags, `from_repo()`, `from_file()`, `from_json()`, `validate()` including `stop < walkStart`, `trotDown < trotUp`, `gallopDown < gallopUp`).
  - `game_world/src/horses/state.rs`: `HorseCoat`, `HorseMode`, `TamedHorse`, `WildTameState`, `TameOutcome`.
  - `game_world/src/horses/taming.rs`: `scare`, `apply_shot_scare`, `try_feed`, `tame_tick` implementing `R51-common.md` LEAD FIXES 1-4.
  - `game_world/src/horses/follow.rs`: `follow_step(horse: &mut TamedHorse, player_pos: Vec3, camera_forward: Vec3, free_spot: &dyn Fn(Vec3) -> Option<Vec3>, cfg: &HorseConfig) -> Vec3` (removed unused `behind_player` and `_dt`). Follow target is `follow_distance_m` along the player-to-horse line (falling back to `-camera_forward` when overlapping); `camera_forward` is used only for the in-view check (`dot >= 0.35`) and behind-view teleport candidate passed to `free_spot`; current-gait hysteresis avoids clip flicker; teleport lands on `free_spot` exact point (including height) and rejects `None` or in-view spots (nothing moves).
  - `game_world/src/horses/save.rs`: `HORSE_SAVE_ID = "horses"`, `HorseRecord`, `HorseSaveData`, `to_save`, `from_save` (handles missing/empty/malformed JSON safely).
  - `game_world/src/horses/mod.rs`: module re-exports (`follow_step` without `behind_player`).
  - `game/tests/all/horse_taming_tests.rs`: 11 tests including rework tests (a) 360-deg camera orbit does not move idle horse, (b) 30 s dt=1/60 runs at 2.0/4.0/7.0 m/s + stop-to-idle, (c) `free_spot` teleport (`None`, exact point+height, reject in-view spot, in-view horse never teleports).
- **Exact shared lines (reverted before commit):**
  - `game_world/src/lib.rs`:
    `pub mod horses;` (after `pub mod guns_fire;`)
    `pub use horses::*;` (after `pub use guns_fire::*;`)
  - `game/src/lib.rs`:
    `pub use game_world::{animals, crows, dogs, grenade, guns_fire, horses, melee, melee_guard, projectiles, radio, safe_house};`
    `pub use game_world::horses::*;` (after `pub use game_world::grenade::*;`)
  - `game/tests/all/main.rs`:
    `mod horse_taming_tests;` (after `mod horde_tests;`)
- **Verification & measurements:**
  - Pre-fix failures observed on old `follow_step`: `horse_taming_follow_camera_orbit_does_not_move_idle_horse` failed at step 17 (`Vec3(1.5747129, 0.0, -0.28333572) != Vec3(0.0, 0.0, 0.0)`) and `horse_taming_follow_gaits_have_no_flicker` failed; old `follow_step` lacked `free_spot`.
  - Post-fix with shared lines applied: `clippy: PASS`, `test: PASS (2026 passed)` (all 11 `horse_taming_tests`), `numbers: PASS`, `unused: PASS`, `scope: FAIL` only on the 3 shared files.
  - Gait stability (30 s, `dt = 1/60`): `2.0 m/s` = 3 clip changes, shortest gait in `[2.80, 3.10] s`; `4.0 m/s` = 2 total changes (0 after 5 s), shortest gait `2.517 s`; `7.0 m/s` = 11 total changes, shortest gait in `[1.00, 1.25] s`; taming times crouching `~68.0 s`, walking `~89.45 s`.
- **Wiring notes:**
  - 06b passes `camera_forward` and `&|cand| ...` (`free_spot` checking ground/walls/water) to `follow_step`; `follow_step` returns horizontal velocity (`Vec3` m/s) for `CharacterMover` and sets `horse.position` on teleport.
  - On gunshot, call `apply_shot_scare` before `tame_tick` on the same frame so the shot noise refreshes `spook_timer` without deducting `scare_trust_loss` again.
- **Known issues:** None.

## Gate report
- date: 2026-12-01
- base: main
- files changed (9): data/horse.json, game/tests/all/horse_taming_tests.rs, game_world/src/horses/config.rs, game_world/src/horses/follow.rs, game_world/src/horses/mod.rs, game_world/src/horses/save.rs, game_world/src/horses/state.rs, game_world/src/horses/taming.rs, tasks/R51-02-taming-rules.md
- tests passed: 2015
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
