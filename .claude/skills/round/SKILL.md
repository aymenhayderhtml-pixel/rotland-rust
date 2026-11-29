---
name: round
description: Run one Rotland round end to end (plan -> paste-ready prompt with the code for Gemini Neon -> check and apply its answer -> checks -> play test -> merge -> STATUS -> push) and tell the owner which model + thinking level to use. Use when the owner says "start R<N>", "go R<N>", "write R<N>", "R<N> done", "N<k> done" or "done" (Neon's answer is pasted), "next round", "weekly review", or asks which model to use.
---

# Round skill (Rotland)

The owner is not a programmer: talk in short, simple English, no jargon. Read `docs/STATUS.md` first (only that).

## 1. Which model + thinking (tell the owner when they ask, and at the end of every round)

| Job | Model | Thinking |
|---|---|---|
| Weekly review, big plans, choices that change how the game feels | Opus | high |
| Leading a normal round (this skill) | Sonnet | medium |
| A hard bug the round lead could not fix in 2 tries | Opus | high |
| Helpers: reading code, writing task files, models, data, splits, pictures, checks | Haiku (Agent tool, `model: haiku`) | default |
| Quick question / tiny fix | Sonnet | low |

## 2. Normal rounds: Neon writes the code (owner's choice, since R50)
**Follow `docs/NEON_ROUND.md` step by step.** On "start R<N>", give the owner a paste-ready prompt with the code as soon as a job is ready, like the shop trial. On "N<k> done" (or "done" while a Neon answer is waiting), do its step 4. Never read the prompt, the answer or the game code. Neon also fixes small issues in the files it edits. Merge and push only after the owner's play test (step 6). End with the block at the end of section 2b.

## 2b. Rounds without Neon (only if the owner asks for one, or Neon is not available)

**Plan (only if `tasks/R<N>-*.md` don't exist yet)**
1. Take the round's row in `docs/PLAN_1.2.md` (or the owner's words) and decide the design defaults in 5-10 lines. Ask the owner ONLY about choices that change how the game feels.
2. One Haiku **scout** (foreground) reads the code and writes `tasks/R<N>-common.md`, 4-5 parallel task files `R<N>-01..` (one of them in wave 1 = the test flags/poses + map labels, so every helper can take pictures of its own work early), one wiring task, one docs+ALL-checks task, `tasks/R<N>-round.md`, and a `docs/DECISIONS.md` row. Tell it: copy the style of the last round's files, only checked facts, each file under ~120 lines, don't commit. Do NOT read the code yourself to write prompts.
3. Skim only what the scout flagged as risky; patch the task files if needed. Commit them AND `git push` (helper worktrees start from origin/main).

**Wave 1 (parallel, at most 4)**: one Haiku per independent task, `isolation: "worktree"`, `run_in_background: true`. Brief = short: "check `git log -1` shows <sha> or later; read AGENTS.md, tasks/LEAD.md subagent rules, R<N>-common.md, then do <task file> exactly; shared mod lines: add for the gate only, revert, list in Worker notes; while fixing use `tools/gate.sh --task <file> --quick`, then the full gate until GATE: PASS; commit only your files". Never tell helpers to set CARGO_TARGET_DIR (each checkout has its own target/, seeded by `tools/seed_target.sh`). Blender tasks: `flock /tmp/rotland-blender.lock`, must look at previews. Game runs: copy `assets/models.pack` into the worktree first, always `--save-dir=/tmp/<r>-saves`. Helpers' worktrees each have their own target/ (several GB); `merge_wave.sh clean` deletes them.

**Between waves**
- Models: `tools/pic_sheet.py /tmp/x.jpg <previews dir>` and look at ONE sheet. Plain boxes -> SendMessage the same helper with exact rework notes.
- Merge: `tools/merge_wave.sh merge R<N> <branches>`, add the shared lines from Worker notes, `tools/merge_wave.sh check`, commit, push, `tools/merge_wave.sh clean <branches>`. If models changed: `flock /tmp/rotland-heavy.lock cargo run --release -p baker` (models.pack is not in git).

**Wave 2**: wiring helper. **Wave 3**: docs + ALL round checks helper (flags already exist from wave 1) (pictures, stats numbers, FPS average). Then `tools/pic_sheet.py` on its pictures; anything wrong -> one Haiku fix-pass helper with a numbered list.

**Finish**
1. `tools/merge_wave.sh check` (tests + clippy 0), `cargo build --profile play` (the owner plays `target/play/rotland`).
2. FPS: the helpers' numbers (taken while T3 runs) are a rough guide only: average >= 20 = fine. The REAL check is the owner's: read the last row of `docs/OWNER_FPS.md` if it is new (commit it), and give the owner the command for this round (step 4).
3. Add the round row to `docs/STATUS.md` (keep it under ~80 lines) and set "Next". Commit, push. Only `main` remains (no worktrees/branches).
4. Tell the owner, short: what they get, the checks, anything left. END with exactly this block:

```
FPS check: close everything else, then paste in a terminal:
  cd ~/Documents/rotland-rust && tools/owner_fps.sh
R<N> done. Start a NEW session now.
Next: R<N+1> <name> -> model <Sonnet|Opus>, thinking <low|medium|high>. Say "start R<N+1>".
```

**Bugs**: first a failing test or a measured number that shows the bug, then the fix, then a NEW picture that shows it gone. Never tell the owner a cause before that. Anything visible and solid: build its collider from the same list as its model, and test every piece (R48 lesson).

## 3. Saving tokens (always)
- Report to the owner once per wave, not once per helper. While helpers run, say nothing unless asked.
- Never look at single screenshots: make one sheet with `tools/pic_sheet.py`.
- Pipe build/test output through `grep`/`tail`; never print full logs.
- Helpers read code; you read only Worker notes, diffs stats (`git diff --stat`), and sheets.

## 4. Weekly review (Opus, owner leads)
Stop rounds, analyse, change rules/skills, make big decisions. Start by reading the newest week in `docs/WEEKLY_REVIEW.md` and its "To check next week" list; end by adding a new week at the top (same categories). Checklist:
- The owner plays ~10 minutes and reports problems with the `report-issue` skill; those go first in the next round.
- The owner runs `tools/owner_fps.sh`; read `docs/OWNER_FPS.md`.
- Move `docs/STATUS.md` round rows older than the last 3 rounds to `docs/archive/STATUS_HISTORY.md` (STATUS stays under ~80 lines).
- One Haiku helper: refresh `docs/CODEMAP.md`, list files over ~400 lines and dead code (unused pub items, unused data keys). It only reports; Claude decides. Long files go into a cheap Haiku split job between rounds.
- Big rounds: split them so each Haiku task stays small (e.g. R46 -> R46a stations, R46b tunnels).

## 5. Safety (every helper brief)
Never `pkill -f`. Never write to real save folders. Heavy commands under `flock /tmp/rotland-heavy.lock`. Never add sounds. Never `git add -A` / `commit -a`. Detail first (no plain boxes, never strip the city for FPS).
