# R53-10: picture hooks, round pictures, FPS set, docs (last wave, runs all round checks)

Wave 4 (needs every earlier wave merged). Read first: `tasks/R53-common.md`, `tasks/R53-round.md` ("Lead checks"), `rotland/src/app/test_flags/apply.rs` (`apply_horse_tp`, the R53-06/07/08 hook comments), `rotland/src/app/test_flags/horse.rs` (R53-01 names), `tools/perf_scenes.sh` (the `--set` names and how a scene runs), `tools/README_TOOLS.md`, `docs/CODEMAP.md` (the horse rows, around line 100-115).

Test: danger_checks

Files: rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse_tests.rs (only if the hook needs a test), tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R53-10-docs-checks.md. Pictures go to `/tmp/r53-pics/` (not in the repo).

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
(filled by the helper: the hook placements, the picture list with what you saw, FPS numbers, the FAULT list, the gate result, what was not run)
