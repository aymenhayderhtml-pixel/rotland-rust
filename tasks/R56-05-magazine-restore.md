# R56-05: restore the loaded magazine after save and load

Wave 1 (start when a slot frees up: at most 4 helpers run at once; this is the 5th). Read first: `tasks/R56-common.md` (section 4), `rotland/src/shooting/mod.rs`, `rotland/src/shooting/update.rs:70-130`, `rotland/src/shooting/tests_gun.rs` (pattern), `rotland/src/play.rs:55-70,170-180`, `rotland/src/app/save_load.rs:60-90`, `rotland/src/app/start_world.rs:255-290`, `save/src/systems/weapons.rs`, `game_player/src/guns.rs:15-45`.

Test: magazine

Files: rotland/src/shooting/mod.rs, rotland/src/shooting/tests_magazine.rs, rotland/src/play.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, tasks/R56-05-magazine-restore.md

## Goal
Every gun's loaded rounds are saved and come back after load. Today only the equipped gun is saved (from `last_shot`), and nothing reads it back, so a loaded pistol starts with a FULL magazine (`update.rs:88-90`).

## Do
1. `rotland/src/shooting/mod.rs`:
   - `pub fn magazine_rounds(&self, weapon_id: &str) -> Option<u32>` (`self.guns.get(weapon_id).map(Gun::rounds)`). Not `cfg(test)`.
   - `pub fn all_magazines(&self) -> HashMap<String, i32>`: every gun in `self.guns` (rounds as i32). Include guns with 0 rounds.
   - `pub fn restore_magazines(&mut self, rounds: &HashMap<String, i32>)`: for each entry with `rounds >= 0`, insert `Gun::new(rounds as u32)` (clamp to the weapon's magazine size is done by `sync_mag_cap` later; do not call it here). Negative values are skipped.
   - Keep `set_magazine` (test hook) as it is.
2. `rotland/src/play.rs`: add `pub fn shooting(&self) -> &Shooting` and `pub fn shooting_mut(&mut self) -> &mut Shooting` on `PlayState` (the field is private, line 64).
3. `rotland/src/app/save_load.rs` lines 75-82: replace the single-gun map with `play_state.shooting().all_magazines()`. Keep `equipped` as it is. The save struct and its serde defaults are NOT changed (`save/src/systems/weapons.rs:7-12` already has `magazines` with `#[serde(default)]`).
4. `rotland/src/app/start_world.rs` (near line 278, right after `saved_equipped` is read): if `file.systems.weapons` is `Some(w)`, call `play_state.shooting_mut().restore_magazines(&w.magazines)`. Only that line and its one-line comment.
   - Old saves have an empty `magazines` map: nothing changes for them (the gun starts full, as today).
5. Tests (`rotland/src/shooting/tests_magazine.rs`, NEW, register in `shooting/mod.rs` as `#[cfg(test)] mod tests_magazine;`; test names contain `magazine`):
   - `magazine_round_trip_keeps_rounds`: set pistol 7 via `set_magazine`, `all_magazines()` gives `{"pistol": 7}`; a new `Shooting` with `restore_magazines` of that map gives `magazine_rounds("pistol") == Some(7)`.
   - `magazine_restore_keeps_every_gun`: pistol 3, rifle 0, shotgun 12 -> all three restored (rifle 0 stays 0, does not become full).
   - `magazine_restore_skips_negative`: `-1` is skipped; no entry created.
   - `magazine_old_save_empty_map_leaves_guns_unset`: restoring an empty map leaves `magazine_rounds` None (so first use still gives a full magazine, as today).
   - `magazine_save_file_without_magazines_loads`: a `WeaponsSaveData` JSON with only `"equipped": "pistol"` deserializes with an empty `magazines` map (serde default). Put this test in `save/tests/saves.rs` only if you can do it without touching other tests; otherwise in `tests_magazine.rs` using `save::WeaponsSaveData`.
   - Save then load in one process: a test with `Shooting::new(seed)` + `set_magazine` + `all_magazines` + `restore_magazines` into a second `Shooting` gives the same `magazine_rounds` for every gun.
6. Scope: do NOT change how reloading or firing works; do NOT add a save field; do NOT touch `game_player/src/guns.rs`.

## Do not
- No sounds. No change to ammo counts in the bag. No change to `last_shot` (HUD).
- Do not edit `rotland/src/app/state.rs`, `rotland/src/main.rs`, `game/src/lib.rs` (lead).

## Worker notes
- Files changed: `rotland/src/shooting/mod.rs` (added `magazine_rounds`, `all_magazines`, `restore_magazines`, `mod tests_magazine`), `rotland/src/shooting/tests_magazine.rs` (new, 6 tests), `rotland/src/play.rs` (`shooting()` and `shooting_mut()` on `PlayState`), `rotland/src/app/save_load.rs` (magazines saved for every gun), `rotland/src/app/start_world.rs` (restore after load, 3 lines).
- Shared lines: none needed by this task. No shared file touched.
- How to see it: `rotland --save-dir=/tmp/r56-saves --broken-loops=ammo` (R56-01 flag), fire 3 rounds, save, load; the HUD ammo must match. Not run in-game by this helper (gate only).
- Open questions: none. Old saves (empty `magazines`) start full as before.

## Gate report
- date: 2026-12-04
- base: main
- files changed (6): rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/play.rs, rotland/src/shooting/mod.rs, rotland/src/shooting/tests_magazine.rs, tasks/R56-05-magazine-restore.md
- tests passed: 2440
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
