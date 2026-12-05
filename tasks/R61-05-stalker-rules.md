# R61-05: night stalker rules, data rows and night spawn cap (pure, wave 1)

Wave 1. Read first: `tasks/R61-common.md` (Night stalker and zombies; Shared names 05), `game_zombie/src/zombie/defs.rs` (whole, 117 lines: `ZombieDef` fields), `data/zombies.json` (one whole entry, e.g. `runner`, and the `behaviour` block), `data/special_zombies.json` (the `screamer` block as the style), `data/spawning.json` (the `types` block), `game_zombie/src/zombie/mod.rs` (the `pub mod` and `pub use` list), `game_zombie/src/spawner_config.rs:181-200` (the night table pick).

Test: stalker_

Files: game_zombie/src/zombie/stalker.rs, game_zombie/src/zombie/mod.rs, data/zombies.json, data/special_zombies.json, data/spawning.json, game/tests/all/stalker_tests.rs, game/tests/all/main.rs (LEAD LINE ONLY), tasks/R61-05-stalker-rules.md

## Goal
The stalker's numbers in data, its pure movement rule (creep while not seen, freeze while seen, rush when close), and the night-only spawn cap. No brain wiring and no spawn wiring here (task 11). No `SpecialKind` variant: the stalker is found by its id.

## Do
1. `data/zombies.json`: add a type `"stalker"` to `types`, copying the key set of an existing entry (all required keys of `ZombieDef`; `deny_unknown_fields` means no extra keys). Values (all NEW, tag them in a `_why` line if the file has `_why`, else in the task Worker notes):
   `maxHealth` 60, `wanderSpeed` 0.8, `chaseSpeed` 6.5, `sightRange` 30, `sightFovDeg` 100, `hearingMultiplier` 0.4, `attackRange` 1.6, `attackDamage` 30, `attackWindup` 0.5, `attackCooldown` 1.5, `loseTargetTime` 8, `xp` 40, `color` `"#2a2f3a"`, `models` `["zombie_stalker"]`. Add no `runClip` and no `clips` unless the copied entry has them.
2. `data/special_zombies.json`: add a block `"stalker"`:
   `{ "sneakSpeed": 1.6, "rushSpeed": 6.5, "rushRange": 12.0, "seenConeDeg": 55.0, "maxAlive": 1 }`, with a `_why` entry for each key: `new: DECISIONS 2026-12-05 (sneaky hunter, owner choice; numbers are lead defaults)`. Check whether the file has a `_why` block; if not, add one at the top with those lines.
3. `data/spawning.json` `types.night`: add `{ "id": "stalker", "weight": 0.03 }`. Do NOT add it to `types.day`, `city`, `metro` or any biome table: night only.
4. NEW `game_zombie/src/zombie/stalker.rs` (under 200 lines):
   - `pub const STALKER_ID: &str = "stalker";` (a name, not a number)
   - `pub fn is_stalker(kind: &str) -> bool` (`kind == STALKER_ID`).
   - `pub struct StalkerConfig { pub sneak_speed: f32, pub rush_speed: f32, pub rush_range: f32, pub seen_cone_deg: f32, pub max_alive: usize }` with `pub fn from_json(text: &str) -> Result<StalkerConfig, String>` reading the `"stalker"` block of `special_zombies.json` text (error text if a key is missing), and `validate` (speeds > 0, rush_range > 0, cone 0..=180, max_alive 1..=10).
   - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct StalkerStep { pub rush: bool, pub speed: f32 }`.
   - `pub fn stalker_step(cfg: &StalkerConfig, to_player_xz: Vec2, player_forward_xz: Vec2, dist: f32) -> StalkerStep`:
     - `dist <= rush_range` (horizontal distance): `rush = true`, `speed = rush_speed`. Rush ignores the cone: a close stalker always charges.
     - else, the player SEES it when the angle between `player_forward_xz` and the direction from the player to the stalker (`-to_player_xz`) is less than `seen_cone_deg`: `rush = false`, `speed = 0.0` (it freezes).
     - else (not seen): `rush = false`, `speed = sneak_speed` (creeps toward the player).
     - Zero-length vectors: treat as not seen (no NaN). Use `Vec2::normalize_or_zero`.
   - `pub fn may_spawn(alive: usize, max_alive: usize, is_night: bool) -> bool` = `is_night && alive < max_alive`.
5. `game_zombie/src/zombie/mod.rs`: `pub mod stalker;` and `pub use stalker::{is_stalker, StalkerConfig, StalkerStep, stalker_step, may_spawn};` if the tests use them through `game::`.

## Tests (`game/tests/all/stalker_tests.rs`, NEW; prefix `stalker_`)
- `stalker_json_zombie_row_loads_as_zombie_def` (the real `data/zombies.json` parses; `types["stalker"].models == ["zombie_stalker"]`; use the existing loader in `defs.rs`).
- `stalker_json_special_block_loads` (values from step 2).
- `stalker_validate_rejects_zero_speed_and_bad_cone` (speed 0, cone 200, max_alive 0 are errors).
- `stalker_is_only_the_stalker_id` (`is_stalker("stalker")` true; `"walker"`, `"screamer"`, `"Stalker"` false).
- `stalker_step_rushes_when_close_even_if_seen` (dist 5, player looking straight at it: rush, speed 6.5).
- `stalker_step_freezes_when_seen_far_away` (dist 20, player looking at it: speed 0, not rush).
- `stalker_step_creeps_when_not_seen` (dist 20, player looking away: speed 1.6).
- `stalker_step_from_behind_creeps_up` (stalker behind the player: not seen, creeps).
- `stalker_step_zero_vectors_do_not_give_nan` (zero direction: speed is finite).
- `stalker_may_spawn_needs_night_and_room` (4 cases).
- `stalker_night_table_has_it_and_day_table_does_not` (real `data/spawning.json`: `types.night` contains `stalker`, `types.day` does not; weight 0.03).

## Do not
- No `SpecialKind` variant. No brain code (task 11). No model (task 06). No spawn code (task 11). No save key.
- No number in Rust except the names; every number is in JSON.

## Worker notes
- (fill in: files, LEAD LINE (`game/tests/all/main.rs`), the `pub use` lines the facade needs, the JSON key list you added to `zombies.json` and the `_why` lines you wrote)
