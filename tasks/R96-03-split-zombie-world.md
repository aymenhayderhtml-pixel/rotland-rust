# R96-03: Split long files, group C (game_zombie herds, world metro climb)

Plan: `docs/PLAN_2.0.md` (R96 row). Rules: `tasks/R96-common.md` (READ IT FIRST: pure move, hub keeps old path, no parent edits). Rules: `AGENTS.md`, `tasks/LEAD.md`.
No `Test:` line. No new tests, no new numbers, no data changes.

Files: game_zombie/src/wandering_herds/manager.rs, game_zombie/src/wandering_herds/manager/, world/src/metro/climb.rs, world/src/metro/climb/

Do NOT edit `game_zombie/src/wandering_herds/mod.rs`, `game_zombie/src/lib.rs`, `world/src/metro/mod.rs`, `world/src/lib.rs`. They are lead-owned and not needed (the hub files keep their names).
Existing siblings: `wandering_herds/` has `config.rs`, `route.rs`, `state.rs`, `tests.rs`. `metro/` has many files, including `climb_hulls.rs`, `climb_tests.rs`. Do not reuse those names for children (children are `manager/*.rs` and `climb/*.rs`).

## Start check
1. `git log --oneline -1` must show `96f45f53` or later. Else `git merge --ff-only main` on your branch.
2. Own git worktree. Run `tools/seed_target.sh` once. Never touch `main`. Never push. Never `git add -A`.

## 1. game_zombie/src/wandering_herds/manager.rs (651 lines)
Hub `manager.rs` keeps: the `use` lines (1-14), `mod` lines, the two consts `FORMATION_ANGLE` and `RNG_SEED_SALT` (15-16, `pub(super)`), the structs `MegaHerdSpawn`, `MegaHerdOrders`, `MegaHerdWarning` (20-44), `pub struct MegaHerdManager` (45-54), `impl` with `new`, `config`, `graph`, `herds`, `herds_mut`, `camp_exclusion_radius` (55-101). Target about 110 lines.
Children, each an `impl MegaHerdManager` block (Rust allows several impl blocks; private fields are visible to child modules):
- `manager/rng.rs`: `next_u32`, `next_f32` (102-112), free fn `xorshift_unit` (646-651).
- `manager/spawn.rs`: `populate_initial` (113-169), `pick_spread_start` (170-186), `build_spawn_batch` (484-517), `reconcile_spawned` (518-531).
- `manager/goals.rs`: `pick_goal_from` (187-202), `advance_new_goal` (420-438), `replan_from_nearest` (439-466), `waypoint_pos` (467-472), `clamp_outside_camp` (473-483), free fn `advance_towards` (636-645).
- `manager/noise.rs`: `apply_noises` (203-261), `nearby_warnings` (555-575).
- `manager/step.rs`: `step` (262-369), `step_far_all` (370-419), `sync_active_centroid` (532-542), `leader_target` (543-554).
- `manager/save.rs`: `to_save_state` (576-596), `from_save_state` (597-635).
Make a moved item `pub(super)` (or keep `pub`) so the hub or a sibling can call it. Keep `pub` items at the same path (`wandering_herds::manager::MegaHerdManager` etc.).

## 2. world/src/metro/climb.rs (524 lines)
Hub `climb.rs` keeps: the `use` lines, `mod` lines, `pub use crate::metro::climb_hulls::climb_hull_boxes;` (line 23), the consts `DEFAULT_FLOOR_HEIGHT` ... `FNV_PRIME` (25-32, keep the `// data:` and `// new:` tags exactly), and `pub use` of every old `pub` item so callers (`metro::climb::climb_in_chunk`, `metro::climb::ClimbConfig`, ...) still compile. Check any inline `mod tests` or `#[path]` at the end of the file and keep it in the hub.
- `climb/types.rs`: `ClimbKind` (35-44), `StopKind` + impl (45-62), `ClimbTower` (63-72), `ClimbLadder` (73-80), `ClimbBox` (81-88), `ClimbChunk` (89-98). Keep the derive and doc lines above each item.
- `climb/config.rs`: `FloorCrateEntry` (99-109), `ClimbTowersCount` (110-115), `StopFloorsConfig` (116-122), `StopKindWeight` (123-129), `MastConfig` (130-139), `ClimbConfig` and its Default (140-184).
- `climb/towers.rs`: `roof_deck_y` (185-191), `climb_towers` with its `Memo` struct (192-210), `compute_climb_towers` (211-255), `pick_district_towers` (256-282), `far_enough` (283-286), `faces_avenue` (287-291), `build_climb_tower` (292-311).
- `climb/stops.rs`: `pick_stop_floors` (312-335), `pick_weighted_stop` (336-351).
- `climb/chunk.rs`: `climb_in_chunk` (352-360), `climb_in_chunk_with` (361-433), `push_floor_digits` (434-443), `push_ladder_segs` (444-451), `push_mast` (452-487), `module_size_at` (488-504), `local_to_world` (505-509), `mix_seed` (510-524).
Consts used by several children: make them `pub(super)`.

## Checks before you commit
- The gate: `tools/gate.sh --task tasks/R96-03-split-zombie-world.md --quick` while fixing, then the full run until `GATE: PASS`.
- Each new file under 400 lines (aim 300). `manager.rs` and `climb.rs` become hubs of about 110 and 80 lines.
- Item check (rule 15 in common) for both old files: every `fn|struct|enum|impl|const|type` name appears once in the new set.
- Commit once: `git add` only the files in `Files:`. Message: `R96-03: split herds manager and metro climb long files`.

## Worker notes
- Done (2 of 2 files split):
  - game_zombie/src/wandering_herds/manager.rs 110 (hub: uses, consts, structs, `new`, getters); manager/rng.rs 21, spawn.rs 124, goals.rs 91, noise.rs 84, step.rs 185, save.rs 63. Hub has `use goals::advance_towards; use rng::xorshift_unit;` (private, for the children). Moved methods are `pub(super)`.
  - world/src/metro/climb.rs 46 (hub: uses, consts, `pub use` of every old public item); climb/types.rs 64, config.rs 88, towers.rs 129, stops.rs 40, chunk.rs 176. Hub has `pub(crate) use chunk::module_size_at;` (was `pub(crate)`) and `use chunk::mix_seed;` (used by towers.rs).
- Shared lines needed: none (no parent mod.rs or lib.rs change).
- Item check: all old items appear once (extras are only split `impl` blocks).
- Gate `--quick` PASS. Full gate run as part of R96-01 (clippy PASS, test PASS). Scope check: see R96-01 notes.
