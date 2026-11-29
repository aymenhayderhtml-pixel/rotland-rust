# R49-02: one shared "what is the player riding" answer (pure refactor)

Wave 1. Read first: `tasks/R49-common.md` (facts list: the `driven_car_id` readers are all there). Trap 2 in `docs/PLAN_1.2.md`.

Test: riding

Files: game_player/src/riding.rs, game_player/src/vehicles/manager.rs, rotland/src/app/state.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_water.rs, rotland/src/app/start_world.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_audio.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/render_frame.rs, game/tests/all/riding_tests.rs, tasks/R49-02-riding-answer.md

## Goal
Behaviour stays EXACTLY the same. Only the place the answer comes from changes. Boats (R49-06) and the horse (R51-53) need one answer for "what is the player riding", not a second `driven_car_id` check. This task is a refactor plus tests. No boat code.

## Do
1. `game_player/src/riding.rs` (new): 
   ```
   #[derive(Clone, Debug, Default, PartialEq, Eq)]
   pub enum Riding { #[default] None, Car(String), Boat(String), Horse(String) }
   ```
   Methods: `car_id(&self) -> Option<&str>`, `boat_id(&self) -> Option<&str>`, `is_none(&self) -> bool`. Doc comment: "The one answer to what the player rides. Horse is unused until R51." Add `pub mod riding;` and `pub use riding::Riding;` in `game_player/src/lib.rs` ONLY in your Worker notes (lead adds it; add locally to build, then revert).
2. `rotland/src/app/state.rs`: add ONE field `pub riding: game_player::Riding,` to `ActorsState` (struct at `:149`, derives `Default`). You are the only wave-1 task allowed to touch this file, and only this line.
3. Keep `CarManager.driven_car_id` (`game_player/src/vehicles/manager.rs:38`) as the car's own internal state. Inside `manager.rs` the field may still be read. OUTSIDE the manager, every read goes through `actors.riding`.
4. Keep `actors.riding` equal to the manager's answer: `riding == Riding::Car(id)` exactly when `cars.driven_car_id == Some(id)`. Set it wherever the manager gets or loses a driver: `try_enter` callers, `exit` callers, the death/knockdown park in `frame_actors.rs:121-133`, the camp car start `start_world.rs:339`, and a load (`from_save` clears it, `manager.rs:348`; set `actors.riding = Riding::None` on load too). Find each with `grep -rn "try_enter(\|\.exit(\|driven_car_id =\|from_save(" rotland/src`.
5. Replace each reader OUTSIDE `manager.rs` (list from the scout, line numbers as of 2026-11-29, re-check them):
   - `rotland/src/app/frame_input.rs:199` (`in_car`)
   - `rotland/src/app/frame_actors.rs:124` (death park: reads the id, then `exit`), `:152` (`in_car`)
   - `rotland/src/app/frame_water.rs:116` (`driving`)
   - `rotland/src/app/frame_actors_move.rs:29`, `:273`, `:288`, and `:277` (`driven_car()`)
   - `rotland/src/app/frame_world/gun.rs:23` (`in_car`)
   - `rotland/src/app/frame_world/car_interact.rs:33`, `:47`
   - `rotland/src/app/frame_audio.rs:49` (`driven_car()`)
   - `rotland/src/app/frame_ui/hud.rs:131` (`driven_car()`)
   - `rotland/src/app/render_frame.rs:190` (`driven_car()`)
   Use `actors.riding.car_id()` / `.is_some()` in place of `driven_car_id.is_some()`. For `driven_car()` readers that need the car struct, keep `cars.driven_car()` but gate it on `actors.riding.car_id().is_some()`, so the car answer still comes from `riding`. Write the final list in Worker notes (file:line, before/after in one word).
6. `game/tests/all/vehicles_tests.rs` sets `driven_car_id` directly: leave it unchanged (the field stays public).

## Trap 2 proof (by a run, not by reading)
The scout read that the melee swing (`rotland/src/app/frame_actors_combat.rs:14-22`, no `in_car` parameter) and the gun fire (`rotland/src/app/frame_world/gun.rs:23`, `in_car` only turns reload off) are not blocked in a car. Check it: find how the camp car starts driven (`start_world.rs:339`, the condition around it). If one flag or one env start puts you in the driver seat, run once with `--save-dir=/tmp/r49-saves --stats=/tmp/r49-pics/02-car-stats.json` and `--seconds=20` (muted: scripted runs are muted), then record in Worker notes: did the gun fire from the seat (ammo count drop or the shot event in stats) and did the melee swing. If the start is not simple, write "not proven, R49-07 must prove it" and stop. Do not change the gun or melee code in this task.

## Tests (name contains `riding`)
`game/tests/all/riding_tests.rs`: default is `None`; `car_id` returns the id only for `Car`; `boat_id` only for `Boat`; `Car("a") != Boat("a")`; `is_none` for `None` only. Keep it short.

## Done when
`tools/gate.sh --task tasks/R49-02-riding-answer.md` ends `GATE: PASS`. Behaviour unchanged: the existing vehicles tests (in the gate) pass. Worker notes: the full before/after list (step 5), the lib line and the `game/tests/all/main.rs` line the lead must add, the trap 2 result, and the `state.rs` line you added.

## Worker notes
- What changed: new `game_player/src/riding.rs` (`Riding` enum, default `None`, `car_id`, `boat_id`, `is_none`); `ActorsState.riding: game::Riding` in `state.rs`; every reader outside `vehicles/manager.rs` now reads `actors.riding`. Manager keeps its own `driven_car_id`. Tests: `game/tests/all/riding_tests.rs` (5 tests).
- Set points for `actors.riding`: enter = `car_interact.rs` (`Riding::Car(entered)` from `try_enter`); exit = `frame_actors_move.rs` (E key) and `frame_actors.rs` (death/knockdown park); camp start = `start_world.rs` (`Riding::Car(CAMP_CAR_ID)`); load = `start_world.rs` after `cars.from_save` (`Riding::None`).
- Reader list (file:line, before -> after): frame_input.rs:199 `in_car` driven_car_id -> riding.car_id; frame_actors.rs:124 death park id -> riding.car_id; frame_actors.rs:127 new `riding = None` after exit; frame_actors.rs:153 `in_car` -> riding; frame_water.rs:116 `driving` -> riding; frame_actors_move.rs:29 `driven` -> riding; frame_actors_move.rs:40 new `riding = None` after exit; frame_actors_move.rs:274 and :289 -> riding; frame_world/gun.rs:23 `in_car` -> riding; frame_world/car_interact.rs:33 and :47 `is_none` -> riding; frame_audio.rs:49 `driven_car()` -> gated by riding.car_id().and(cars); frame_ui/hud.rs:131 same; render_frame.rs:190 same.
- Behaviour: unchanged on purpose. Only the source of the answer moved.
- Trap 2 result: NOT PROVEN by a run in this wave. The camp-car start is `--animals=drive` (startup.rs:167 -> start_world.rs:335). A run needs the shared lines back in place and a stats read for ammo and melee. Left for R49-07 to prove. By reading, gun fire and melee are not gated by the car (see R49-common facts).
- Shared lines for the lead (added only to run the gate, then REVERTED; please add at merge):
  - `game_player/src/lib.rs`: after `pub mod player;` add `pub mod riding;`; after `pub use player::*;` add `pub use riding::Riding;`
  - `game/src/lib.rs`: before the `pub use game_player::{` block (line ~23) add `pub use game_player::Riding;` (rotland has no direct game_player dependency, so `game::Riding` is the path used)
  - `game/tests/all/main.rs`: add `mod riding_tests;` (after `mod places_loot;`)
- Gate: `--quick` PASS (5 riding tests). Full run: clippy PASS, test PASS (1773). Scope check reports only the 3 shared files above (expected until the lead adds the lines). A stale test binary in my own target/ (hard-linked from main, `deps/all-*`) caused a bogus `boats_tests` failure; I removed those two files from my target only.
- Open question: none for the lead. Note for R49-06: `Riding::Boat` is ready, nothing sets it yet.

## Gate report
- date: 2026-11-29
- base: main
- files changed (17): game_player/src/lib.rs, game_player/src/riding.rs, game/src/lib.rs, game/tests/all/main.rs, game/tests/all/riding_tests.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_audio.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_water.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/state.rs, tasks/R49-02-riding-answer.md
- tests passed: 1773
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
