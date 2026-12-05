# R61-11: night stalker wiring (brain, night spawn with cap, eye glow in the draw) (wave 3)

Wave 3. Read first: `tasks/R61-common.md` (Night stalker and zombies; Shared names 05, 06), `tasks/R61-05-stalker-rules.md` (`stalker_step`, `may_spawn`, `is_stalker`), `tasks/R61-06-stalker-model.md` (`eye_glow_mesh`, `eye_glow_vertices`, the bone index), `game_zombie/src/zombie/brain.rs` (scream logic at `:92-177`; the update entry point: grep `pub fn update`), `rotland/src/play/spawn.rs:160-185` (the kind pick and the `night` value), `rotland/src/zombies/spawning.rs:227-260` (`spawn_kind_look`), `rotland/src/zombies/types.rs:1-60` (`Look`, `Zombie`), `rotland/src/zombies/rendering.rs` (whole file, `pose` `:15-60`), `rotland/src/app/render_frame.rs:445-460` (where zombie batches are pushed).

Test: stalker_wiring_

Files: game_zombie/src/zombie/brain_stalker.rs (NEW), game_zombie/src/zombie/brain.rs, rotland/src/play/spawn.rs, rotland/src/zombies/spawning.rs, rotland/src/zombies/types.rs, rotland/src/zombies/rendering.rs, game/tests/all/stalker_wiring_tests.rs (NEW), game/tests/all/main.rs (LEAD LINE ONLY), tasks/R61-11-stalker-wiring.md

(8 files, and `brain.rs`, `spawn.rs`, `rendering.rs` are already over 280 lines: each edit is a few lines; put all new logic in `brain_stalker.rs` or a new file. If the eye batch needs a file that is not listed, write the function name and file in Worker notes and stop the eye part.)

## Goal
1. A stalker zombie creeps, freezes when seen and rushes when close (`stalker_step`), and never screams.
2. Stalkers spawn only at night, from the night table, and never more than `maxAlive` at once (`may_spawn`).
3. Its eyes glow in the draw (the `eye_glow_mesh` from task 06, drawn with the stalker's own skin matrices, so the eyes follow the head).

## Do
1. `game_zombie/src/zombie/brain_stalker.rs` (NEW, under 200 lines): `pub fn stalker_override(cfg: &StalkerConfig, to_player_xz: Vec2, player_forward_xz: Vec2, dist: f32, ...) -> StalkerStep` is just `stalker_step`; add the glue that turns a `StalkerStep` into the brain's desired speed and target (`rush` = chase the player; not rush and `speed == 0` = stand still; not rush and `speed > 0` = walk toward the player at `speed`). Read the existing chase/wander code in `brain.rs` and call the same steering. Pick the smallest change: the brain already has chase speed fields (`ZombieDef.chase_speed`); the stalker's speed comes from `StalkerStep.speed` instead.
2. `brain.rs`: for a stalker (`is_stalker(kind)`; the brain must know its kind: check whether `ZombieBrain` has the kind; if not, pass the flag in from the spawn code) the scream branch is OFF (`scream_chance` treated as 0 for stalkers, no `scream` events). Keep the edit to a few lines.
3. `rotland/src/play/spawn.rs` (~`:169-181`): after `pick_type_id_core(...)` returns `kind`: if `is_stalker(kind)` and `!may_spawn(alive_stalkers, max_alive, night)`, pick again from the day table (`pick_type_id_core(rng, false, in_city_core)` returns a walker or runner) — one re-pick only. `alive_stalkers` = count of live zombies with kind `"stalker"` (grep the zombies list API: `Zombies` in `rotland/src/zombies/mod.rs`; add a small `pub fn count_kind(&self, kind: &str) -> usize` in `rotland/src/zombies/spawning.rs` if none exists, with one test). `max_alive` from `StalkerConfig` (loaded once; if loading fails, log `log::error!` and use no stalkers at all).
4. Eyes: `rotland/src/zombies/types.rs` `Look`: add `pub eyes: Option<GpuMesh>` (the eye glow mesh from task 06 on the head bone; `None` for every look but the stalker). Build it where the stalker Look is created (grep `Look {` and the look loader; use `stalker_eyes::eye_glow_mesh(device, head_bone)` with the head joint index found from the rig: grep `head` in the rig code). `rotland/src/zombies/rendering.rs` `pose`: for each look with `eyes` set, push one extra `SkinnedBatch` that uses the same bones slice and the same instances (the stalker instances), with the eye mesh. Keep the existing batch unchanged.
5. The render path (`render_frame.rs:451`) takes the batches from `pose`: no change needed there if `pose` returns them. If the batch type needs a separate list, say so in Worker notes and stop that part.
6. Do NOT add a `SpecialKind`. Do NOT change the zombie's sight or hearing numbers (they come from `zombies.json`).

## Tests (`game/tests/all/stalker_wiring_tests.rs`, NEW; prefix `stalker_wiring_`; pure parts only)
- `stalker_wiring_rush_gives_chase_speed` (the glue: `rush = true` gives the rush speed).
- `stalker_wiring_frozen_when_seen_far` (speed 0 gives "stand still").
- `stalker_wiring_creeping_uses_sneak_speed`.
- `stalker_wiring_no_scream_for_stalker` (the brain's scream flag stays false for `kind == "stalker"` with a player in range: use the existing brain test fixture).
- `stalker_wiring_spawn_refused_by_day_and_cap` (`may_spawn` false at day; false at cap; the re-pick rule as a pure fn `pick_or_repick(kind, allowed) -> &str`: a stalker gives the re-pick value when not allowed).
- Inline (in `rotland/src/zombies/rendering.rs` or `spawning.rs` as `#[cfg(test)]`): `stalker_wiring_count_kind_counts_live_stalkers` and `stalker_wiring_pose_adds_eye_batch_only_for_stalker`.

## Do not
- No new light source. No sound. No change to the walker, runner and other specials' behaviour (run their existing tests: the whole suite must pass).
- No change to `data/zombies.json` or `data/special_zombies.json` (task 05 owns them): if a number is missing, write it in Worker notes.
- No change to the camp-night attackers or the director.

## Worker notes
- (fill in: files, the brain's kind source, the re-pick function name, the head joint lookup you used, the batch change in `pose`, LEAD LINE (`game/tests/all/main.rs`: `mod stalker_wiring_tests;`), any facade `pub use` the test needs, and whether the eye part was done or stopped)
