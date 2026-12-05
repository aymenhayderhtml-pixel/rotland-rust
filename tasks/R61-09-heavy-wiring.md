# R61-09: heavy carry wiring (walking slowdown) (wave 3)

Wave 3. Read first: `tasks/R61-common.md` (Speed; Shared names 03), `tasks/R61-03-heavy-salvage.md` (what `heavy_carry.rs` gives), `rotland/src/app/frame_actors_move.rs:180-245` (the on-foot branch and the crawl multiplier; the branch `} else {` near `:227`), `game_player/src/player.rs:155-165` and `:232-240` (`apply_water_movement` sets `speed_multiplier`; `update` uses it), `rotland/src/app/frame_water.rs` (where the water result is applied each frame: grep `apply_water_movement`).

Test: heavy_wiring_

Files: rotland/src/app/frame_actors_move.rs, rotland/src/heavy_carry_play.rs, rotland/src/heavy_carry_play_tests.rs, tasks/R61-09-heavy-wiring.md

(4 files. `frame_actors_move.rs` is 356 lines: keep the change to one call line plus the save/restore pattern that is already there.)

## Goal
Carrying at least one heavy item slows walking on foot by `heavySpeedMul` (data/carry.json). The multiplier goes AFTER the water and crawl multipliers, so it multiplies them. It is NOT applied while riding a horse, a boat or in a car, and not while climbing or vaulting.

## Do
1. `rotland/src/heavy_carry_play.rs` (NEW, under 120 lines):
   - `pub fn heavy_mul_for_player(inv: &Inventory, items: &ItemRegistry, cfg: &HeavyCarryConfig) -> f32`: calls `game_player::heavy_carry::carries_heavy` and `heavy_speed_mul`.
   - `pub fn load_config() -> HeavyCarryConfig`: reads `paths::repo_path("data/carry.json")` (never `env!("CARGO_MANIFEST_DIR")`), calls `from_json` and `validate`; on error, logs `log::warn!` and returns the default from JSON? NO: it must not hide a bad file. Return the error text in a `Result` and let the caller `expect`-free `log::error!` then use `speed_mul = 1.0` (no slowdown) and say so in Worker notes. The config is loaded ONCE (store it in a `OnceLock` inside this file).
   - `pub fn walk_mul_with_heavy(base_mul: f32, heavy_mul: f32) -> f32` = `(base_mul * heavy_mul).max(MIN_WALK_MUL)` where `MIN_WALK_MUL` is 0.3 (the same floor as `validate`; tag `// new: DECISIONS 2026-12-05 (walking never stops)`).
2. `rotland/src/app/frame_actors_move.rs`, the on-foot `else` branch (around `:227-240`): after the crawl multiplier is applied and before `p.update(...)`, multiply `p.speed_multiplier` by `heavy_mul` (use `heavy_carry_play::heavy_mul_for_player(&play_state.inventory, items, &cfg)` only when `play.play` exists; if there is no play state, use 1.0). The saved value is restored after `p.update` exactly as the existing code does. Do not change the branch condition.
   - The player's inventory is `play_state.inventory` (as used in `frame_world/gun.rs` and `frame_ui/hub.rs`). Check the registry name used there (grep `items` / `registry` in `frame_actors_move.rs`; if the frame has no item registry, get it the same way `frame_ui/hub.rs` does, and say how in Worker notes).
3. Riding and driving: the branch is only the on-foot branch, so a horse, boat or car ride never gets the multiplier. Check that the boat-ride and horse-ride branches are not the `else` you edit (they must not be).
4. The multiplier is a number from data only. No save key. No HUD text.

## Tests (`rotland/src/heavy_carry_play_tests.rs`, NEW, `#[cfg(test)]`, prefix `heavy_wiring_`)
- `heavy_wiring_no_heavy_item_gives_one` (`heavy_mul_for_player` on a bag with `wood`: 1.0).
- `heavy_wiring_heavy_item_gives_config_value` (a bag with `fuel_can`: 0.8).
- `heavy_wiring_walk_mul_never_below_floor` (`walk_mul_with_heavy(0.4, 0.5)` gives 0.3, the floor).
- `heavy_wiring_order_is_water_then_crawl_then_heavy` (`walk_mul_with_heavy(water * crawl, heavy)` equals `water * crawl * heavy` for normal values: a pure check that the product is the same in any order, plus the floor).
- `heavy_wiring_bad_config_falls_back_to_no_slowdown` (feed `load_config_from(text)` a broken JSON: returns 1.0 and an error text; make `load_config_from(text: &str) -> Result<HeavyCarryConfig, String>` the testable core).

## Do not
- No change to the water code, the crawl code, `player.rs`, or the horse / boat / car branches.
- No sound. No logging except the one `log::error!` for a bad config file.

## Worker notes
- Files changed: `rotland/src/heavy_carry_play.rs` (new), `rotland/src/heavy_carry_play_tests.rs` (new), `rotland/src/app/frame_actors_move.rs` (one `if let` block, 6 lines, in the on-foot `else` branch of `step_locomotion`, right after the crawl multiplier and before `p.update`), this task file.
- Registry source: `play_state.items` (`Arc<ItemRegistry>`) and `play_state.inventory`, read from `play.play` (the `PlayState` in `PlaySide`), the same as `frame_ui/hub.rs`. No new registry load.
- Where the multiply goes: `frame_actors_move.rs`, in the on-foot `else` branch: `if let (Some(ps), true) = (play.play.as_ref(), actors.riding.is_none())` then `p.speed_multiplier = walk_mul_with_heavy(p.speed_multiplier, heavy)`. The existing save/restore around `p.update` is unchanged. The branch condition is unchanged. The water multiplier is set earlier each frame, so the product order is water, crawl, heavy.
- Riding: the branch already skips the car, boat and horse cases (the caller passes `in_car || in_boat || horse_busy || getting_up`, and `step_locomotion` does nothing for `in_car`). The extra `actors.riding.is_none()` check is a second guard.
- Deviation from the brief (decided by the helper): `walk_mul_with_heavy` is `(base * heavy).max(0.3).min(base)`, not just `.max(0.3)`. Reason: crawling in water is `0.35 * water`, which can be below 0.3; a plain floor would speed such a walk up when carrying a heavy item. The `min(base)` never raises a speed. Tests `heavy_wiring_walk_mul_never_below_floor` cover both cases.
- Logging: the one `log::error!` in `config_or_no_slowdown` (bad `data/carry.json` → multiplier 1.0) is the only log.
- Config: `load_config()` reads `paths::repo_path("data/carry.json")` once (`OnceLock`); `load_config_from(text)` is the testable core (parse + validate).
- Number tagging: `MIN_WALK_MUL` 0.3 tagged `// new: DECISIONS 2026-12-05 (walking never stops)`. The 0.8 in `heavy_wiring_heavy_item_gives_config_value` is a test value; the real 0.8 is read from `data/carry.json`.
- LEAD LINES (added only for the gate, then reverted; the lead must add them):
  - `rotland/src/main.rs`: `mod heavy_carry_play;` (placed before `mod metro_subway;`), and `#[cfg(test)] mod heavy_carry_play_tests;` (placed before `#[cfg(test)] mod metro_subway_tests;`).
  - `game/src/lib.rs`: add `heavy_carry,` to the `pub use game_player::{ ... }` list (after `guns,`). Without it `game::heavy_carry` does not resolve (the facade does not re-export it yet). This is a facade re-export line, not a `mod` line.
- Gate: quick run: clippy PASS, test PASS (6, `heavy_wiring_`). Full run: clippy PASS, test PASS (2813 passed). The only check failure is scope, caused by the two lead lines above (reverted now). Numbers and unused checks PASS.
- Known issues: none in the code. `assets/models.pack` was copied into this worktree (gitignored, not committed) for the test run.
- Open question: none. Not run in the game (task says only task 12 does).

## Gate report
- date: 2026-12-05
- base: main
- files changed (5): game/src/lib.rs, rotland/src/app/frame_actors_move.rs, rotland/src/heavy_carry_play.rs, rotland/src/heavy_carry_play_tests.rs, rotland/src/main.rs
- tests passed: 2813
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
