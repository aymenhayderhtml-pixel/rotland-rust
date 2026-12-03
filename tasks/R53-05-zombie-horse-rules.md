# R53-05: pure zombie targeting rule for the horse (who a zombie goes for)

Wave 1 (pure, compiles alone). Read first: `tasks/R53-common.md` (Lead defaults: zombie hits and targeting; Shared names: `game_zombie/src/horse_target.rs`), `game_zombie/src/lib.rs` (lead adds `pub mod horse_target;`), `game_zombie/src/zombie/defs.rs` (lines 20-30: `attack_range`, `attack_damage`, `attack_cooldown`), `rotland/src/app/frame_team.rs` (lines 25-26 `MIN_ATTACK_COOLDOWN` value, 187-200 the teammate hit formula), `game_zombie/src/spawner_config.rs` or another `game_zombie` file that reads its own `data/*.json` (copy its `from_repo` pattern; check the file name and the `paths` use).

Test: horse_target

Files: game_zombie/src/horse_target.rs, game/tests/all/horse_target_tests.rs, data/horse_targeting.json, tasks/R53-05-zombie-horse-rules.md

## Goal
Pure rules that decide whether a zombie goes for the player or for the owned horse, and how fast a zombie hurts a horse. No brain change, no game state. R53-06 calls these.

## Do
1. `data/horse_targeting.json` with a `_why` block (source: `DECISIONS 2026-12-03 (R53 danger)`; owner: zombies hurt the horse, not inside camp; wild horses ignored) and keys: `aggroRangeM` 15.0 (new), `hitRangeM` 2.0 (new), `minAttackCooldownSec` (the value of `MIN_ATTACK_COOLDOWN` in `rotland/src/app/frame_team.rs:25`, tag it in the `_why`), `wildHorsesIgnored` true (owner default; a flag only, no code path reads it in R53).
2. `game_zombie/src/horse_target.rs`:
   - `pub struct TargetConfig` (`from_repo() -> Result<Self, String>`, `Default`, same numbers as the file).
   - `pub enum ZombieTarget { Player, Horse }` (Copy, Debug, PartialEq).
   - `pub fn pick_target(zombie_xz: [f32; 2], horse_xz: [f32; 2], player_xz: [f32; 2], horse_in_camp: bool, cfg: &TargetConfig) -> ZombieTarget`: `Horse` only when `!horse_in_camp`, the horse is within `aggroRangeM` of the zombie (planar), and the horse is strictly nearer to the zombie than the player is. Otherwise `Player`. Use squared distances (no sqrt in the hot path).
   - `pub fn in_hit_reach(zombie_xz, horse_xz, cfg) -> bool`: planar distance <= `hitRangeM`.
   - `pub fn horse_hit_per_second(attack_damage: f32, attack_cooldown: f32, min_cooldown: f32) -> f32` = `attack_damage / attack_cooldown.max(min_cooldown)` (same as the teammate pass). Return 0.0 for a negative damage.
   - Every number: `// data: horse_targeting.json <key>` or the constant's own tag.
3. Tests (`game/tests/all/horse_target_tests.rs`, must be able to FAIL):
   - zombie 10 m from the horse, player 50 m away: `Horse`; the same with the horse 16 m away: `Player`;
   - horse 5 m from zombie, player 4 m from zombie: `Player` (the player is nearer);
   - `horse_in_camp` true with the horse 3 m away: `Player`;
   - exactly 15.0 m: `Horse` (inclusive), 15.01 m: `Player`;
   - `in_hit_reach` at 2.0 m true, 2.01 m false;
   - `horse_hit_per_second(20.0, 1.0, 0.5)` = 20.0; `(20.0, 0.1, 0.5)` = 40.0 (the cooldown is clamped to 0.5: 20/0.5 = 40); `(-5.0, 1.0, 0.5)` = 0.0;
   - `TargetConfig::from_repo()` loads `aggroRangeM` 15.0 and `hitRangeM` 2.0;
   - the zombie types in `data/zombies.json` (read the file in the test) all have an `attack_damage` > 0 when turned into a rate: skip if the file layout makes this awkward, and say so in Worker notes.

## Required checks
- `tools/gate.sh --task tasks/R53-05-zombie-horse-rules.md` in the FOREGROUND until `GATE: PASS`.
- No pictures. No game run.

## Do NOT touch
`game_zombie/src/lib.rs` (lead adds `pub mod horse_target;`), `game_zombie/src/zombie/*` (no brain change in R53-05), `rotland/`, `game_world/`, `game_player/`, `humanoid/`, `game/src/`, `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`.

## Worker notes
- Config file: `data/horse_targeting.json` (read by `TargetConfig::from_repo()` via `paths::repo_path`).
- Shared lines the LEAD must add (I added them only to run the gate, then reverted):
  - `game_zombie/src/lib.rs`: after `mod flowfield_scan;` add `pub mod horse_target;`
  - `game/tests/all/main.rs`: after `mod shop_fixes_tests;` add `mod horse_target_tests;`
- Gate: clippy PASS, test PASS (2289 passed). Scope FAIL only because of the two shared lines above (expected until the lead adds them). Numbers and unused PASS.
- Gate needed `assets/models.pack` copied into the worktree (git-ignored). Without it three unrelated `horse_ride`/`horse_view` tests fail.
- Failing case first: the 15.01 m test pins the inclusive 15.0 m edge, so a `<` instead of `<=` would fail it.
- `MIN_ATTACK_COOLDOWN` value: 0.1 (`rotland/src/app/frame_team.rs:25`), copied to `minAttackCooldownSec`.
- Zombie data test: reads `data/zombies.json` `types` and checks every type's `attackDamage`/`attackCooldown` gives a positive rate. Done, not skipped.
- Not run: no game run, no pictures (none required).

## Gate report
- date: 2026-12-03
- base: main
- files changed (6): data/horse_targeting.json, game/tests/all/horse_target_tests.rs, game/tests/all/main.rs, game_zombie/src/horse_target.rs, game_zombie/src/lib.rs, tasks/R53-05-zombie-horse-rules.md
- tests passed: 2289
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
