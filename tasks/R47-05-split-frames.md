# R47-05: Split three oversized frame files (same behaviour)

Three files in `rotland/src/app/` are too big (AGENTS rule: about 300 lines, one topic per module):
- `frame_world.rs` 741 lines: `update_needs` (12-76), `update_world_interactions` (79-721, one function of 643 lines), `metro_radio_console_pos` (723-741).
- `frame_ui.rs` 662 lines: `fill_keys` (12-28), `dog_command` (31-62), `move_stack` (65-85), `draw_ui` (88-662, one function of 575 lines).
- `render_frame.rs` 689 lines: `render_frame` (14-689, one function of 676 lines).

Split them into smaller files, each under about 350 lines. The behaviour must not change, the frame order must not change, and no public path changes.

Read first: `tasks/R47-common.md`. Wave 1 (parallel with 02 and 04: no shared files). Task 03 (wave 2) edits the file that draws the on-foot player body after this split. Write that file name in Worker notes.

Files: rotland/src/app/frame_world.rs, rotland/src/app/frame_world/, rotland/src/app/frame_ui.rs, rotland/src/app/frame_ui/, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/, tasks/R47-05-split-frames.md

## What is true today (scout 2026-11-29)
- `app/mod.rs` declares `pub mod frame_ui;`, `pub mod frame_world;`, `pub mod render_frame;` (lines 28, 51, 52). Do NOT touch `app/mod.rs`. Keep these three root files, so the paths stay the same.
- The three big functions take many `&mut` parameters (`render`, `world`, `actors`, `play`, `ui`, `session`, `audio`, ...). Signatures: `update_world_interactions` at `frame_world.rs:79` (9 params), `draw_ui` at `frame_ui.rs:88` (7 params), `render_frame` at `render_frame.rs:14` (10 params).
- Section comments inside them are the natural cut lines:
  - `render_frame.rs`: 26 "New game / Continue", 58 "Chunk uploads", 87 "Camp upgrades", 107 "Farm beds", 122 "Cars", 160 "Toxic cloud puffs", 173 "Base building", 203 "Joint 0", 262 "New Halden's haze", 276 "R46a: underground", 290 "The nearest car with its lights", 549 "Campfires", 587 "Car emissives", 658 "R46b: no clouds underground".
  - `frame_world.rs`: `update_world_interactions` has only one comment in it (665 "Zombies chase the living player"). Find the blocks by their `if`/`let` groups (streaming, camp, cars, doors, loot, combat, input, etc.).
  - `frame_ui.rs`: `draw_ui` has its own menu, HUD and window blocks; look for the big `if let`/`match` groups.

## How to split (the rule that makes it a pure move)
1. Keep each file's root (`frame_world.rs`, `frame_ui.rs`, `render_frame.rs`) and add child files in the matching folder (`rotland/src/app/frame_world/`, etc.). The root declares them with `mod name;`, and re-exports nothing new: the public functions stay in the root file with the same name and signature.
2. The big function stays in the root as an orchestrator that calls helpers in the same order. Move each block (a contiguous run of statements, with its section comment) into a helper function in a child file. Pass exactly the variables the block uses, as `&mut` or `&` as they were. Make the helper `pub(super)` (or `pub(crate)` if the root needs more).
3. If a block contains `return` or `break`, or ends the function early, the helper returns a `bool` or `Option` and the root returns on it. Do not change the order.
4. Locals created in one block and used by a later block: pass them as a return value or pass `&mut` to the same local from the root. Do not clone state that is mutated later (that changes behaviour).
5. Keep all comments with their code. Keep the same names where possible.
6. Expected result: root files each under about 350 lines; child files each under about 350 lines. A function body of about 100-150 lines per helper is fine. If a helper would need more than about 10 parameters, split it differently (group by topic), not by taking a struct of everything.
7. No new numbers, no new logic, no renames of public items, no changed imports beyond what the move needs.

## Suggested child files (adjust to the real blocks)
- `frame_world/`: `needs.rs` (the body of `update_needs` can stay in the root if under 350 lines; if not, move it), `interact_*.rs` for the blocks of `update_world_interactions`, `radio.rs` for `metro_radio_console_pos` (19 lines, may stay in root).
- `frame_ui/`: `menus.rs`, `hud.rs`, `dialogs.rs`, and `input.rs` (for `fill_keys`, `dog_command`, `move_stack` if the root gets too big). Blocks follow the `draw_ui` if-groups.
- `render_frame/`: `underground.rs` (haze and underground sky, 262-289), `cars.rs` (lights, car body, emissives, 122-159 and 290-300 and 587-657), `campfire.rs` (549-586), `base.rs` (173-202), `world_props.rs` (203-261). Use the blocks as they are, and pick the names you like if the topic is clearer.
  - The on-foot player body draw (the `else if let (Some(pv), Some(pose)) = (actors.player_visual...)` branch, about 360-380 before the split) stays where it is in the root or moves into `render_frame/player_body.rs` (name it so; task 03 will look for it). Say the final path in Worker notes.

## Checks
- `tools/gate.sh --task tasks/R47-05-split-frames.md --quick` while fixing (clippy). Full gate before committing (last line `GATE: PASS`).
- This task has no `Test:` line, so `--quick` runs clippy only. The full gate runs the whole suite, which must pass with the same count as main.
- `wc -l rotland/src/app/frame_world.rs rotland/src/app/frame_world/*.rs rotland/src/app/frame_ui.rs rotland/src/app/frame_ui/*.rs rotland/src/app/render_frame.rs rotland/src/app/render_frame/*.rs`: every file under about 350 lines.
- A picture is not needed for a pure move. The lead's final round check runs the game once (metro flags).
- Do not add or change `#[cfg(test)]` tests. None of the three files has tests now.

## Do NOT
- Do not touch `app/mod.rs`, `state.rs`, `frame_actors*.rs`, `frame_camp.rs`, `camera_rig.rs` or any file outside `Files:`.
- Do not change the frame order: the three big functions run their blocks in exactly the order they run today.
- Do not change the `camp` module (R47-04 owns it).

## Worker notes
- Done: pure move, same order of operations. No shared file touched (no `app/mod.rs` change, no shared mod lines, nothing to revert).
- frame_world.rs (192 lines) + frame_world/: `focus.rs` (the `Focus` struct carrying prompt state between steps, plus crates/NPC/facing setup), `gun.rs`, `car_interact.rs`, `corpse_fire.rs`, `world_prompts.rs`, `npc_prompts.rs`. `update_needs` and `metro_radio_console_pos` stay in the root. The zombie/clock tail is unchanged.
- frame_ui.rs (169 lines) + frame_ui/: `hud.rs` (speech bubbles and HUD panel, 197), `camp.rs` (155), `hub.rs` (209, returns the hand change, which the root applies). `fill_keys`, `dog_command`, `move_stack`, build mode, overlays, gunsmith, menus and dev panel stay in the root.
- render_frame.rs (435 lines, OVER the ~350 target) + render_frame/: `prep.rs` (first-frame world build, bench camera, returns player pose), `stream.rs` (chunk upload, fast travel, camp upgrades), `beds.rs` (farm beds, toxic puffs, base building), `cars.rs` (car parts, returns draw states), `campfire.rs`, `emissive.rs` (lamps and smoke), `post.rs` (night vision, sky/water/weather draw).
- ON-FOOT PLAYER BODY: it is NOT in its own file. It is inline in `rotland/src/app/render_frame.rs`, the `if let Some(...)` car-seat branch and the on-foot `else if let (Some(pv), Some(pose))` branch (roughly lines 336-488). Task 03 should edit that root file. Also the actor poses (roughly 489-548) stay inline there.
- Why the root is still 435 lines: the on-foot body and actor poses need `&mut actors` while the batch lists still borrow `actors` (gunsmith bench). Moving either out needs about 12 arguments split by field, so I kept them inline. Other pieces moved to helpers, each taking only the fields it uses.
- Tiny non-logic changes: `Focus` carries the player position (`ppos`), copied once after the crate/NPC setup (nothing moves the player in between). Each step re-checks its `play.play` Some-ness (always true under the outer check). One unused local (`facing` in the fire step) was removed.
- Gate: full gate PASS, 1747 tests, clippy clean, scope and unused checks PASS.
- DECISIONS: none.

## Gate report
- date: 2026-11-29
- base: main
- files changed (19): rotland/src/app/frame_ui/camp.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_ui.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_world/corpse_fire.rs, rotland/src/app/frame_world/focus.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/world_prompts.rs, rotland/src/app/render_frame/beds.rs, rotland/src/app/render_frame/campfire.rs, rotland/src/app/render_frame/cars.rs, rotland/src/app/render_frame/emissive.rs, rotland/src/app/render_frame/post.rs, rotland/src/app/render_frame/prep.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/stream.rs
- tests passed: 1747
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
