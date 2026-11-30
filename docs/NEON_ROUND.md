# Neon rounds: how to run one

**STOPPED by the owner on 2026-11-30. Do not follow this file.** Rounds use Haiku helpers again (`round` skill). Kept for reference only.

Owner's choice (2026-11-29): **Neon writes the game code, Claude runs the round.** The owner pastes a prompt into Gemini Neon (Google AI Studio) and pastes its answer into a file. This saves Claude's tokens, so:
- **Claude never reads the prompt, the answer or the game code.** Run the tools and read only their short output, Neon's notes (`tasks/<job>-neon-notes.md`), the saved-data changes `apply.py` prints, and one picture sheet.
- Haiku helpers (Agent tool, `model: haiku`) find the right files, make models, take pictures and fix small errors.
- The owner pastes; never ask them to edit code. Use short, simple English.

## 1. Start ("start R<N>")
1. Read `docs/STATUS.md`, this file and `tasks/R<N>-round.md` if it exists.
2. The round has one worktree, `~/Documents/rotland-r<N>`, on branch `r<N>`. If it does not exist: `git worktree add -b r<N> ../rotland-r<N> main`, copy `assets/models.pack` into it, then run `tools/seed_target.sh` inside it. Run **every** command below inside the worktree. `main` stays untouched until the owner has played it.
3. If `tasks/R<N>-N1.md` is ready, do step 3 now. Otherwise plan the jobs first (step 2).
4. In the same message, ask the owner only the questions that change how the game feels. While they paste, prepare the next job.

## 2. Make a job file (`tasks/R<N>-N<k>.md`)
One job = one complete feature that works and can be tested on its own (about 10-25 files to edit, up to 250,000 tokens). Most rounds need 1-3 jobs. Order them so that each one builds on the last.
1. Decide the design in 5-15 lines: what the player sees, the rules, the numbers (or where Neon should choose and explain them), what is saved, the tests, and the `--flag=` for pictures.
2. One Haiku scout (foreground) reads the code and writes the job file. Tell it to copy the style of `tasks/R50-N1.md`, use only checked facts, name the functions and types Neon must use or connect to, and not commit.
   - `## Files` (`- path` lines): **every** file Neon must change: rules, wiring, screens, saves, test flags, the `mod` lines (`lib.rs`, `mod.rs`, `game/tests/all/main.rs`) and the `data/*.json` files. `.rs`, `.json` and `.wgsl` only. If one is missing, Neon has to leave that piece out.
   - `## New`: folders where Neon may add files (always include `game/tests/all/` when it needs tests).
   - `## Context`: files to read only, such as the closest similar feature and its tests. Signatures of other code are added automatically, also for names the brief mentions.
   - Everything else is the brief. The general rules, "fix small issues" and the answer format come from `tools/neon_round/prompt.md`; do not repeat them.
3. Models are never Neon's job. A Haiku helper makes them with the `blender-art` skill, in the round's worktree (only `tools/blender/` and `assets/models/`, commits only its own files). Decide the model names, sizes and seat points before you pack, and put them in the brief. Check the models on one sheet, then bake them in the worktree: `flock /tmp/rotland-heavy.lock cargo run --release -p baker`.
4. Skim the job file (not the code) and commit it on the round's branch.

## 3. Give the owner the prompt
Pack **after** the last job is committed, because an answer is refused if one of its files changed after packing. While Neon works, do not change that job's files.

    python3 -I tools/neon_round/pack.py R<N>-N<k>

If it prints a WARNING or STOP, fix that first. Then send the owner this (with real clickable paths):
1. Open the prompt file, copy **everything**, and paste it into a **new** Neon chat. Set Output length as high as it goes.
2. Use Neon's **copy button** (never select the text by hand) and paste the answer into the answer file.
3. The last line should be `=== PART 1 OF n DONE ===`. If there are more parts, type `next` in the same chat and paste each part **below** the one before. If it stopped before that line, tell me.
4. Save the file and say **"N<k> done"**.

## 4. Use the answer ("N<k> done", or just "done")
1. `python3 -I tools/neon_round/apply.py <job>`
   - **REJECTED:** nothing changed. The tool wrote `neon/out/<job>-fix.md`. Ask the owner to paste it into the **same** Neon chat, empty the answer file, paste the new answer there (all parts), and say "done" again. If only part 1 of 2 is there, just ask for the next part.
   - **Saved data changed:** read only the printed change. Old saves must still load: every new field needs a default and nothing may be renamed, removed or retyped. If that is true, add `--allow-save-change`. If not, put your reason in a text file and run `apply.py <job> --fix-from <file>`. Never allow it without reading it.
   - **CHECK THIS:** numbers or texts that are gone must fit the job. Ask about anything that does not.
2. Add `--write`, then run `tools/gate.sh --base HEAD > /tmp/<job>-gate.log 2>&1; tail -15 /tmp/<job>-gate.log`.
3. If the gate fails:
   - **Small** (about 10 errors or fewer, with a clear cause): one Haiku helper fixes them. It reads only the code around the errors, never weakens or removes a test, and repeats the gate until it passes.
   - **Bigger:** `apply.py <job> --undo`, then `apply.py <job> --fix-from /tmp/<job>-gate.log`, and have the owner paste the fix message like for REJECTED. (`--undo` refuses if anything changed after `--write`.) After 2 tries, use a Haiku helper or split the job.
4. Read `tasks/<job>-neon-notes.md`:
   - **NOTES:** if Neon could not see something, a Haiku helper adds that small piece, or it goes in the next job. Add a row to `docs/DECISIONS.md` for new numbers.
   - **FIXES:** for each fix that changes what the game does, one Haiku helper turns only that fix off, sees its test fail, and puts it back (the files must end up the same as before). A fix whose test still passes is not proven: the helper writes a test that does fail, or tell the owner it is not proven.
   - **IMPROVEMENTS:** these are not checked. Tell the owner the best ones in simple words. Never say something is a bug until it is proven (a failing test or a picture).
5. When the gate passes, commit only this job's files and its notes. Then go to the next job (step 2 or 3).

## 5. Check and play (after the last job)
1. One Haiku helper takes the pictures, checks the feature with its test flags, and measures the average FPS of the changed scene (at least 20). Game runs always use `--save-dir=<scratch folder>`. Look at **one** sheet (`tools/pic_sheet.py`). To compare shop screens, use `tools/neon_round/pics_shops.sh before|after` (the clock, FPS, people, minimap dots and guild scroll bar may differ).
2. Load a **copy** of the owner's save (`--save-dir=<copy> --load=1 --shot=...`). It must load with no warning.
3. `flock /tmp/rotland-heavy.lock cargo build --profile play`, then give the owner this command, plus 3-6 things to try. It plays on a copy of their save, so nothing they do there is kept:

       cd ~/Documents/rotland-r<N> && tools/play_test.sh

4. Problems go in a small new job or to a Haiku fix helper. Then repeat these checks.

## 6. Finish (only after the owner says it is good)
1. In the main folder (`~/Documents/rotland-rust`): `git merge --no-ff r<N>`, bake again if models changed, then `tools/merge_wave.sh check` and `cargo build --profile play`.
2. Update `docs/STATUS.md`, log mistakes worth remembering in `docs/JESTER.md`, commit and push. Then run `tools/merge_wave.sh clean r<N>` (this also deletes the worktree and its prompts and answers), so only `main` remains.
3. End with the FPS and "Next" block from the `round` skill.
