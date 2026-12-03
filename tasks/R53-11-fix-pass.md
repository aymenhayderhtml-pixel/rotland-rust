# R53-11: fix pass for the R53 pictures (close camera, saddle aim and swing, spear notice, two-handed grips)

Rules: `AGENTS.md`, `tasks/LEAD.md`, `tasks/R53-common.md`. Previous: `tasks/R53-10-docs-checks.md` (its Worker notes list the failed pictures).

Test: saddle_upper_clip_wins_over_the_weapon_aim_clip

Files: humanoid/src/stance_tests.rs, humanoid/src/animator.rs, data/stances.json, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/anim_shot.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/horse_ride/weapon.rs, rotland/src/horse_ride/weapon_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/horse_picture_cam.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, tasks/R53-11-fix-pass.md

## Items
1. Horse pictures (`--horse=danger|hurt|dead|fight`) use a close camera (about 4 m) honouring `--horse-cam=side|front|back`, on open ground with no tree between camera and subject.
2. Rider aiming the pistol: picture-only held aim (`--block`), side and front pictures; two-handed upper body over the riding pose, pistol in hand.
3. Knife swing from the saddle: picture-only trigger of a real swing (`--autoattack`), pictures at wind-up, impact and follow-through from the side.
4. Spear refusal: picture with the notice visible.
5. Hurt horse: fleeing horse visibly in frame. Dead horse: lying, clearly seen, not touching the player.
6. Seven two-handed holds on foot (army_rifle, bow, crossbow, fire_axe, hammer, hunting_rifle, spear): close front picture of each; left hand on the weapon.

## Root causes found
- Saddle aim/swing never showed: `humanoid/src/animator.rs` `advance_stance` writes the Aim layer clip and target every tick (the held weapon's stance aim clip), overwriting the rider's `set_aim_pose` clip. Fix: `set_aim_pose` marks the frame; the stance skips the Aim write for that frame.
- army_rifle: no `offHandGrip` in `data/stances.json` (the stance IK only runs with a grip), so the left hand never went to the weapon. Fix: data override copied from the rifle family (`hunting_rifle`).

## Worker notes
**Fixes (in code):**
- Saddle aim/swing hidden by two things: (1) `Animator::update` rewrote the Aim layer each tick from the held weapon's stance (`advance_stance`), now skipped for the frame a saddle pose is set (`aim_pose_held`); (2) the seated riding pose (`set_car`, `car_anim.rs` `apply_car`) zeroes the Aim layer, now restored to the saddle pose (`aim_pose_on`). Tests: `saddle_upper_clip_wins_over_the_weapon_aim_clip`, `saddle_aim_pose_survives_the_seated_riding_pose` (both failed first).
- Saddle gun detection: `ride_pose::upper_clip` read the gun from combat state, which never holds guns, so no gun counted; now reads `play.play.gun`. The rider's pistol was never drawn while riding (`pose_world(..., false)`); the ride branch now draws the weapon.
- army_rifle had no off-hand grip (`data/stances.json` `overrides.army_rifle.offHandGrip` = `[0, 0.03, -0.39]`, the same as hunting_rifle; there is no `tools/blender/weapons/army_rifle.py`, so this value is copied, not measured). Test: `every_two_handed_weapon_has_an_off_hand_grip` (all 15 two-handed ids).
- Close picture camera on foot (`test_flags/horse_picture_cam.rs`, 4 m, honours `--horse-cam`, default side; hurt defaults to front). Fight now uses the close ride picture camera with `--horse-cam`.
- `--cam-dist=<m>` (picture only): sets the orbit camera distance for `--cam-yaw` pictures (anim_shot.rs).
- Hurt: both zombies on one side (8 m and 9.5 m); two zombies on opposite sides cancelled out the flee direction (the horse did not run).
- Dead body at 6 m (`DIST_BODY_M`), was 2 m.

**Pictures in `/tmp/r53-pics/fix/` (17 files), what I saw:**
- `danger-front.png`: horse, two zombies (one at each side) attacking, HUD 99/100 or so. Clear.
- `danger-back.png`: horse with both zombies at its sides, hits on the horse. Clear.
- `hurt-front-260.png`: horse at 25/100 standing in view. The flee is NOT visible in this still: the flee runs (log: 17 m in 2 s, toward +z) but the camera follows the horse, so only the background moves. Fault in the picture, not the rule.
- `dead-front.png`: dead horse lying on the grass, "Your horse is dead", player behind the camera 6 m away. Clear.
- `fight-pistol-aim-side.png`: rider on the saddle, pistol arm forward, pistol in hand (crop checked). Two-handed aim only partly seen (one arm).
- `fight-pistol-aim-front.png`: rider from the front, both hands forward on the pistol at the chest. Clear.
- `knife-swing-1-windup-196.png`: knife arm raised over the head, side view. `knife-swing-2-impact-204.png`, `knife-swing-3-follow-212.png`: arm forward and down. The swing is real (`--autoattack`); the frame names are my reading.
- `spear-refusal-200.png`: spear drawn, notice "Get off to use a two-handed weapon." on screen. Clear.
- `hold-<weapon>.png` x7 (army_rifle, bow, crossbow, fire_axe, hammer, hunting_rifle, spear), front, 1.6 m orbit: each shows a hand on the weapon (army_rifle zoom: both hands on the rifle, checked). The others read as two hands at this size; not zoomed.
- Side danger picture (`danger-side`) not kept: a zombie stands between the camera and the horse.

**Shared lines (lead):** none in `*/src/lib.rs`, `main.rs`, `state.rs`, `mod.rs`, `horse_ride/mod.rs`.
**DECISIONS rows wanted:** `// new: DECISIONS 2026-12-03` tags in horse_picture_cam.rs (4 m, 1.4 m, 0.9 m), apply.rs (9.5 m hurt zombie), horse.rs (6 m body). `docs/DECISIONS.md` not edited (lead).
**Still wrong / open:** hurt flee not visible in a still (camera tracks the horse); side danger view blocked by a zombie; knife swing frame names unverified in play; the old `--horse-hp` / `--horse-weapon` flags unchanged.

## Gate report
- date: 2026-12-03
- base: main
- files changed (13): data/stances.json, humanoid/src/animator.rs, humanoid/src/stance_tests.rs, rotland/src/app/anim_shot.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse_picture_cam.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, tasks/R53-11-fix-pass.md
- tests passed: 2379
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
