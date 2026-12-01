# R51-06b: taming interaction, HUD trust bar, follow/stay, saves, scripted tame

Wave 3 (needs R51-05 + R51-06a + Bake #2). Read first: `tasks/R51-common.md`, `rotland/src/{horse_view,dog_view}.rs`, `rotland/src/app/{frame_world,save_load,start_world,frame_ui/hud}.rs`, `rotland_ui/src/hud/{state,draw,vitals}.rs`.

Test: horse

Files: rotland/src/horse_tame_play.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_tame_play/prompt.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/tests.rs, rotland/src/horse_save.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tamed.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/tick.rs, rotland_ui/src/hud/horse.rs, rotland_ui/src/hud/state.rs, rotland_ui/src/hud/draw.rs, rotland_ui/src/hud/mod.rs, engine/src/app.rs, engine/src/input.rs, rotland/src/app/frame_world/corpse_fire.rs, rotland/src/app/frame_world/world_prompts.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_tame_play/prompt.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/tests.rs, rotland/src/horse_view/sim.rs, tasks/R51-06b-horse-tame.md

## Goal
Wire full horse taming, prompt + trust bar HUD, tamed follow/stay (`E` toggle, catch-up, out-of-view-only teleport), `"horses"` list save/load, and all remaining `--horse=` poses including the scripted `tame` run.

## Do
1. `rotland/src/horse_tame_play.rs`:
   - `WildTameSession` tracking `WildTameState` per wild horse (`HashMap<u64, WildTameState>`), cleaned up on despawn.
   - Each frame (`frame_horses.rs`): run `tame_tick` for active wild horses within `approachRangeM` / the radius of a noise; on `Spooked { rear, .. }` command herd rear/flee; on `Tamed` promote that wild horse to `HorseView.tamed` (recording `wild_uid` in `tamed_wild_ids` so it never spawns wild again, removing it from wild herd, showing toast).
   - Step `HorseView.tamed` using `follow_step` + `CharacterMover` + ground height; tamed horse takes NO damage until R53.
2. `rotland/src/app/frame_world/horse_interact.rs` & `frame_world.rs`:
   - Runs when `focus.npc.is_none() && focus.car_prompt.is_none() && actors.riding.is_none()`.
   - Near tamed horse (`<= 2.5 m`): prompt `"[E] Horse: Stay"` / `"[E] Horse: Follow"`; `E` toggles `HorseMode::Follow <-> Stay`, sets `ui.e_used = true`, shows toast.
   - Near calm wild horse (`<= cfg.feed_range_m`): if player has `apple`/`carrot`/`wheat`, prompt `"[E] Feed horse (<Item>)"`; `E` calls `try_feed`, sets eat pause (`graze` clip), updates `hotbar.on_inventory_changed`, sets `ui.e_used = true`. If no food: prompt `"Wild horse (needs Apple, Carrot or Wheat)"`.
3. `rotland_ui/src/hud/{horse.rs,state.rs,draw.rs,mod.rs}` & `frame_ui/hud.rs`:
   - `HorseTameHudInfo { label: String, trust: f32, feeds: u32, feeds_needed: u32, status: String }` + `TamedHorseHudInfo { name: String, mode: String }`.
   - Draw trust bar centered above the prompt (`screen.center().y + 18.0 * scale`), shown when within `hudShowRangeM` of a wild horse; draw tamed horse strip bottom-left above dog HUD. Add unit test in `horse.rs`.
4. `rotland/src/horse_save.rs`, `save_load.rs`, `start_world.rs`: save/load `extra["horses"]` via `game::horses::{to_save, from_save}`. Old saves (missing key) load 0 tamed horses.
5. `test_flags/{apply,horse,tick}.rs`:
   - `clips`: 8 poses or pose-frozen wild horse showing clip; `approach`: player crouched 10 m from wild horse; `feed`: player at 2.0 m with apples (`[E] Feed horse` prompt + trust bar visible); `follow` / `stay`: tamed horse in `Follow` / `Stay`; `tame`: scripted run that spawns player 10 m from wild horse with 5 apples, crouches/walks up using real `tame_tick` + `try_feed` + eat pauses until tamed, then prints `horse tame: PASS` (or `horse tame: FAIL: <reason>`) and sets `session.quit = true`.

## Shared lines (revert before commit; list in Worker notes)
- `rotland/src/main.rs`: `mod horse_tame_play; mod horse_save;`
- `rotland/src/app/state.rs`: `pub horse_tame_run: bool,` on `SessionState`

## Required checks
- Use the dev build (LEAD FIXES 11), run `--horse=tame --seconds=150 --save-dir=/tmp/r51-saves` -> confirm stdout has `horse tame: PASS`. Take `--horse=approach`, `--horse=feed`, `--horse=follow`, `--horse=stay` screenshots and inspect them (trust bar, prompt, no clipped/buried hooves).
- `tools/gate.sh --task tasks/R51-06b-horse-tame.md` in FOREGROUND -> `GATE: PASS`.

## Do NOT touch
`data/horse.json`, `game_world/`, `world/`, `tools/blender/`, `assets/`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Follow `R51-common.md` LEAD FIXES 1-5 and 9. Use the combined noise list and pass the CAMERA's forward to `follow_step`.
- `E` for horses comes LAST: only if no other prompt is showing (NPC, car, boat, corpse, fire, loot, door, crate) and `e_used` is false. Test that one key press never does two things.
- With a tamed horse already: near a wild one, show "You already have a horse". It doesn't eat and no food is used.
- Loading a save or starting a new game clears the old tamed horse, tame states and `tamed_wild_ids` before loading. Test it.
- `--horse=tame` goes through the same code as a real E press (set the interact input in the frame; don't call `try_feed` directly), with real time and real walking. It prints the seconds it took and passes only if: 60-120 s, exactly 3 food used, the horse is tamed, and its wild twin is gone. Otherwise it prints `horse tame: FAIL: <reason>`.
- If `horse_view.rs` would pass 300 lines, put the new code in the new files instead.

## Worker notes
- **Rework (R51-06b, second pass).** Points 1-6 each got a test that failed on the first-pass code before the fix (listed below); point 5a passed already and point 6 is structural.
- **Shared lines (REVERTED before commit; the lead must add them exactly):**
  - `rotland/src/main.rs`, after `mod horse_view;`: `mod horse_save;` and `mod horse_tame_play;`.
  - `rotland/src/main.rs`, inside `impl Game for ...` (the engine calls it before `update`):
    ```
    fn script_input(&mut self, input: &mut Input, dt: f32) {
        crate::horse_tame_play::run::script_input(input, dt, &self.ui, &mut self.actors, &self.play);
    }
    ```
  - No `lib.rs`, `Cargo.toml` or `state.rs` lines. Engine files (`engine/src/app.rs`, `engine/src/input.rs`) are not shared: they got the scripted-input hook (see below).
- **1. Flight time.** Before (test `horse_tame_one_scare_runs_once_for_flee_seconds_then_stays_wary`): 3 horses still fleeing after 8 s (the old code re-spooked every frame during the 18 s window). Fix: no per-frame refresh. A flight starts only on a NEW scare (`pre_step` records each scare's source; `post_step` starts a flight only when the herd step did not). The herd step's own threat check starts flights from running and noises. After 8 s: no horse fleeing, all within 75 m of start, trust lost once (60 -> 35), feeding refused by `try_feed` until the 18 s timer ends, then it works. The old test `horse_tame_spooked_herd_keeps_running_while_the_window_runs` is removed.
- **2. Flight direction.** Before (`horse_tame_flight_runs_away_from_a_noise_beyond_the_herd`): the herd ran north, from z 101.3 to 116.4, toward the noise (the old refresh used the player's side). Fix: the flight comes from the real source (the loud noise that reached the horse, else the player for running; a hit's flight is still started by `hit_wild` from the shooter). After: the herd runs south, away from the noise.
- **3. Ground.** Before (`horse_tame_ground_feet_stay_within_015m_on_slopes_and_steps`): gallop down a 20 deg slope left the feet 16.1 m off (the old feet came from the mover, which snaps down only 0.3 m, and the test walked off the one physics chunk). Fix: the feet are set to the TERRAIN height every frame (`HorseFrame.ground` = `world.height`, the generator's terrain, which the ground chunks are built from), so the feet cannot hover or sink on slopes, over a 0.5 m step, or with no collider loaded (Stay far away, after load). The mover only handles walls. The test then passes; it holds by construction, so it proves the feet, not that the horse keeps up. The dog uses gravity; the horse does not need it, since its feet follow the terrain.
- **4. Blocked edges.** Before: `slide_xz` did not exist; the old code put back both axes at a blocked spot, so the horse stopped and a horse on a blocked spot could not leave. Fix: `follow::slide_xz` tries the full move, then the x-only and z-only moves; a horse already on a blocked spot steps towards the nearest free point. Test `horse_tame_edges_slide_along_a_blocked_edge_and_a_horse_on_one_walks_out` passes.
- **5a. Coming home (unit).** `horse_tame_coming_home_the_tamed_horse_follows_into_the_camp_zone`: passed on the first-pass code too (40 m outside the clear zone, to the centre, no teleport, within 8 m).
- **5b. `--horse=home` (real game).** `--horse=home --camp-levels=1,0,0,0` (the camp needs its wall ring; the walls only exist at wall level 1). The start is 40 m outside the clear zone on the line through the gate (`run::home_route`: gate = centre + local(0,0,-wallRadius)). The player walks with real input through the 8 m gate to the centre. PASS when the player is inside the clear zone and the horse is within 8 m, with 0 teleports, inside 60 s. Result: `horse home: seconds=19.2 distance=8.0 teleports=0`, `horse home: PASS`. The gate opening is 8 m (`gateWidth`), the horse's body is 1.2 m wide (capsule radius 0.6): it fits, no collisions were turned off.
- **6. Real input.** Before: `walk()` moved the player by position and the E press was OR-ed into `press`. Now `run::script_input` (called before `update`) decides the plan and drives `engine::Input`: `script_hold` on the movement forward and crouch keys (the real `ui.keys.movement` bindings), `script_press` on the interact key, and `mouse_delta.0` for the turn (camera yaw -dx*0.003). The horse block only reads `focus.pressed`. Only the start placement teleports the player (`place_pose`, `home_route`). The run releases all scripted keys at its end (`script_release_all`) and aborts with FAIL if the player is downed or dies. Max approach speed is measured over quarter-second windows (one frame's step is noise): 2.15-2.31 m/s crouched (the crouch speed is 2.0).
- **7. HUD.** The trust bar is now above the hotbar (bottom centre, 112 px up): it does not cover the player or the toast; the label is above the bar with the outline text. Picture checked at 1920x980.
- **8. E audit.** E consumers in the game and what stops a double action in `horse_block`:
  - Pickup (crates, loot, items, `play/interact.rs`): `picked_up` this frame, and a prompt is set. Horse skips.
  - Car exit, car enter, drive: `ui.e_used` or `riding` (car, boat). Horse skips.
  - Motor boat repair, boat riding: `riding`, and `motor_repair_ui` is a menu. Horse skips.
  - Ladder / rope grab (`frame_actors.rs`): `actors.climb.is_active()` (new guard). Horse skips.
  - Build mode door (`frame_input.rs`): `play.build_mode.active` (new guard). Horse skips.
  - Farm plot: a prompt, or `focus.pressed = false` when it acted (new, `world_prompts.rs`).
  - Butcher (corpse): `focus.pressed = false` when it acted (new, `corpse_fire.rs`).
  - Campfire: `focus.pressed = false` when pressed (new, `corpse_fire.rs`); crafting opens a screen (horse skips).
  - NPCs, shopkeeper, dog menu, breeder, gunsmith, bed, roof trader, rescue, radio, safe house: a prompt, or `e_used`. Horse skips.
  - Menus and screens: `ui.screen_open()`. Horse skips.
  Tests: `horse_tame_prompt_e_goes_last_and_only_once` covers busy, e_used and another prompt.
- **Scripted input (engine).** `engine/src/input.rs`: `script_hold`, `script_press`, `script_release_all` (scripted only); held/pressed also check them; `end_frame` clears the scripted presses. `engine/src/app.rs`: `Game::script_input` (default no-op), called before `update`. Only the `--horse=tame|home` runs call it.
- **Runs (this build).**
  - `horse tame: seconds=67.8 food=3 trust=100 feeds=3 twin_gone=true follow_m=15.0 max_approach_speed=2.31` then `horse tame: PASS` (an earlier run that bled out during the walk-away is now a FAIL reason, not a hang; it is zombie-related and not reproduced in two later runs: `follow_m=15.2 max_approach_speed=2.15`, PASS).
- **Pictures:** `/tmp/r51-pics/06b_final.jpg` (sheet) and `/tmp/r51-pics/06b_final_crops.png` (native-resolution crops of approach, feed, follow, stay). Feed shows "[E] Feed horse (Apple)" with the trust bar "Horse trust 1 of 100 Feeds 0 of 3" above the hotbar, the player not covered. Approach: bar at 1 of 100 on a horse 10 m away. Follow and stay: the horse beside the player; the bottom-left "Horse: Bay horse (Follow|Stay)" strip is outside the crop. Horses in rest pose (no clips yet).
- **Not proven / skipped:** the feet test holds by construction (see 3); save and load in the game; the walk-in test used `--camp-levels=1,0,0,0` (walls) but no props other than the camp's own; zombies not cleared (one run was downed by zombies and now fails); no FPS check; `--horse=clips` unchanged (R51-05 has the clips).
