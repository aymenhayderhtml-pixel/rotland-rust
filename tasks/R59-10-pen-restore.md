# R59-10: pens only undo what they did (lead fix)

Bug (measured by reading `rotland/src/app/frame_pens.rs`): `horse_pen_mode(false, _, true, false, Stay)` returns Follow, so a horse the owner told to Stay inside the stable by day starts following on the next frame. Also an animal that was on Stay (or dog Home) before an attack ends up on Follow after it.

Test: pen_

Files: rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, game_world/src/horses/state.rs, game_world/src/horses/mod.rs, game_world/src/horses/follow.rs, game_world/src/horses/ride.rs, game_world/src/horses/taming.rs, game_world/src/horses/save.rs, game_world/src/dogs/manager.rs, game_world/src/dogs/mode.rs, tasks/R59-10-pen-restore.md

## Do
1. First a failing test showing the bug.
2. Remember, per animal (runtime field on the sim, or the cleanest place; not required in the save), the mode it had when the PEN LOGIC sent it in. When the attack ends, restore that mode. If the pen logic did not send it, never touch its mode. Dog loaded from a save in Kennel mode with no memory and no attack: go to Follow (as today).
3. If the player changes the animal's order during the attack, do not override it at the end (and do not fight it every frame: send it in only at the attack start).
4. A horse loaded or ridden mid-attack: no crash, no stuck state. Tests for each case, named `pen_restore_...`.
5. Gate until GATE: PASS; then both pen runs (commands in `tasks/R59-06-docs-checks.md` step 4) print PASS.

## Worker notes
