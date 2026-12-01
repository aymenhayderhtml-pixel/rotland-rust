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
   - `tame_tick(...) -> TameOutcome`: ticks `eat_timer` and `feed_cooldown`. While `eat_timer > 0.0`, ignores calm/walk trust; loud noise (`radius >= cfg.loud_noise_min_radius_m` and `dist <= radius.max(cfg.scare_noise_range_m)`) or sprinting (`(sprinting || speed > cfg.sprint_threshold_mps) && dist <= cfg.scare_sprint_range_m`) scares the horse: lowers trust by `cfg.scare_trust_loss`, sets `spooked = true`, returns `Spooked { rear: dist <= cfg.rear_range_m, trust }`. Otherwise if calm (`dist <= cfg.approach_range_m`): crouching adds `cfg.crouch_trust_per_sec * dt`, slow walk (`speed <= cfg.slow_walk_max_mps`) adds `cfg.walk_trust_per_sec * dt`. When `state.feeds >= cfg.feeds_needed && state.trust >= 100.0`, returns `Tamed`.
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
