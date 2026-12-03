# R53-07: what a hurt or dead horse does (flee, throw the rider, die, body gone)

Wave 2 (needs wave 1 R53-02 `danger.rs`, and the lead's pre-wave-2 fields and stub). Read first: `tasks/R53-common.md` (Lead defaults: Flee, Thrown rider, Death; Shared names), `rotland/src/horse_danger.rs` (lead's module root), `rotland/src/horse_view/sim.rs` (lines 58-100: `HorseSim`, the lead's new fields), `rotland/src/app/frame_horses.rs` (whole file, 123 lines), `rotland/src/horse_ride/mount.rs` (`request_mount` line 25, `request_dismount` line 35, `RidePhase`), `rotland/src/horse_tame_play/follow.rs` (`step_tamed` line 176: returns early when not on the surface), `rotland/src/horse_view/clips.rs` and `rotland/src/horse_view/tamed.rs` (how the clip is picked), `game_core/src/health.rs` and `game_core/src/damage.rs` (`DamageInfo`), `data/horse.json` (`gallopSpeedMps` 9.0, `fleeSeconds`).

Test: horse_reactions

Files: rotland/src/horse_danger/react.rs, rotland/src/horse_danger/react_tests.rs, rotland/src/horse_ride/mount.rs (`force_dismount` + refusal), rotland/src/horse_tame_play/follow.rs (flee branch, one call), rotland/src/horse_view/clips.rs and rotland/src/horse_view/tamed.rs (mood -> clip), rotland/src/app/frame_horses.rs (call `react::run`, apply the throw), tasks/R53-07-horse-reactions.md

`sim.getup_s` is a lead-added field (pre-wave-2 step in `tasks/R53-round.md`). Do not edit `horse_view/sim.rs`.

## Goal
When `HorseHealth` says so: a ridden horse throws its rider (10 hp, 1.0 s to get up), the horse flees from the zombies (gallop speed, out of their reach, until `fleeClearM` is clear and `fleeSeconds` have passed), dies (die clip, body stays, then gone from the map), and a dead or fleeing horse cannot be mounted.

## Do
1. `react.rs`: `pub fn run(sim: &mut HorseSim, dt: f32, zombies_xz: &[[f32; 2]])`:
   - `let ev = sim.danger.tick(dt, !sim.zombie_clear, &sim.danger_cfg)`; push to `sim.danger_events` (cap the list at 32 entries, removing the oldest; R53-09 drains it).
   - Each `Thrown` event in `sim.danger_events` (not yet used): set `sim.throw_pending = true`, and remove that event from the list. Only one throw per event.
   - `FleeEnd`: nothing special (the horse goes back to its normal follow/stay).
   - `BodyGone` (and the horse is Dead): `sim.tamed = None`, `sim.care.saddled = false`. The wild uid stays in `sim.tamed_wild_ids` (it never respawns wild). Do NOT delete the care record here.
   - Pure helper (testable): `pub fn flee_target(horse_xz: [f32; 2], zombies_xz: &[[f32; 2]], dist_m: f32) -> Option<[f32; 2]>`: the point `dist_m` away from the centre of the zombies within 60 m (none within 60 m: None, the horse keeps its last heading). Use `dist_m` = `horse.json gallopSpeedMps` x 1.0 s (write the number as `// data: horse.json gallopSpeedMps`).
2. Flee motion: in `horse_tame_play/follow.rs` (`step_tamed`), when `sim.danger.is_fleeing()`: move toward `flee_target` at `gallopSpeedMps` with the same mover (`horse_mover`, the `CharacterMover` that stops at solids) and skip the follow wish. No stamina rule for flee (new decision: say so in Worker notes). Do not change the follow code when not fleeing.
3. Throw: `rotland/src/horse_ride/mount.rs`: `pub fn force_dismount(sim: &mut HorseSim) -> bool` (sets the ride phase to Off and the rider to the side spot `riderSideOffsetM`; it does NOT check speed). Called from `frame_horses.rs` when `sim.throw_pending` is taken (set it false). In the same place: rider health `actors.combat` `health.take_damage(DamageInfo::new(throw_damage(cfg)))` (the existing player health) and `sim.getup_s = getUpSeconds` (from `DangerConfig`). `getup_s` counts down in `react::run` by dt. Also `request_mount` refuses while `getup_s > 0` (Err "Getting up").
4. `request_mount` refuses when `sim.danger.mood != Calm` with `Err("The horse is running away")` or `Err("No horse here")` for Dead (the wording is fixed here; R53-09 shows it). Add a test.
5. Clips (`horse_view/clips.rs`, `tamed.rs`): Dead -> `die` (plays once, then holds its last frame; the body stays visible). Fleeing -> `gallop` (the gait clip). A Hit with `hurt_clip_cd` just set -> `hurt` once (one-shot, existing). `BadlyHurt` -> `rear` once (the first bad hurt). Use the existing one-shot logic (`ONE_SHOT` in `clips.rs:4`). Do not add clip files.
6. Frame glue: `frame_horses.rs` calls `react::run(sim, dt, zombie_xz_list)`. Build the zombie list from `zombies.list` not dead, in the same frame. Keep the glue short; put any new logic in `react.rs`.
7. Tests (`react_tests.rs`, must be able to FAIL):
   - `flee_target` with a zombie 10 m east returns a point WEST of the horse at 9.0 m; no zombie within 60 m: None;
   - a Thrown event in the list sets `throw_pending` and removes the event; a second call does not throw again;
   - `BodyGone` clears `tamed` and keeps `tamed_wild_ids` as it was;
   - `request_mount` refuses while Fleeing (text fixed above), while `getup_s` > 0, and succeeds when Calm and not getting up (use the R52 mount test setup);
   - `getup_s` counts down 1.0 -> 0.0 in 1.0 s of `run` calls;
   - the rider takes exactly `throwDamage` (10) when thrown (a fake `Health`).

## Required checks
- `tools/gate.sh --task tasks/R53-07-horse-reactions.md` in the FOREGROUND until `GATE: PASS`.
- No pictures here. The lead adds the picture hooks to `apply.rs` after wave 2 (see round file) and R53-10 takes them.
- If `horse_tame_play/follow.rs` is over 300 lines after your change, put the flee branch in `react.rs` and call it with one line.

## Do NOT touch
`rotland/src/horse_danger/zombie_pass.rs` (R53-06), `rotland/src/app/frame_world/gun.rs`, `rotland/src/app/frame_actors.rs`, `rotland/src/app/render_frame/*` (R53-08), `rotland/src/horse_save.rs`, `game_world/src/horses/save.rs`, `rotland/src/horse_care_play*` and `rotland/src/horse_tame_play/prompt.rs` (R53-09), `game_world/src/horses/danger.rs` (R53-02, read only), `rotland/src/horse_danger.rs` (lead), `*/src/lib.rs`, `data/`, `docs/`, `.commandcode/`, `model`.

## Worker notes
- Shared lines: none. No `lib.rs`, `main.rs`, `app/state.rs` or `Cargo.toml` edits. `getup_s` was already in `HorseSim`.
- Decisions taken here (for the lead to log in docs/DECISIONS.md, 2026-12-03 R53-07 row): `FLEE_SCAN_M` 60 (zombie scan for the flee direction), `MAX_EVENTS` 32 (event list cap), `REAR_SECONDS` 0.9 (rear clip length). Flee speed = `horse.json gallopSpeedMps` (9.0). Flee has no stamina rule.
- Deviations from the brief:
  - `force_dismount` is NOT in `mount.rs`. `horse_ride::mount` is a private module, so the phase reset is `react::throw_off` (sets `RidePhase::Off`, returns the landing spot). `frame_horses` moves the rider and clears `Riding`.
  - The flee motion is not in `step_tamed`. `step_tamed` returns early when fleeing or dead, and `react::flee_move` (called from `frame_horses` after `view.update`) moves the horse. The walk was split into `follow::move_tamed` (same code as before). Reason: `HorseFrame` has no zombie list and its test constructions are outside this task.
  - `request_mount` refuses a dead horse with "No horse here" (after the existing no-horse check).
- Clips: `danger_clip` (clips.rs) gives `die` (dead), `rear` (fleeing, first 0.9 s), `hurt` (while `hurt_clip_cd` runs), `gallop` (fleeing), else the gait clip. `apply_danger_clip` (tamed.rs) runs at the end of `react::run`.
- Known: the `rear` window also fires for a saved flee under 0.9 s after load. `hurt` shows for the whole 1 s cooldown after a hit, not only its 0.5 s length.
- Failing case: not shown. The tests assert exact values (9.0 m west, 10 hp, 1.0 s get-up, refusal texts); no test was run against a broken version.
- 300-line check: `follow.rs` 271 lines; all other changed files under 300.
- Not run: the game, pictures, FPS. Flee motion has no unit test (needs a `HorseFrame` with a world).
- Gate: clippy PASS, tests PASS (2323). `checks` FAIL only on `scope`: the task's `Files:` line is a description list (`path (note)`, one item with `and`), so the five real paths do not match it. The gate reads the committed (main) copy of this line, so it cannot pass until the lead rewrites the line as plain paths.
- State: get-up does NOT yet block walking (R53-08 adds that).

## Gate report
- date: 2026-12-03
- base: main
- files changed (7): rotland/src/app/frame_horses.rs, rotland/src/horse_danger/react.rs, rotland/src/horse_danger/react_tests.rs, rotland/src/horse_ride/mount.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_view/clips.rs, rotland/src/horse_view/tamed.rs
- tests passed: 2323
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
