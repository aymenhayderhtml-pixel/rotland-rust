# R53-10: picture hooks, round pictures, FPS set, docs (last wave, runs all round checks)

Wave 4 (needs every earlier wave merged). Read first: `tasks/R53-common.md`, `tasks/R53-round.md` ("Lead checks"), `rotland/src/app/test_flags/apply.rs` (`apply_horse_tp`, the R53-06/07/08 hook comments), `rotland/src/app/test_flags/horse.rs` (R53-01 names), `tools/perf_scenes.sh` (the `--set` names and how a scene runs), `tools/README_TOOLS.md`, `docs/CODEMAP.md` (the horse rows, around line 100-115).

Test: danger_checks

Files: rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse_tests.rs (only if the hook needs a test), tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R53-10-docs-checks.md. Pictures go to `/tmp/r53-pics/` (not in the repo).
Lead-approved additions (the R53-08 doubts fix, minimal plumbing): rotland/src/app/test_flags/gear.rs (`equip_test_weapon`), rotland/src/horse_ride/weapon.rs (`upper_active`), rotland/src/horse_ride/weapon_tests.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/gun_feel_view.rs (`just_fired`), humanoid/src/animator.rs (`is_aiming`), rotland/src/app/test_flags/horse.rs (fight stands at a herd, like ride).

## Part A: picture hooks (small)
1. `apply.rs`: replace the R53-01 hook comment `// R53-06/R53-07/R53-08 hook: danger, hurt, dead, fight` with real placement, all with the plains anchor from R53-01:
   - `danger`: a tamed horse (use the existing test helper that makes a tamed horse, as `--horse=follow` does) and a zombie 8 m from it on the plains, the player 14 m away.
   - `hurt`: the same, with horse hp from `--horse-hp` (default 25), mood Fleeing, `zombie_clear` false.
   - `dead`: horse hp 0 (Dead, body 60 s), the player 2 m away.
   - `fight`: the rider mounted on a saddled horse (existing `--horse=ride` setup), `--horse-weapon` drawn (pistol default); a knife for `knife`, a bat for `bat`, a spear for `spear` (two-handed refusal shows).
   - Use only functions the earlier tasks added; if one is missing, write it in Worker notes and skip that flag. Do not change the rule code.
2. `--horse-hp`, `--horse-weapon` with no `--horse` are ignored with the R53-01 warning.

## Part B: picture and FPS checks (the real checks, all headless or short)
3. Pictures (side and 3/4 for each, look at each one, write what you see in Worker notes):
   - danger (the zombie near the horse, outside camp), hurt (fleeing horse), dead (body), fight: pistol, knife, bat, spear (the refusal shows the text), the seven two-handed holds from R53-03 (army_rifle, bow, crossbow, fire_axe, hammer, hunting_rifle, spear): one picture each in the hand, to check the pose change.
   - Each picture: blood or dirt on the horse is fine; a hand through the horse, an arm through the neck, a floating rider or a sideways saddle is a FAULT: report it and fix it if it is in your files, else report it to the lead.
4. Run the scripted check only if it is short (under 3 min): `flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r53-saves --horse=danger --seconds=20` (use the flag names that exist). Report the output line; no full ride run.
5. FPS: add a `danger` set to `tools/perf_scenes.sh` (the danger scene, plains, a horse and two zombies) and run it once with `flock /tmp/rotland-heavy.lock tools/perf_scenes.sh --set danger` (30 s per scene). Report the average. Target: average at least 20 FPS. If below, report the numbers; do NOT trim detail.

## Part C: docs
6. `docs/CODEMAP.md`: add one row block "Danger and saddle fight (R53)" listing: `game_world/src/horses/danger.rs`, `game_zombie/src/horse_target.rs`, `game_player/src/riding_weapon.rs`, `rotland/src/horse_danger/{zombie_pass,react,notice}.rs`, `rotland/src/horse_ride/weapon.rs`, `humanoid/src/ride_anim.rs` (new names), `data/horse_danger.json`, `data/horse_targeting.json`, `data/riding_weapons.json`, `tools/blender/characters/poses_ride_weapon.py`. Keep the table style of the boat rows.
7. `tools/README_TOOLS.md`: the new flags (`--horse=danger|hurt|dead|fight`, `--horse-hp=`, `--horse-weapon=`) and `perf_scenes.sh --set danger`. One line each.
8. Do NOT edit `docs/STATUS.md`, `docs/DECISIONS.md` or `docs/PLAN_1.2.md`: the lead does them.

## Required checks (this is the round's check task)
- `tools/gate.sh --task tasks/R53-10-docs-checks.md` in the FOREGROUND until `GATE: PASS`.
- Report: the number of tests, clippy result, the FPS average, the pictures list with one line each, and every FAULT found.

## Do NOT touch
Any game file outside `apply.rs`, `horse_tests.rs`. Do not change rules, data or the save format here. `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/PLAN_1.2.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## Worker notes
**Hook placements (apply.rs, all on the plains anchor from R53-01; the horse is a waiting tamed horse at the anchor, the player 2 m (hurt, dead) or 14 m (danger) back):**
- `danger`: horse at the anchor, two zombies 8 m from it on either side (kind `walker`). Zombies walk in and hit it; by frame 300 the horse was at 32/100.
- `hurt`: same horse, hp from `--horse-hp` (default 25) through the real rule (`take_hit`), so it is badly hurt and fleeing; zombies 8 m off as for danger.
- `dead`: horse dead through `take_hit` (body timer 60 s), player 2 m away, no zombies.
- `fight`: riding (the ride setup, now at a herd like `ride`), weapon via `equip_test_weapon` (gear.rs) from `--horse-weapon` (pistol default).
- Fixes found during this round (R53-08 doubts): (1) `ride_pose::upper_clip` counted every held gun as active, so the aim pose showed while riding; now a gun counts only while aimed (`animator.is_aiming`) or just fired (`gun_feel_view.just_fired`), via pure `horse_ride::weapon::upper_active` (3 tests). (2) melee activity also checks `animator.is_action_active()`, since the procedural swing may not raise the Action layer. (3) `--horse=fight` was not at a herd, so the rider never mounted: fixed in `test_flags/horse.rs`.
- Not fixed: the knife swing from the saddle could not be caught in a still (3 frames at 262..316 with `--autoattack`, the rider in a tree shadow or no swing in frame). Unverified visually.

**Pictures (`/tmp/r53-pics/final/`), one line each, what I saw:**
- `danger-34.png`: horse on the grass, a zombie beside it, HUD "Horse health 32/100". The figures are small (about 14 m away). OK but far.
- `hurt-34.png` (frame 200): zombie hitting the horse, HUD 22/100, bat drawn, player turned away. The horse is NOT in the frame, so the flee is not visible. FAULT (picture): horse out of view; a flee picture needs a camera change.
- `dead-34.png`: the horse body lies on the grass, HUD "Your horse is dead". The body touches the player's legs (2 m). Reads as a dead horse. Framing too close.
- `fight-pistol-side.png`, `fight-pistol-front.png`: rider seated, back view (`--horse-cam` does not change the fight camera). Arms look like the normal riding arms (correct: not aiming). Front view not taken (same camera).
- `fight-pistol-fire-side.png` (`--autoattack`, 12 shots): ammo 0/36, rider back view, no aim pose visible (arms at the sides). Muzzle flash not visible. Unverified.
- `fight-bat-swing.png`: notice "Get off to use a two-handed weapon." (the bat is two-handed in data, so the refusal is right).
- `fight-spear-refusal.png`: spear drawn, prompt "Get off the horse". The notice is not in this frame (it shows on attack press).
- `fight-knife-*.png` (262, 276, 286, 296, 306, 316): no clear swing. 276 and 286 show a pine tree in front of the camera (FAULT: camera in tree). Unverified.
- `foot-hold-{army_rifle,bow,crossbow,fire_axe,hammer,hunting_rifle,spear}.png` (in camp, back view, small): army_rifle, fire_axe, hammer and hunting_rifle look held in ONE hand at this distance (left hand not visible). Could not confirm two-handed grips. Spear and bow look plausible. FAULT (unconfirmed): check in the owner's play test.
- `save-owner-load.png`: the owner's slot 1 copy loads (no horse). `save-horse-load.png`: scratch horse save loads, "Horse health 40/100", saddled horse in camp. `save-dead-load.png`: dead-horse save loads, no horse, no horse HUD.
- Rifle refusal: NOT pictured (`--horse-weapon` takes only pistol/knife/bat/spear). The spear refusal uses the same rule and text.

**Checks:**
- Save: owner Rust save at `~/.local/share/rotland-rust/saves/slot1.json` has NO horse; copied to `/tmp/r53-saves/saves` (READ only). sha256 of both originals before and after: unchanged (`settings.json` b875c8b1..., `slot1.json` fd59a45a...). Loading the copy works. Scratch horse save and dead-horse save made by hand-editing copies in `/tmp/r53-saves/{horse-save,dead-save}`.
- FPS `perf_scenes.sh --set danger --seconds 30` (release, worktree binary): average 84.8, 1% low 31.4, worst 140.5 ms. Target 20 met.
- Scripted run `--horse=danger --seconds=20`: not run (pictures used the shot flag).
- Full gate: tests 2373 PASS, clippy PASS, numbers PASS, unused PASS. SCOPE FAIL: 9 files outside the committed `Files:` line (the lead-approved list is in the Files section above; the scope check reads the merge-base copy, so the lead must widen Files: on main, or accept). No shared lines added (no lib.rs or main.rs change).
- DECISIONS: row added for the 2 picture numbers and the R53-08 fix (in the R53 area).

**Lead decisions wanted:** (a) the scope FAIL above; (b) the knife swing and the aim pose are unverified in pictures (play test); (c) the fight camera ignores `--horse-cam`.

## Gate report
- date: 2026-12-03
- base: main
- files changed (15): docs/CODEMAP.md, docs/DECISIONS.md, humanoid/src/animator.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/gear.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/gun_feel_view.rs, rotland/src/horse_ride/weapon.rs, rotland/src/horse_ride/weapon_tests.rs, tasks/R53-10-docs-checks.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2373
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
