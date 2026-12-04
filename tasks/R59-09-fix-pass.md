# R59-09: fix pass (lead)

Read first: `tasks/R59-common.md`, Worker notes of `tasks/R59-06-docs-checks.md` and `R59-08-pen-finish.md`.

Test: _

Files: rotland/src/app/frame_pens.rs, rotland/src/app/frame_pens_tests.rs, rotland/src/app/pen_setup.rs, rotland/src/app/test_flags/squad_flags.rs, rotland/src/app/test_flags/squad_flags_tests.rs, rotland/src/app/test_flags/camp_pen_pose.rs, rotland/src/app/test_flags/tick.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_recruit_revive.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/recruit_revive_prompt.rs, tasks/R59-09-fix-pass.md
(Touch another file only if the measured cause is there; say which and why in Worker notes.)

## Faults (for each: first a failing test or a printed measured number that shows the cause, then the fix, then a NEW picture that shows it gone; LOOK at the picture)
1. The horse and the dog are NOT VISIBLE in any pen picture (day, night, kennel view), although the HUD says "Pen" and the pen run says inside=true. Print each animal's position, ground height, pen centre and whether it is in the draw list on the shot frame. Candidates (unproven): not added to the renderer's list when created by the test flags; wrong height (under ground / inside the building or roof); hidden inside the stable walls; view distance/sync. If this can also happen to the owner's real horse or dog (not only test flags), fix the real path. Pictures: horse and dog clearly visible standing in their pens by day, and during a night attack. If they are only hidden under a roof, move the stand point into the open yard (data).
2. `--camp-pose=inside --downed-recruit` shows no downed recruit and no "Hold E: revive" prompt. Check whether the test session has any hired recruit at all; if not, the flag must hire one next to the player (flag only), then down it. Also confirm from code AND picture that the real prompt works within `recruitReviveReachM`, and add a scripted/pure test that holding E for `reviveSeconds` through the real frame function revives it.
3. Picture of a downed player being revived by a recruit if a flag makes it easy; else say NOT SEEN.

Then the full gate (`tools/gate.sh --task tasks/R59-09-fix-pass.md`) until GATE: PASS, and re-run both pen runs (commands in R59-06 step 4).

## Do not
No sounds, never real save folders, never `pkill -f`, do not commit `assets/models.pack`.

## Worker notes
(cause with numbers, fix, picture paths, pen run lines, NOT SEEN)
