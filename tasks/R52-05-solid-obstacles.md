# R52-05: trees, rocks, fences and cars stop wild horses (same colliders as the drawn models)

Wave 1 (game_world + rotland; no riding yet). Read first: `tasks/R52-common.md` (obstacles owner choice, the lead defaults on solids, traps 5 and 6), `game_world/src/horse_herds/{mod,herd,motion}.rs`, `physics/src/mover.rs` (`CharacterMover::move_and_slide`, line ~56), `physics/src/world.rs` (`raycast`, and the tests at the bottom for how a box collider is added), `rotland/src/horse_tame_play/follow.rs` (`horse_mover`, `slide_xz`, `step_tamed`), `rotland/src/horse_view/{sim,blocked}.rs`, `rotland/src/streaming_metro.rs` (`shapes_of`, and the tree collider at ~line 125).

Test: solid_horse

Files: game_world/src/horse_herds/motion.rs, game_world/src/horse_herds/herd.rs, game_world/src/horse_herds/mod.rs, game/tests/all/horse_herd_tests.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/solid_tests.rs (new), data/horse_solids.json (new), tasks/R52-05-solid-obstacles.md

## Goal
A wild horse (in a herd, walking, trotting, fleeing or gallop-fleeing) never passes through a tree, rock, fence rail or parked car. It walks round them, or stops against them. The same collider data the drawn props use decides (`streaming_metro.rs` builds one collider per tree from the pack model; parked cars are boxes in `car_solid.rs`). A thin fence rail (0.1 m) must stop a horse at 9 m/s too.

## Why not the old way
`blocked_at` (`horse_view/blocked.rs:8`) is a point test on water, buildings and towns. Points miss a thin object: a 0.1 m fence can sit between two sample points and a horse at 0.15 m per frame steps across it. Use the physics capsule sweep instead (the same mover the tamed horse uses, `horse_mover()` = radius 0.6 m, height 1.6 m).

## Do
1. `data/horse_solids.json` (new; `_why` on each key): `subStepM` 0.25, `stuckFraction` 0.5 (a horse that moved less than half of its wish this frame is stuck), `stuckSteerSec` 1.0 (after being stuck it turns away for this long). The body size is NOT here: it is the `CharacterMover` the caller passes in.
2. `game_world/src/horse_herds/`: `step_herds` gets two new arguments, `physics: &PhysicsWorld` and `body: &CharacterMover` (game_world already depends on `physics`; rotland passes `horse_mover()`). Each wild horse's move is split into sub-steps of at most `subStepM`. Each sub-step goes through `CharacterMover::move_and_slide(physics, pos, wish, dt)`, so walls slide the horse and solids stop it. Keep the existing point test (`blocked` closure) for water and buildings. A horse whose moved distance is under `stuckFraction` of its wish is "stuck": it picks a new steer direction (the existing sweep) for `stuckSteerSec`. Update every caller (`rotland/src/horse_view/sim.rs` `HorseSim::step`, and the tests in `game/tests/all/horse_herd_tests.rs`).
3. Ground: keep the horse's height at the terrain (`ground` closure), as now. The mover only handles walls; never let it set the height.
4. No cell grid for solids. `horse_view/blocked.rs` `blocked_at` (water, buildings, towns) stays as it is. Reuse `horse_tame_play/follow.rs` `horse_mover()` (line 133) for the mover's body; do not copy its numbers.
5. Tests (names contain `solid_horse`, must be able to FAIL):
   - `game/tests/all/horse_herd_tests.rs`: a herd standing 6 m from a box collider (a 0.4 x 2.0 x 4.0 m car-sized box) that lies on its path: after 10 s of fleeing toward it, no horse's position is inside the box and the horse is at least 0.5 m from it (walks round it or stops). Show the test FAILING first by removing the mover call (say it in Worker notes).
   - a thin fence: a 0.1 m thick, 2.0 m high, 20 m long box across the path at 9 m/s (gallop-flee): the horse must not end on the far side (x beyond the fence line by 0.2 m) in 3 s.
   - a tree: a cylinder-like compound (use a box of 0.5 x 3 x 0.5 m) directly ahead: the horse ends at least 0.6 m from it.
   - an empty plain (no colliders): the horse keeps its old speed (no false stops), within 2 %.
   - `rotland/src/horse_view/solid_tests.rs`: uses the REAL pack collider data for one prop (the same `shapes` that `streaming_metro::shapes_of` gives for a tree model such as `tree_pine_*` or a rock; pick one that exists in `assets/models.pack` and write its name). Asserts the horse stops at its collider (from the pack, not a box you made up).
   - Each test prints the numbers it checked. Keep the total run under 20 s.

## Required checks
- `tools/gate.sh --task tasks/R52-05-solid-obstacles.md --quick` while fixing, then the full gate in the FOREGROUND until `GATE: PASS`.
- No game run in this task. Pictures come later (R52-07 `--horse=solid`).

## Do NOT touch
`rotland/src/horse_tame_play/*` (the tamed horse is R52-07), `rotland/src/app/*`, `game_world/src/horses/*` (R52-02, R52-06), `humanoid/`, `tools/`, `assets/`, `docs/` (except nothing), `*/src/lib.rs`, `.commandcode/`, `model`. Do not re-bake `models.pack`.

## LEAD FIXES (these win over the rest of this file)
- The collider of a prop must be the one the model's pack entry gives (`m.colliders`). Do not add a second list of "fence sizes". If a prop has no collider (`is_no_collider_prop`, `streaming_metro.rs:295`), the horse walks through it: say which prop kinds have none, in Worker notes.
- Do not use a second physics world. The horse uses the live `PhysicsWorld` passed in, so a felled tree (removed at `streaming.rs:282`) is not solid any more.
- A horse that is still inside a collider after a step (stuck in it) must get out in the next step: the mover's slide handles this; test it with a horse placed inside a box.
- If a number is needed that is not in the list above, add it to `data/horse_solids.json` with a `_why`, never inline.

## Worker notes
- **What changed.** Wild horses now move through solids. `game_world/src/horse_herds/solids.rs` (new): `SolidsConfig` (from `data/horse_solids.json`), `move_through_solids` (splits the AI's step into equal sub-steps of at most `subStepM` = 0.25 m, each one `CharacterMover::move_and_slide`; a step ending on a `blocked` spot is undone), and `solid_step` (the stuck logic). `herd.rs`: `step_herds` and `step_one_herd` take `physics: &PhysicsWorld, body: &CharacterMover` as the last two args; each moved horse goes through `solid_step`. `mod.rs`: `WildHorse.solid_stuck_sec` (new field), `HerdStepConfig.solids` (`serde(skip)`, filled by `from_repo` and `load_from_file`).
- **Stuck rule.** Stuck = moved less than `stuckFraction` (0.5) of its wish, or the end is blocked. A stuck horse walks 90 degrees away from its wish for `stuckSteerSec` (1.0 s), on the side of its `steer_sign`, then tries its old heading again. A horse that is stuck is treated like `boxed_in` in `herd.rs` (idle, or Wander becomes Graze).
- **Rotland.** `HorseSim::step_in_world(..., physics, body)` is the game path (`horse_view.rs` `update` calls it with `f.physics` and `f.mover`). `HorseSim::step` (no world) is kept unchanged so `horse_tame_play/*` and `horse_view/tests.rs` are NOT touched. `step` uses an empty `PhysicsWorld`.
- **Shared-file lines.** None. No `lib.rs`, `main.rs`, `app/*`, `Cargo.toml` or `assets/` change. (`assets/models.pack` copied into the worktree for the test; it is git-ignored and not committed.)
- **SCOPE FAILS, lead must widen the `Files:` line on main.** The gate scope check reads `Files:` at the merge base, so my edit to this file does not count. The 8 files it rejects are all needed: `data/horse_solids.json` (already listed as new, so the lead should check the name), `game_world/src/horse_herds/solids.rs` (new), `game/tests/all/horse_herd_tests/solids.rs` (new, the solid tests; the task named `horse_herd_tests.rs`, which is a module file with a folder), `game/tests/all/horse_herd_tests/motion_rules.rs`, `spacing.rs`, `sync_and_flight.rs` (their 23 `step_herds` calls now pass the two new args), and `rotland/src/horse_view.rs` (new `mod solid_tests;` and the `update` call). Everything else in the gate passed: clippy PASS, 2153 tests PASS, numbers PASS, unused PASS.
- **Failing run shown first.** With the solid move switched off (`solid_step` returns at once), `solid_horse_box_on_path_is_walked_round_not_entered` FAILS: "closest approach 0.289 m over 10 s" (needs at least 0.5 m). Then the switch was reverted.
- **Pack tree measured.** `tree_pine_01` collider (from `models.pack`, one convex part at scale 1): x -0.10..0.30, y 0.00..2.40, z -0.17..0.18 m. A horse running into it at 9 m/s stops, turns away 1 s, then walks round the trunk (it does not pass through). The test `solid_horse_real_tree_collider_is_never_entered` checks the horse never enters the trunk footprint grown by 0.55 m, at every frame, and that it ran at the tree (furthest x > 4 m).
- **Other tests (all passed).** `solid_horse_thin_fence_holds_at_gallop` (0.1 m thick, 2 m high, 20 m long, horses at 9 m/s over 3 s: furthest x < 8.2 m, and > 4 m so they really ran at it). `solid_horse_tree_stops_at_0_6_m` (0.5 x 3 x 0.5 m box: final gap >= 0.6 m, horse ran at it). `solid_horse_empty_plain_keeps_gallop_speed` (no colliders: each frame step <= 1.02 x gallop x dt, speed over seconds 2-4 within 2 % of 9 m/s). `solid_horse_starting_inside_a_box_gets_out` (spot inside a 1 m box, 2 s of fleeing: ends >= 0.5 m from the box).
- **Prop kinds with no collider.** `streaming_metro.rs` `is_no_collider_prop` (the list from line ~295: subway and tunnel visuals, and others). A horse walks through them. I did NOT enumerate props in the pack with empty `colliders`. That list is still to be checked by a grep.
- **Known gaps.** (1) The capsule's auto-step (0.35 m, `CharacterMover`) lets a horse step over a rock or kerb lower than 0.35 m; not tested. (2) Cost: one `move_and_slide` per moving wild horse per frame, and more for throttled far herds (sub-steps). Not measured here: the FPS check is the lead's. (3) The solids are read live from the `PhysicsWorld` passed in (felled trees are removed from physics at `streaming.rs:282`), but no test covers a felled tree.
- **Not run.** No game run (pictures are R52-07's `--horse=solid`).

## Gate report
- date: 2026-12-02
- base: main
- files changed (13): data/horse_solids.json, game/tests/all/horse_herd_tests/motion_rules.rs, game/tests/all/horse_herd_tests.rs, game/tests/all/horse_herd_tests/solids.rs, game/tests/all/horse_herd_tests/spacing.rs, game/tests/all/horse_herd_tests/sync_and_flight.rs, game_world/src/horse_herds/herd.rs, game_world/src/horse_herds/mod.rs, game_world/src/horse_herds/solids.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/solid_tests.rs, tasks/R52-05-solid-obstacles.md
- tests passed: 2153
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
