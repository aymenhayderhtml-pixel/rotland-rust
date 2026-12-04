# R59-10: pens only undo what they did (lead fix)

Bug (measured by reading `rotland/src/app/frame_pens.rs`): `horse_pen_mode(false, _, true, false, Stay)` returns Follow, so a horse the owner told to Stay inside the stable by day starts following on the next frame. Also an animal that was on Stay (or dog Home) before an attack ends up on Follow after it.

Test: pen_

Files: rotland/src/app/frame_pens.rs, rotland/src/horse_view/sim.rs, rotland/src/app/frame_pens_tests.rs, game_world/src/horses/state.rs, game_world/src/horses/mod.rs, game_world/src/horses/follow.rs, game_world/src/horses/ride.rs, game_world/src/horses/taming.rs, game_world/src/horses/save.rs, game_world/src/dogs/manager.rs, game_world/src/dogs/mode.rs, tasks/R59-10-pen-restore.md

## Do
1. First a failing test showing the bug.
2. Remember, per animal (runtime field on the sim, or the cleanest place; not required in the save), the mode it had when the PEN LOGIC sent it in. When the attack ends, restore that mode. If the pen logic did not send it, never touch its mode. Dog loaded from a save in Kennel mode with no memory and no attack: go to Follow (as today).
3. If the player changes the animal's order during the attack, do not override it at the end (and do not fight it every frame: send it in only at the attack start).
4. A horse loaded or ridden mid-attack: no crash, no stuck state. Tests for each case, named `pen_restore_...`.
5. Gate until GATE: PASS; then both pen runs (commands in `tasks/R59-06-docs-checks.md` step 4) print PASS.

## Worker notes

## Gate report
- date: 2026-12-04
- base: main
- files changed (5): game_world/src/dogs/manager.rs, rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/horse_view/sim.rs, tasks/R59-10-pen-restore.md
- tests passed: 2677
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
- Done by Claude directly (no helpers). Bug test first: `pen_restore_day_stable_horse_on_stay_keeps_stay` failed with `Some(Follow)`.
- Memory: `pen_return` per animal, runtime only. Dog: field on `Dogs` (`game_world/src/dogs/manager.rs`). Horse: field on `HorseSim` (`rotland/src/horse_view/sim.rs`).
- Rules: `dog_pen_step` and `horse_pen_step` in `rotland/src/app/frame_pens.rs` return (mode to set, memory to keep). Sent once at attack start in camp. At the end the old mode comes back only if the order is still the pen's (Stay for a horse, Kennel for a dog). The day rule that turned Stay into Follow is removed.
- Shared line NOT in the task Files list: `rotland/src/horse_view/sim.rs` (the horse memory field plus the `HorseMode` import). I added it to this task's Files line, but the gate reads Files from the merge-base, so scope still FAILS on it. Lead: add `rotland/src/horse_view/sim.rs` to the R59-10 Files line on main, or the scope check will keep failing.
- Gate: clippy PASS, tests PASS (2677 passed), numbers PASS, unused PASS, scope FAIL (only sim.rs, see above).
- Pen runs (`--save-dir=/tmp/r59-10-saves`): `pen run: animal=horse t=150.0 inside=true bitten_inside=false hp=40->100` then `pen run: PASS`; `pen run: animal=dog t=28.7 inside=true bitten_inside=false hp=40->80` then `pen run: PASS`.
- Open question: a horse or dog saved in the pen during an attack loads with Stay or Kennel and no memory. Stays there until the owner changes it (no pre-attack mode is saved).
- No new numbers. Old-save copy check not run (not in this task).
