# R51-06b: taming interaction, HUD trust bar, follow/stay, saves, scripted tame

Wave 3 (needs R51-05 + R51-06a + Bake #2). Read first: `tasks/R51-common.md`, `rotland/src/{horse_view,dog_view}.rs`, `rotland/src/app/{frame_world,save_load,start_world,frame_ui/hud}.rs`, `rotland_ui/src/hud/{state,draw,vitals}.rs`.

Test: horse

Files: rotland/src/horse_view.rs, rotland/src/horse_tame_play.rs, rotland/src/horse_save.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/tick.rs, rotland_ui/src/hud/horse.rs, rotland_ui/src/hud/state.rs, rotland_ui/src/hud/draw.rs, rotland_ui/src/hud/mod.rs, tasks/R51-06b-horse-tame.md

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
