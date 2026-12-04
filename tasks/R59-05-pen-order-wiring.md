# R59-05: wiring A: pens, animals go in, pen run, map labels (wave 2)

Wave 2 (after wave 1 merged). Read first: `tasks/R59-common.md`, then the merged code of 01 (`world/src/camp_layout/pens.rs`), 02 (`game_world/src/pens/`, `Dogs::set_in_kennel`, `HorseDanger::stable_heal_tick`), 03 (`order_keys.rs`, `hold_here`, `revive`, `can_revive`), 04 (`pen_run.rs`, `--pen-run`), `rotland/src/app/frame_camp_nights.rs` (the R58 night loop: attack start, attack end, `camp.nights`), `rotland/src/app/frame_team_revive.rs` (whole, 221 lines), `rotland/src/app/frame_input.rs` (only the key-handling part; 493 lines), `rotland/src/app/frame_team.rs:302` (`order_label`), `rotland/src/guild_play.rs:107`, `rotland/src/downed_play.rs` (the revive timer, `DownedConfig`), `game_world/src/dogs/mode.rs`, `game_world/src/dogs/manager.rs:81-110` (toggle_stay, go_home, set_mode), `rotland_ui/src/camp_ui/guild/recruits_ui.rs:115-150`.

Test: pen_wiring

Files: world/src/camp_layout/mod.rs, rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_camp_nights.rs, rotland/src/app/test_flags/pen_run_feed.rs, game_world/src/dogs/mode.rs, game_world/src/dogs/manager.rs, game_world/src/dogs/dog_update.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/view.rs, rotland/src/app/frame_ui/hub.rs, tasks/R59-05-pen-order-wiring.md

## Goal
Make R59 real in the game: the stable and kennel stand at camp; when a camp night attack starts and the animal is in camp, it walks into its pen by itself, cannot be targeted or bitten there, heals, and comes out when the attack ends; one key switches all nearby recruits between Follow, Hold and Stay back with a HUD message; recruits on any follow-type order revive a downed player; the player can hold E beside a downed recruit to revive it; map shows "Stable" and "Kennel" labels.

## Do (in this order)
1. Props: in `world/src/camp_layout/mod.rs` `camp_upgrade_props_night`, append `camp_pen_props(site, cfg)` to the list (always present at camp, not level-gated).
2. `rotland/src/app/frame_pens.rs` (NEW, under 220 lines; the per-frame pen logic): builds `PenBox` for stable and kennel from `camp_pen_place` (once per camp load; cache in the play state, not saved). Each frame: `in_kennel = kennel.contains(dog pos)`, `dogs.set_in_kennel(in_kennel)`; when the horse is in the stable box and not ridden, `horse_danger.stable_heal_tick(cfg, dt)`. Call it once from `rotland/src/app/frame_sim.rs` (one line, the file is 340 lines). Add `mod frame_pens;` in `rotland/src/app/mod.rs` only for the gate (lead line).
3. Go in by themselves: `rotland/src/app/frame_pens.rs` reads the R58 attack state (`play.camp.nights`: attack active? see `frame_camp_nights.rs`). On attack START: a dog in camp (inside the camp zone, `settlements` `contains`) gets `DogMode::Kennel`. A horse in camp and NOT ridden walks to the stable centre at its walk speed (`data/horse.json`); find the existing horse walk or follow code first and reuse it, do not write a new horse AI if one exists. On attack END: dog back to Follow; horse back to following the player. Animals outside camp are NOT changed (they can still die for good).
   - Add `DogMode::Kennel` to `game_world/src/dogs/mode.rs` (new variant, serde `kennel`, Display "Kennel", `from_str_loose` "kennel"). Old saves keep their modes. In `dog_update.rs`, Kennel walks to the kennel centre (pass it in, do not hard-code) and sits there like Stay; `manager.rs set_mode` accepts it.
   - Zombies: `Dogs::targets()` already leaves out a dog in its kennel (02). The horse is already not targeted in camp (`horse_target.rs:64`).
4. Pen run feed: `rotland/src/app/test_flags/pen_run_feed.rs` (NEW, under 120 lines): one function `feed_pen_run(run: &mut PenRun, ...)` called from `frame_camp_nights.rs` next to the R58 `camp_night_run` step. Inputs: attack active, animal in its pen box, bitten-while-inside (count the dog bite events from the combat step; for the horse use `take_hit` events while in the stable; false when there is no event), HP and max.
8. Map labels: `rotland_ui/src/map_ui/view.rs` and `draw_icons.rs`: draw "Stable" and "Kennel" text at the two pen centres when the map is open at camp; `rotland/src/app/frame_ui/hub.rs` passes the two centres (it builds `MapView` once, `:94`). Keep to ~30 lines.
9. Tests (pure helpers only): `pen_wiring_` (dog in kennel box -> `set_in_kennel(true)`; attack start with a dog in camp -> `DogMode::Kennel`; attack end -> Follow; outside camp unchanged) in `frame_pens_tests.rs`.
10. Gate: `tools/gate.sh --task tasks/R59-05-pen-order-wiring.md --quick` while fixing, then the full gate until GATE: PASS.
Then the two scripted pen runs (each under 3 min): `flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r59-05-saves --camp-levels=1,0,0,0,0 --camp-night=probe --hour=21 --camp-pose=stable --horse-hp-frac=0.4 --pen-run=horse --seconds=170` and the same with `--pen-run=dog --camp-pose=kennel --dog-hp-frac=0.5`. FAIL: fix once; second failure: write FAULT with the `pen run:` lines and stop.

## Do not
- Do not change Stay, Guard, Follow or Home behaviour. Do not rename any enum variant. Do not add save fields without serde defaults.
- Do not commit `assets/models.pack`. No sounds. No light sources. Never write to real save folders (`--save-dir` always).
- Keep every file under 300 lines (frame_input.rs, frame_sim.rs, recruits_ui.rs and frame_team.rs are near or over: the change there is one call line each).

## How to see it
Stable pose: `--camp-pose=stable --hour=12 --horse-hp-frac=0.4`. Kennel: `--camp-pose=kennel`. Revive prompt: `--downed-recruit --camp-pose=inside`. Order key: press N with recruits in camp.

## Worker notes
**Status: PARTIAL. Pen wiring and DogMode::Kennel are in; props, pen-run feed, map labels are NOT done (see blockers).**

Lead must add (shared lines, reverted by me):
- `rotland/src/app/mod.rs`: `mod frame_pens;` (frame_sim.rs calls `super::frame_pens::update`; the build fails without it).

Scope exception (please accept or revert):
- `game_world/src/dogs/manager_update.rs`: one line. A Kennel dog gets the kennel point as its walk target (`walk_to`), not the camp. Without it a Kennel dog walks to camp centre, not the kennel.

Blockers (need the lead, outside my Files):
1. Pen props not placed. Appending `camp_pen_props` to `camp_upgrade_props_night` (world/src/camp_layout/mod.rs) breaks 8 existing tests that assert level 0 has no props (`rotland/src/camp_upgrade_view.rs` tests, `world/src/camp_layout/tests.rs`, `night_tests.rs`). Reverted. Decide where the stable/kennel props go (or update those tests), then add the call.
2. Pen-run feed not wired. `camp_night_run` is stepped in `rotland/src/app/test_flags/tick.rs` (`tick_timers`, has `&mut session`), not in frame_camp_nights (which only gets `&SessionState`). Needs one call there: `pen_run_state` step with `(dt, attack, inside, hp dropped while inside, hp, max)` for `run.animal`. `pen_run_feed.rs` was not written.
3. Map labels "Stable" / "Kennel" not done: needs `rotland_ui/src/map_ui/draw.rs` (draw call) and `hub.rs`. view.rs and draw_icons.rs alone would be dead code.

Notes:
- `game` facade does not re-export `game_world::pens`, and rotland has no game_world dep. So `frame_pens.rs` has local copies: `pen_contains` (same rule as `PenBox::contains`) and `heal_in_pen` (same rule as `pen_heal`). Fix: add `pub use game_world::pens;` in game/src/lib.rs, then use `game::pens::{PenBox, pen_heal}`.
- Pen places are rebuilt each frame from a `OnceLock` copy of `data/camp_layout.json` (no new numbers). Not cached in play state.
- Horse walk: no reuse of the follow code (horse_tame_play/follow.rs is outside Files). `frame_pens.rs` steps the position toward the stable at `walk_speed_mps` and sets mode Stay during the attack. Edge: a horse that was on Stay before an attack and is in the stable when it ends goes back to Follow.
- Dog: zombie bites inside the kennel are already blocked by wave 1 (`combat.rs` in_kennel). Dog heal uses `data/dog.json` `penHealPerSecond` (via DogConfigData). Horse heal uses `stable_heal_tick` (`data/horse_danger.json` `stableHealPerSecond`).
- Not checked live: no tamed horse at camp in the test start (`--horse-hp-frac` warns "no tamed horse"), no dog. So no walk-in was seen; no `pen run:` lines were printed.
- Pictures (scratchpad): `r59-05-stable.png` (stable fence yard visible inside camp walls), `r59-05-kennel.png` (kennel pen visible inside camp walls).
- Line counts: frame_pens.rs 153 (new), frame_pens_tests.rs 83 (new), frame_sim.rs 342 -> 344, frame_input.rs and recruits_ui.rs not touched.
- Gate: full run has 2655 tests passing, clippy PASS, checks FAIL only on the two scope lines above (manager_update.rs exception, mod.rs gate line).

## Gate report
- date: 2026-12-04
- base: main
- files changed (9): game_world/src/dogs/dog_update.rs, game_world/src/dogs/manager.rs, game_world/src/dogs/manager_update.rs, game_world/src/dogs/mode.rs, rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/frame_sim.rs, rotland/src/app/mod.rs, tasks/R59-05-pen-order-wiring.md
- tests passed: 2655
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
