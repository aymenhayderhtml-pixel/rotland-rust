# R59-09: fix pass (lead)

Read first: `tasks/R59-common.md`, Worker notes of `tasks/R59-06-docs-checks.md` and `R59-08-pen-finish.md`.

Test: _

Files: rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/test_flags/pen_setup.rs, rotland/src/app/test_flags/squad_flags.rs, rotland/src/app/test_flags/squad_flags_tests.rs, rotland/src/app/test_flags/camp_pen_pose.rs, rotland/src/app/test_flags/tick.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_recruit_revive.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/recruit_revive_prompt.rs, tasks/R59-09-fix-pass.md
(Touch another file only if the measured cause is there; say which and why in Worker notes.)

## Faults (for each: first a failing test or a printed measured number that shows the cause, then the fix, then a NEW picture that shows it gone; LOOK at the picture)
1. The horse and the dog are NOT VISIBLE in any pen picture (day, night, kennel view), although the HUD says "Pen" and the pen run says inside=true. Print each animal's position, ground height, pen centre and whether it is in the draw list on the shot frame. Candidates (unproven): not added to the renderer's list when created by the test flags; wrong height (under ground / inside the building or roof); hidden inside the stable walls; view distance/sync. If this can also happen to the owner's real horse or dog (not only test flags), fix the real path. Pictures: horse and dog clearly visible standing in their pens by day, and during a night attack. If they are only hidden under a roof, move the stand point into the open yard (data).
2. `--camp-pose=inside --downed-recruit` shows no downed recruit and no "Hold E: revive" prompt. Check whether the test session has any hired recruit at all; if not, the flag must hire one next to the player (flag only), then down it. Also confirm from code AND picture that the real prompt works within `recruitReviveReachM`, and add a scripted/pure test that holding E for `reviveSeconds` through the real frame function revives it.
3. Picture of a downed player being revived by a recruit if a flag makes it easy; else say NOT SEEN.

Then the full gate (`tools/gate.sh --task tasks/R59-09-fix-pass.md`) until GATE: PASS, and re-run both pen runs (commands in R59-06 step 4).

## Do not
No sounds, never real save folders, never `pkill -f`, do not commit `assets/models.pack`.

## Worker notes
Fault 1 (horse and dog not visible in pen pictures). Measured, not guessed (temporary print of the horse each frame, removed again):
- The animal was drawn (`draws=4`, ground y 0.767 = terrain), and its pen was right (stable centre 85.5,-22.5; `in_stable=false` at spawn).
- CAUSE: the test animal was spawned 3 m from the player towards the camp centre (`spot_in_camp`). The pen pose camera faces the pen, so the horse stood BEHIND the camera (dot product of camera forward and horse offset was negative: horse offset (2.2,-2.0), camera forward (-0.74,0.67)). Not in any picture. Same for the dog (spawned at +1 m X).
- FIX (`test_flags/pen_setup.rs`): with `--camp-pose=stable|kennel` and no `--pen-run`, the test horse/dog is spawned standing in its pen (`pen_picture_xz`, unit-tested). Pen runs still start outside and walk in.
- Left as is (found, not fixed, owner-visible): a horse or dog in its pen BY DAY is switched back to Follow/Follow-mode on the next frame (`frame_pens::horse_pen_mode` / `dog_pen_mode`: `!attack && in_stable && Stay -> Follow`). So an owner's Stay order inside the stable is undone at once. The day pictures are taken at `--shot-frame=3` while the animal is still in its pen. Needs a decision (next round).
- Night: the horse stands in the stable yard during the probe at frame 900, a dark silhouette (the scene is very dark; `--give=flashlight:1` did not light it, the light is not equipped).

Fault 2 (no downed recruit, no prompt). Measured with a temporary print (removed): the flag downed the first recruit, then `on_morning` fired on the next frame (`camp.tick` morning, guild `last_refresh_day` was -1 at start) and the toast said "dev_team_1 is back on their feet". So the test recruit was never down.
- Also: with no hired recruit, the flag had nothing to down.
- FIX (`test_flags/tick.rs`): the flag waits until this day's morning ran (`guild.manager().last_refresh_day() == clock.day`), hires one recruit with `gear::apply_team(.., 1)` when there is none, downs the first living one, then moves the player 1.2 m west of it, facing it (`stand_beside`, data-free test spot, numbered in the file).
- Prompt CHECKED IN CODE: `frame_world/recruit_revive_prompt.rs` uses `companions.json recruitReviveReachM` 2.5 and the downed figure within reach, not blocked by other prompts. CHECKED IN PICTURE: "Hold E: revive Mark Vance" beside the downed recruit.
- Hold for `reviveSeconds`: only the pure timer is tested (`revive_wiring_hold_completes_after_revive_seconds`, existing). A test through the full frame function was NOT written (it needs the whole ActorsState/PlaySide). Live E hold: NOT SEEN.

Fault 3 (picture of a recruit reviving a downed player): NOT SEEN (not done).

Pictures (all `--save-dir=/tmp/r59-09-saves`, built `cargo build --profile play`; look at each):
- `/tmp/r59-09-pics/before_stable_day.png`: BEFORE fix, horse not visible (behind camera). Evidence for fault 1.
- `/tmp/r59-09-pics/fix1_stable_day_f3.png`: horse brown, standing in the stable yard in front of the stable, clearly visible. Day.
- `/tmp/r59-09-pics/fix1_kennel_day_f3.png`: dog small, standing in the blue kennel cage, centre of the view. Visible, small.
- `/tmp/r59-09-pics/fix1_stable_night.png`: night attack (probe, frame 900): horse in the stable yard, dark silhouette, HUD "Horse: Pen (Stay)".
- `/tmp/r59-09-pics/fix1_stable_night_light.png`: same, flashlight not lit (no change).
- `/tmp/r59-09-pics/before_revive_team1.png`: BEFORE fix 2: recruit "Mark Vance" standing again, toast "back on their feet", no prompt.
- `/tmp/r59-09-pics/fix2_revive_prompt.png`: "Hold E: revive Mark Vance" beside the downed recruit, card "Down until morning". Visible.
- `/tmp/r59-09-pics/fix1_kennel_night.png`: night attack (probe, frame 900), dog small and dark in the kennel cage centre, HUD "Pen 54/80 HP". Dim; a camp NPC stands in front of the kennel. Visible but hard to read.

Pen runs (final code, `--seconds=170`):
- `pen run: animal=horse t=150.0 inside=true bitten_inside=false hp=40->100` / `pen run: PASS` (+ `camp night: ... PASS`). Note t=150 this time (earlier R59-08 run ended at t=27.9 with hp 40->86); the run waits for the full heal. Still under 170 s.
- `pen run: animal=dog t=28.7 inside=true bitten_inside=false hp=40->80` / `pen run: PASS`.

Tests: gate full run 2670 passed, clippy 0 warnings. New: `pen_picture_spot_only_for_the_matching_pen_pose`, `pen_picture_spot_none_during_a_pen_run` (in `test_flags/pen_setup.rs`).

Scope exception (gate FAIL on scope only): the Files line named `rotland/src/app/pen_setup.rs`, which does not exist; the real file is `rotland/src/app/test_flags/pen_setup.rs`. The gate reads the Files line as committed on main, so this path stays flagged until the lead accepts it. The lead must accept `rotland/src/app/test_flags/pen_setup.rs` (I changed the Files line in this task file to that path).

Not touched: no sounds, no real save folders, no `assets/models.pack` committed (copied into the worktree, ignored by git), no `frame_pens.rs` change left (the diagnostic print was removed).

## Gate report
- date: 2026-12-04
- base: main
- files changed (3): rotland/src/app/test_flags/pen_setup.rs, rotland/src/app/test_flags/tick.rs, tasks/R59-09-fix-pass.md
- tests passed: 2670
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
