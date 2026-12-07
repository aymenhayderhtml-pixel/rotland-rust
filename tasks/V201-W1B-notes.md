# v2.0.1 Wave 1-B Notes

## Entries

- **B004 (`From<(u64, Vec3, bool)>` for `ActiveZombie` ignores the bool)** — **SKIPPED**
  - Why: `docs/BUGS_2.0.1.md` points to `game_zombie/src/spawner.rs`, but `ActiveZombie` and `impl From<(u64, Vec3, bool)> for ActiveZombie` actually live in `game_zombie/src/spawner_config.rs` (lines 291–295), which is outside the allowed files to edit.
- **B005 (Buying ignores whether the wallet spend succeeded)** — **FIXED**
  - File: `game_camp/src/economy/rules.rs`
  - Change: `buy` now checks `if !wallet.try_spend(total_cost) { return 0; }` before adding items to `bag` and taking them from `stock`.
  - Tests: none added (per `B005`, defensive guard; existing economy tests pass).
- **B006 (`impl Eq for TraderStock` is not justified)** — **SKIPPED**
  - Why: Removing `impl Eq for TraderStock {}` in `game_camp/src/economy/trader.rs` fails clippy/compilation because `GunsmithStock` in `game_camp/src/gunsmith/stock.rs` (line 21) derives `Eq` while holding `ShopStock` (`pub type ShopStock = TraderStock;`). Fixing it requires also editing `game_camp/src/gunsmith/stock.rs`, which is outside the allowed files to edit.
- **B033 (Start inventory marks itself changed twice)** — **FIXED**
  - File: `game_core/src/items/start.rs`
  - Change: Removed the redundant `inventory.clear_changed();` and `inventory.set_changed();` calls in `start_inventory_from_path`, since `inventory.add(&entry.id, entry.count)` already marks the inventory changed.
  - Tests: none added (covered by existing `starting_inventory_matches_json`).
- **Owner decision (2026-12-07): "Keep half" on death keeps the bigger half** — **FIXED**
  - File: `game_core/src/difficulty/death_rule.rs`
  - Change: Changed `let keep = non_empty_slots.len() / 2;` to `let keep = non_empty_slots.len().div_ceil(2);` in `DeathRule::KeepHalf` handling (and updated the `KeepHalf` doc comment).
  - Tests added/changed: `game/tests/all/difficulty_tests.rs` — added `death_rule_keep_half_rounds_up_kept_stacks` covering 0 stacks (keep 0), 1 stack (keep 1), and 5 stacks (keep 3, lose 2), alongside the existing 4-stack test `death_rule_keep_half_removes_half_stacks` (keep 2, lose 2).

## Verification

- Test count: `3263 passed`
- Gate result: `GATE: PASS`
