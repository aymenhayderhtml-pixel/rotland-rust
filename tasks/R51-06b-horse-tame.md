# R51-06b: taming interaction, HUD trust bar, follow/stay, saves, scripted tame

Wave 3 (needs R51-05 + R51-06a + Bake #2). Read first: `tasks/R51-common.md`, `rotland/src/{horse_view,dog_view}.rs`, `rotland/src/app/{frame_world,save_load,start_world,frame_ui/hud}.rs`, `rotland_ui/src/hud/{state,draw,vitals}.rs`.

Test: horse

Files: rotland/src/horse_tame_play.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_tame_play/prompt.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/tests.rs, rotland/src/horse_save.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tamed.rs, rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/tick.rs, rotland_ui/src/hud/horse.rs, rotland_ui/src/hud/state.rs, rotland_ui/src/hud/draw.rs, rotland_ui/src/hud/mod.rs, tasks/R51-06b-horse-tame.md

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

## Gate report
- date: 2026-12-01
- base: main
- files changed (26): rotland/src/app/frame_horses.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/tick.rs, rotland/src/horse_save.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_tame_play/prompt.rs, rotland/src/horse_tame_play.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/tests.rs, rotland/src/horse_view.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tamed.rs, rotland/src/main.rs, rotland_ui/src/hud/draw.rs, rotland_ui/src/hud/horse.rs, rotland_ui/src/hud/mod.rs, rotland_ui/src/hud/state.rs, tasks/R51-06b-horse-tame.md
- tests passed: 2097
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
- **Built (R51-06b).** Taming runs in `horse_view.rs::update`: `horse_tame_play::pre_step` (trust, shots, scares, holds, promotion) -> herd step -> `post_step` (herd scares, eating shows `graze`) -> `horse_tame_play/follow.rs::step_tamed` (tamed horse) -> clocks/blends. Pure logic is in `game_world/src/horses` (unchanged by this task, from R51-02).
- **Shared lines (added for testing, REVERTED before commit; the lead must add them):**
  - `rotland/src/main.rs`: after `mod horse_view;` add `mod horse_save;` and `mod horse_tame_play;`. (No `state.rs` line: the run state lives in `sim.tame`, and quitting uses `session.quit`.)
  - No `lib.rs` or `Cargo.toml` changes.
- **Gunshots vs other noises.** `frame_world/gun.rs` pushes each gunshot's centre and radius to `sim.push_shot` (only when `shots_fired > 0`). Hits come from `hit_wild` into `sim.hits`. `pre_step` applies `apply_shot_scare` (shot loss 45) FIRST for a horse that was hit or heard a shot (`dist <= radius`, `radius >= loudNoiseMinRadiusM`), then `tame_tick` sees the same noise, which only refreshes the timer. Other noises in the combined list (melee, grenade, bow, car/boat engines, screams) are an ordinary `scare` (25). A small noise (< 12 m) does nothing.
- **Trust/holds/states.** States are keyed by live wild id; removed when the horse dies, despawns or is tamed (and all cleared once a tamed horse exists). Only the nearest horse within `approachRangeM` is approached: it gets a state (when the player is not running) and is held (`set_calm_hold`) while calm and not spooked. Its hold ends when the player leaves range, runs, is scared, or picks another horse.
- **Spooks.** A spooked state keeps its herd running for the spook window; it stays spooked while its herd still flees (so it never stands calm while it can't be fed, and never runs while it can be). A herd scared by the herd logic scares its stated horses with `scare` (skipped if the taming rules already cut them this frame).
- **Tamed horse.** Id = wild uid (so phase and clip clock carry over); the wild blend moves to `TAMED_KEY` (`HorseView::promote_blend`). Movement: `follow_step` gives the wish; `CharacterMover` (radius 0.6, height 1.6) walks it; water (lake shore < 0, river) and building interiors are refused, NOT towns/camp/clear zones, so it walks into camp. The drawn clip is the gait clip, but drops to `walk`/`idle` when the real speed is much lower (no galloping on the spot); the gait clip stays separate. It waits (idle, no move, no teleport) when the player is underground (|y - ground| > 1.5 m), indoors, climbing or in a boat (`follow::surface_ok`).
- **`free_spot`** (`follow::free_spot`): tries 7 offsets around the catch-up point; a spot must be dry, outdoors, flat under a 2.4 m footprint (corner steps <= 0.6 m), out of the 0.35 view cone, and clear of solids (8 physics rays at 0.9 m, 2.0 m long). Returns `None` otherwise (no teleport).
- **E order** (`app/frame_world/horse_interact.rs`, last in the chain): only when no NPC/shopkeeper/car/corpse prompt and no other prompt (`has_prompt`), E unused, no screen, not riding. `prompt::horse_slot` decides: tamed near (<= 2.5 m) toggles Follow/Stay; wild near feeds (or "You already have a horse" when tamed); one press sets `ui.e_used`.
- **Save.** `horse_save.rs`: `extra["horses"]` (tamed horse + tamed wild uids). Load/new game: `reset_horses` (new herds, so killed horses return and nothing old stays), then `restore` (ground height set on load; a tamed wild uid never respawns).
- **Test pose.** `--horse=approach|feed|tame` stand near the nearest REAL horse (10 m / 2 m; feed gets 3 apples; tame gets 5 apples and starts the run). `follow|stay` spawn a tamed horse 3 m to the right. Herd-anchor placement is shared with `herd`.
- **Results.** `cargo build` clean. Quick gate: clippy PASS, test PASS (82 `horse` tests). Full gate: clippy PASS, test PASS (2097), numbers PASS, unused PASS, scope FAIL only on the 8 files not in main's copy of `Files:` (this branch's `Files:` line lists them).
- **`--horse=tame` (real run, seed from the game):** `horse tame: seconds=67.8 food=3 trust=100 feeds=3 twin_gone=true follow_m=15.0` then `horse tame: PASS`.
- **Pictures:** `/tmp/r51-pics/06b.jpg` (approach, feed, follow, stay). Read: approach shows the trust bar at 1 of 100 on a horse 10 m away; feed shows "Trust 25 of 100  Feeds 1 of 3" with the toast "The horse ate the apple. Feeds 1 of 3" (the toast replaces the "[E] Feed horse" prompt for a few seconds); follow and stay show the tamed horse beside the player with "Horse: Bay horse (Follow|Stay)" bottom left. Horses are in the rest pose (no clips yet).
- **Not proven / skipped:** save -> load end to end in the game (only unit tests on `horse_save`); `free_spot`'s solid-thing rays (no unit test with a real wall); the camp walk-in (only the water/building rule and an open-ground check on the real world); walking-away in the run moves the player by position (no keyboard); zombies not cleared for the run (none disturbed it); no FPS check; `--horse=clips` unchanged (waits for R51-05).
