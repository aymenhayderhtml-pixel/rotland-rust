# R53-06: zombies go for the owned horse and hurt it (wiring, outside camp only)

Wave 2 (needs wave 1: R53-02 `danger.rs`, R53-05 `horse_target.rs`; and the lead's pre-wave-2 lines). Read first: `tasks/R53-common.md` (Lead defaults: horse health, zombie hits, zombie targeting, camp check; Shared names), `rotland/src/horse_danger.rs` (lead's module root: `pub mod zombie_pass; pub mod react;`), `rotland/src/app/frame_sim_zombies.rs` (lines 20-60: `step_zombies_and_events`, its args), `rotland/src/app/frame_sim.rs` (lines 30-60: `player_in_safe_zone`, and the zombie call), `rotland/src/app/frame_team.rs` (lines 187-200: the teammate hit pattern), `game_zombie/src/zombie/brain_extras.rs` (line 42 `alert_chase`) and `game_zombie/src/zombie/brain_actions.rs` (how `ctx.target` is used: READ THIS FIRST and report, see UNPROVEN in common).

Test: horse_zombie_hits

Files: rotland/src/horse_danger/zombie_pass.rs (new), rotland/src/horse_danger/zombie_pass_tests.rs (new), rotland/src/app/frame_sim_zombies.rs (one call line), game_zombie/src/zombie/ (only if needed, see step 1), tasks/R53-06-zombie-hits.md

## Goal
When the owned horse (tamed, alive) is outside camp, zombies within `aggroRangeM` that are nearer to the horse than to the player go for it, and zombies within `hitRangeM` hurt it at their rate. Wild horses are never targets. Inside camp nothing targets it.

## Lead-owned fields (added before this wave; do not add them yourself)
`HorseSim` (`rotland/src/horse_view/sim.rs`) has: `pub danger: HorseHealth`, `pub danger_cfg: DangerConfig`, `pub danger_events: Vec<HorseEvent>`, `pub throw_pending: bool`, `pub zombie_clear: bool`, `pub getup_s: f32` (all initialised in `HorseSim::new` / reset). Use them; do not change their types. Nobody else edits `sim.rs` in R53.

## Do
1. `zombie_pass.rs`: `pub fn run(sim: &mut HorseSim, zombies: &mut Zombies, player_xz: [f32; 2], horse_in_camp: bool, ridden: bool, dt: f32)`:
   - Does nothing when `sim.tamed` is None, or `sim.danger.is_dead()`.
   - `horse_xz` = the tamed horse's position (x, z). Walk `zombies.list` (not dead): `pick_target(...)` (R53-05). For `Horse`: call the zombie's `alert_chase(horse position)` ONCE per zombie per target change (the brain's way to walk toward a point: `brain_extras.rs:42`). LEAD DECISION: if `alert_chase` still walks to the player (see UNPROVEN), add a small target override in the zombie brain (e.g. `set_lure(Option<Vec3>)` that chase and attack-facing use instead of `ctx.target`, cleared when the pass picks the player; the player takes no hit from a lured zombie that is far from them). Keep it minimal and add a test that a lured zombie's distance to the horse shrinks while the player stands elsewhere.
   - For a zombie that targets the horse AND `in_hit_reach`: damage this frame = `horse_hit_per_second(attack_damage, attack_cooldown, min_cooldown) * dt`. Sum all, then call `sim.danger.take_hit(sum, ridden, &sim.danger_cfg)` ONCE per frame when `sum > 0`, and push the returned events into `sim.danger_events`. Skip the call when the sum is 0.
   - Set `sim.zombie_clear` = true when no living zombie is within `fleeClearM` (`data/horse_danger.json`, read through `sim.danger_cfg`) of the horse.
   - `horse_in_camp` true: no target, no hit, `zombie_clear` as above.
   - Use the same `MIN_ATTACK_COOLDOWN` value as R53-05 (`data/horse_targeting.json`). No new numbers.
2. `rotland/src/app/frame_sim_zombies.rs`: one call to `crate::horse_danger::zombie_pass::run(...)`, placed after `step_zombies_and_events` returns, only when the horse view exists. Compute `horse_in_camp` with the same settlement test as the player (`frame_sim.rs:35-37`) on the horse position: if that is not reachable from this function, pass it in from `frame_sim.rs` (one added argument, say so in Worker notes). Compute `ridden` from `actors.riding` / `ride_phase.is_busy()` (see `rotland/src/horse_ride/mod.rs:43`).
3. Pure glue tests (`zombie_pass_tests.rs`, must be able to FAIL), using small fake zombie data if the zombie type cannot be built in a test (say so):
   - a zombie 8 m from the horse, outside camp: `take_hit` is called with > 0 (check the hp drops);
   - the same zombie with the horse in camp: hp unchanged, no event;
   - a wild (not tamed) horse with a zombie at 1 m: no hit;
   - a dead tamed horse: no hit;
   - two zombies in reach: the damage is the sum of both rates.
4. Report in Worker notes: how many zombies a frame the pass loops over (cost), and whether `alert_chase` makes a zombie walk to the horse (picture or run is NOT required; a scripted run is NOT required in this task).

## Required checks
- `tools/gate.sh --task tasks/R53-06-zombie-hits.md` in the FOREGROUND until `GATE: PASS`.
- No game run, no pictures (R53-10 checks them).
- Every new number from data (no new numbers in this task).

## Do NOT touch
`rotland/src/horse_danger.rs` (lead), `rotland/src/horse_danger/react.rs` (R53-07), `rotland/src/horse_view/sim.rs` (lead added the fields), `rotland/src/app/frame_horses.rs` (R53-07), `rotland/src/app/frame_world/gun.rs`, `rotland/src/app/frame_actors.rs`, `rotland/src/app/render_frame/*` (R53-08), `game_world/`, `game_player/`, `data/`, `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`.

## Worker notes
(filled by the helper: the brain's point-walk answer (UNPROVEN closed or not), the args added, failing case, cost per frame, what was not run)
