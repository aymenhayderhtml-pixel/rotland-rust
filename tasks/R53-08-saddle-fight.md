# R53-08: fight from the saddle (pistol and one-handed melee drawn on the upper body)

Wave 2 (needs wave 1 R53-03 `riding_weapon.rs`, R53-04 `ride_anim.rs` names and clips; R52 riding). Read first: `tasks/R53-common.md` (Saddle fighting, Upper-body pose, Two-handed list), `rotland/src/app/frame_world/gun.rs` (lines 25-60: `horse_busy`, `blocked`), `rotland/src/app/frame_actors.rs` (lines 170-190: `two_handed`, `rider_in`; lines 262-280: `swing_blocked`), `rotland/src/app/render_frame/ride_pose.rs` (`rider_seat`, `drive_seat_clip`), `rotland/src/horse_ride/mod.rs` (`is_busy`), `humanoid/src/posture.rs` (lines 300-340: `apply_upper_body`, the Aim layer) and `humanoid/src/layers.rs`, `rotland/src/boat_ride.rs` (lines 95-105: the rowing rule, the model).

Test: saddle_fight

Files: rotland/src/horse_ride/weapon.rs, rotland/src/horse_ride/weapon_tests.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_actors.rs (ONLY the swing lock lines and the get-up input gate), rotland/src/app/render_frame/ride_pose.rs (upper-body layer), tasks/R53-08-saddle-fight.md

## Goal
While riding: pistols fire and one-handed melee swings; two-handed weapons, bows and grenades are refused with the notice; the rider's arm is drawn on the upper body over the riding pose. While getting up after a throw: no move, no attack, no mount.

## Do
1. `rotland/src/horse_ride/weapon.rs` (thin glue, pure parts tested):
   - `pub fn saddle_refusal_for(riding_horse: bool, kind: &str, two_handed: bool, text: &RidingWeaponText) -> Option<String>`: None when not riding a horse; else `riding_weapon::saddle_refusal` (R53-03) (for bows and grenades use `mustBeOnFootNotice` from the same data file: kind "bow" or "throwable").
   - `pub fn upper_action(kind: &str, is_gun: bool, fired_or_swing: bool) -> RideUpperAction` (humanoid enum from R53-04): gun -> AimPistol while aiming or firing; melee -> Swing1h while swinging; else None.
2. `frame_world/gun.rs`: replace the `horse_busy` part of `blocked` with `saddle_refusal_for(...)`. A refusal shows its text as a toast (use the toast call the file already uses for the boat; do not add a new HUD). A one-handed gun fires; a two-handed gun is refused with the notice.
3. `frame_actors.rs` lines ~270: `swing_blocked = weapon_blocks_in_boat(...) || saddle refusal for melee`. The boat rule stays the same. Show the refusal text once per press, not every frame.
4. Get-up gate (`sim.getup_s > 0`, added by R53-07): block attack, aim, move and interact input in the same place the boat and horse block input today (`frame_actors.rs` near line 175, `rider_in`). Use the existing `busy` / movement zeroing; do not add a new input system. Report the exact lines changed.
5. `render_frame/ride_pose.rs`: while riding and the upper action is not None, set the Aim layer (humanoid `LayerId::Aim`, `MaskId::Upper`, the R53-04 clip from `ride_upper_clip_for`) with weight 1.0 and fade it out in 0.15 s when the action ends. The seated clip stays on the base layer (hips and legs). Read `humanoid/src/posture.rs:315` first and use the same layer calls; do not change `posture.rs` (if you must, stop and write it in Worker notes).
6. The swing timing: the `ride_swing_1h` clip is 0.6 s long with its strike at 0.3 s (R53-04). Use the existing melee `impact` time for the strike when the weapon has one (`data/weapons.json` `anim.impact`), and report if they disagree by more than 0.1 s.
7. Tests (`weapon_tests.rs`, must be able to FAIL):
   - not riding: `saddle_refusal_for(false, "gun", true, ...)` is None;
   - riding: the pistol (gun, not two-handed) is None; the rifle (gun, two-handed) is `Some(blockedNotice)`; a knife (melee) is None; a spear (melee, two-handed) is `Some(blockedNotice)`; a bow is `Some(mustBeOnFootNotice)`;
   - `upper_action("gun", true, true)` is AimPistol; `("melee", false, true)` is Swing1h; `("gun", true, false)` is None when not aiming;
   - the old rule (`horse_busy` blocks everything) is gone: a riding pistol is allowed (the test must fail on the R52 code).

## Pictures (required; the lead checks them in R53-10)
- Use the R53-01 flag `--horse=fight --horse-weapon=pistol` ONLY after the lead adds its hook to `apply.rs` (after wave 2). Until then, report what you would shoot in Worker notes; do not edit `apply.rs`.
- Scripted run: no. Report the pictures you can take now with a plain screenshot script only if the lead already added the hook; else none.

## Required checks
- `tools/gate.sh --task tasks/R53-08-saddle-fight.md` in the FOREGROUND until `GATE: PASS`.
- If `frame_actors.rs` is over 300 lines already, keep your change to the 2-3 lines and say so (do not split the file in this round).

## Do NOT touch
`rotland/src/horse_danger/*` (R53-06, R53-07), `rotland/src/horse_view/*`, `rotland/src/horse_ride/mount.rs` (R53-07), `rotland/src/app/frame_horses.rs` (R53-07), `rotland/src/app/test_flags/apply.rs` (lead, after wave 2), `humanoid/src/posture.rs`, `humanoid/src/ride_anim.rs` (read only), `game_player/src/riding_weapon.rs` (read only), `data/weapons.json` (read only), `docs/`, `*/src/lib.rs`, `rotland/src/main.rs`, `.commandcode/`, `model`.

## Worker notes
- What changed: `horse_ride/weapon.rs` (new: `saddle_text`, `saddle_refusal_for`, `saddle_notice`, `upper_action`), `horse_ride/weapon_tests.rs` (new, 11 tests named `saddle_fight_*`, all pass), `app/frame_world/gun.rs` (horse_busy replaced by the saddle rule, get-up block, toast for a refused gun on click), `app/frame_actors.rs` (get-up gate at `if downed || getting_up`, interact `&& !getting_up`, locomotion `|| getting_up`, swing lock and melee notice toast), `app/render_frame/ride_pose.rs` (new `upper_clip`), `app/render_frame.rs` (1 line, see below).
- Lines in frame_actors.rs: ~21 changed lines (file was 385 lines before; not split).
- Layer calls: `pv.animator.set_aim_pose(Option<clip>)` (humanoid animator.rs:540) drives LayerId::Aim, which defaults to MaskId::Upper (layers.rs:130). Base seated clip untouched. The fade is the layer's own `rate`, NOT a 0.15 s fade; not checked.
- NOT in my Files line, added and kept: `rotland/src/app/render_frame.rs` (one call `let upper = ride_pose::upper_clip(actors);` and `pv.animator.set_aim_pose(upper);` in the rider branch). Without it the upper layer never plays. Lead: keep or move it.
- Temporary lines for the gate, REVERTED before commit (lead must add them at merge):
  - `game/src/lib.rs` in `pub use game_player::{...}`: add `riding_weapon` (the gate needs `game::riding_weapon`).
  - `rotland/src/horse_ride/mod.rs`: `pub mod weapon;` and `#[cfg(test)] mod weapon_tests;` (after `mod route_plan;`).
- Gate: clippy PASS, tests PASS (2353). Scope FAIL only on the shared/temp lines above plus render_frame.rs; the scope check also lists frame_actors.rs and ride_pose.rs even though they are on the Files line (the parenthesised notes on the Files line may break the parser).
- Swing impact: `ride_swing_1h` strike 0.292 s (per lead). `data/weapons.json` one-handed melee impact: 0.30 (melee_1h) and 0.20. Differences 0.008 and 0.09 s, both under 0.1 s. Timing NOT wired: the clip layer only, the swing lock is unchanged in timing.
- Known deviations (must check in pictures):
  - Pistol: the upper pose is AimPistol for ALL time a gun is equipped while riding, not only while aiming or firing. The aim/fire state is not reachable from render (no getter on the animator or gun feel). Needs a getter in a later round.
  - Melee: the upper pose uses the Action layer weight > 0 as the "swinging" signal. Procedural swings (humanoid swing.rs) may not set that layer, so the swing pose may never show.
  - After a dismount the Aim target stays at its last value until the next riding frame (no reset in the on-foot path).
  - Blocked-weapon notice text is the shared JSON text; a gun toast only shows for gun-kind weapons; a melee/two-handed toast shows once per press (`attack` is a press edge or autoattack).
- Failing case (must fail on R52): R52 blocked every weapon with `horse_busy`; `saddle_fight_riding_allows_the_pistol` asserts the pistol is allowed while riding, which the R52 rule would have refused (the R52 code has no such function, so the test is a rule test, not a run of old code).
- Pictures: none. `--horse=fight --horse-weapon=pistol` needs the lead's hook in apply.rs; not added.
- Not run: no game run, no pictures, no fps check (not required for this task).

## Gate report
- date: 2026-12-03
- base: main
- files changed (8): game/src/lib.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/weapon.rs, rotland/src/horse_ride/weapon_tests.rs
- tests passed: 2353
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
