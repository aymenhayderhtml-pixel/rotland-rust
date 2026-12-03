# R55-04: dog "go home" on Shift+G (trap 4) + old save check

Wave 1. Read first: `tasks/R55-common.md` (section E), `game_world/src/dogs/manager.rs` (lines 79-103), `game_world/src/dogs/dog.rs`, `game_world/src/dogs/dog_update.rs` (lines 183-212), `game_world/src/dogs/save.rs`, `rotland/src/app/state.rs` (lines 38-83), `rotland/src/app/frame_input.rs` (lines 340-360), `rotland/src/app/frame_sim_actors.rs` (lines 245-285), `game/tests/all/dogs_tests.rs`.

Test: dog_home

Files: game_world/src/dogs/dog.rs, game_world/src/dogs/manager.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_sim_actors.rs, game/tests/all/dogs_tests.rs, tasks/R55-04-dog-go-home.md

## Goal
Wire `Shift+G` (`dog_home`) to `Dogs::go_home()`, keep `G` (`dog_stay`) from firing when `Shift` is held, keep a `Home` dog on terrain height when outside loaded physics chunks, and verify old saves keep loading.

## Do
1. `game_world/src/dogs/dog.rs` & `manager.rs`:
   - On `Dog`: add `pub fn snap_ground_y(&mut self, y: f32)` that sets `self.position.y = y; self.velocity.y = 0.0; self.on_floor = true;` (does NOT reset `motion` idle/moving state).
   - On `Dogs`: add `pub fn snap_home_ground_y(&mut self, y: f32)` that calls `dog.snap_ground_y(y)` when `self.dog` is alive and `dog.mode == DogMode::Home`.
2. `rotland/src/app/frame_input.rs` (around lines 342-358):
   - Add a small pure helper `pub(crate) fn binding_pressed(input: &Input, binding: (KeyCode, bool)) -> bool` checking `input.pressed(binding.0) && (input.held(KeyCode::ShiftLeft) || input.held(KeyCode::ShiftRight)) == binding.1`.
   - When `!dev_typing && !ui.screen_open()` and `actors.dogs` `has_dog()`:
     - If `binding_pressed(input, keys.dog_home)`: call `d.sim.go_home();`, show toast `"Dog: going home"`.
     - Else if `binding_pressed(input, keys.dog_stay)`: call `d.sim.toggle_stay();`, show `"Dog: stay"` / `"Dog: follow"`.
   - Add a unit test in `frame_input.rs` (or `dogs_tests.rs`) for `binding_pressed` with `Shift+G` vs `G` so pressing Shift+G never triggers `dog_stay`.
3. `rotland/src/app/frame_sim_actors.rs` (in `step_dogs`, after `d.update(dt, &ctx, &world.physics)`):
   - If `d.sim.dog().is_some_and(|g| !g.is_dead() && g.mode() == game::DogMode::Home)`:
     - Check `let pos = g.position();` — if `world.physics.ground_height(pos.x, pos.z).is_none()`, call `d.sim.snap_home_ground_y(world.height(pos.x, pos.z));` so a dog walking home across unloaded chunks never falls under gravity.
4. `game/tests/all/dogs_tests.rs` (tests prefixed `dog_home_`):
   - `dog_home_sets_mode_and_dead_ignores`: `go_home()` sets `DogMode::Home`; dead dog stays unaffected.
   - `dog_home_walks_to_camp_and_arrives_as_stay`: spawn dog 25 m from `camp_position`, call `go_home()`, step `dogs.update(...)`, verify it moves toward camp and switches to `DogMode::Stay` on arrival within `home_arrive_distance`.
   - `dog_home_old_save_loads_cleanly`: test loading an old save JSON (both missing `"dog"` key, and `"dog"` with `"mode": "Follow"` / `"Stay"` and no new fields) as well as `"mode": "Home"` round-trip.

## Do not
- Shared file `rotland/src/app/state.rs`: edit it ONLY to run `tools/gate.sh --task`, then `git checkout -- rotland/src/app/state.rs` before committing and write the exact `KeyMap` diff in `## Worker notes` (replace `pub dog_stay: KeyCode` with `pub dog_stay: (KeyCode, bool)` + `pub dog_home: (KeyCode, bool)` using `kb.key_of("dog_stay").unwrap_or((KeyCode::KeyG, false))` and `kb.key_of("dog_home").unwrap_or((KeyCode::KeyG, true))`).
- No sounds. No changes to `game_world/src/dogs/save.rs` format.

## Worker notes
### What changed
- `game_world/src/dogs/dog.rs`: added `Dog::snap_ground_y(&mut self, y: f32)` setting `position.y = y`, `velocity.y = 0.0`, `on_floor = true` without resetting `motion`.
- `game_world/src/dogs/manager.rs`: added `Dogs::snap_home_ground_y(&mut self, y: f32)` to snap living `DogMode::Home` dogs to `y`.
- `rotland/src/app/frame_input.rs`: added `pub(crate) fn binding_pressed(input: &Input, binding: (KeyCode, bool)) -> bool` and unit test `dog_home_binding_pressed_distinguishes_shift_g_from_g`; wired `keys.dog_home` (`Shift+G` -> `d.sim.go_home()` + toast `"Dog: going home"`) before `keys.dog_stay` (`G` -> `d.sim.toggle_stay()` + toast `"Dog: stay"` / `"Dog: follow"`).
- `rotland/src/app/frame_sim_actors.rs`: in `step_dogs`, after `d.update(...)`, if the living dog is in `DogMode::Home` and `world.physics.ground_height(pos.x, pos.z).is_none()`, calls `d.sim.snap_home_ground_y(world.height(pos.x, pos.z))`.
- `game/tests/all/dogs_tests.rs`: added `dog_home_sets_mode_and_dead_ignores`, `dog_home_walks_to_camp_and_arrives_as_stay`, and `dog_home_old_save_loads_cleanly`.

### Shared file lines for lead (`rotland/src/app/state.rs`, reverted before commit)
```diff
--- a/rotland/src/app/state.rs
+++ b/rotland/src/app/state.rs
@@ -41,7 +41,8 @@ pub struct KeyMap {
     pub movement: game::InputBindings,
     pub interact: KeyCode,
     pub reload: KeyCode,
-    pub dog_stay: KeyCode,
+    pub dog_stay: (KeyCode, bool),
+    pub dog_home: (KeyCode, bool),
     pub inventory: KeyCode,
     pub skills: KeyCode,
     pub bounties: KeyCode,
@@ -57,7 +58,8 @@ impl KeyMap {
             movement: game::InputBindings::from_keybindings(kb),
             interact: k("interact", KeyCode::KeyE),
             reload: k("reload", KeyCode::KeyR),
-            dog_stay: k("dog_stay", KeyCode::KeyG),
+            dog_stay: kb.key_of("dog_stay").unwrap_or((KeyCode::KeyG, false)),
+            dog_home: kb.key_of("dog_home").unwrap_or((KeyCode::KeyG, true)),
             inventory: k("inventory", KeyCode::Tab),
             skills: k("toggle_skills", KeyCode::KeyL),
             bounties: k("toggle_bounties", KeyCode::KeyJ),
```

### How to test / see it
- Tests: `dog_home` (`dog_home_binding_pressed_distinguishes_shift_g_from_g`, `dog_home_sets_mode_and_dead_ignores`, `dog_home_walks_to_camp_and_arrives_as_stay`, `dog_home_old_save_loads_cleanly`).
- In game (once `KeyMap` diff in `rotland/src/app/state.rs` is applied by lead): adopt or buy a dog, walk out of camp, press `Shift+G` -> toast shows `"Dog: going home"` and dog runs/walks back to camp and switches to `Stay` (`sit`) on arrival; pressing `Shift+G` does not trigger `dog_stay`, and pressing `G` without Shift still toggles `Stay`/`Follow`.

### Notes / open questions
- `rotland/src/app/state.rs` was temporarily edited only while running `tools/gate.sh` (without it `frame_input.rs` cannot compile), then reverted with `git checkout -- rotland/src/app/state.rs` before committing. Because `rotland/src/app/state.rs` is not in this task's `Files:` list, `gate.sh --task` reports `scope: FAIL` for `rotland/src/app/state.rs` while it is temporarily applied.

## Gate report
- date: 2026-12-03
- base: main
- files changed (7): game/tests/all/dogs_tests.rs, game_world/src/dogs/dog.rs, game_world/src/dogs/manager.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_sim_actors.rs, rotland/src/app/state.rs, tasks/R55-04-dog-go-home.md
- tests passed: 2418
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
