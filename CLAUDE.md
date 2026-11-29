@AGENTS.md

# Claude-specific notes

## Role
Claude runs each round with the `round` skill (`.claude/skills/round/SKILL.md`). Since R50, **Gemini Neon writes the game code** (the owner pastes; steps in `docs/NEON_ROUND.md`): plan, pack the prompt, check and apply the answer with the tools, review notes and pictures, let the owner play it, merge, run the final test/clippy/FPS pass, update `docs/STATUS.md`, commit, push. The skill also says which model and thinking level the owner should pick.

- **Helpers** are Haiku subagents (Agent tool, `model: haiku`). They read the code, write the Neon job files, make the models, take pictures and fix small errors (in rounds without Neon they also write the code). Claude writes only short briefs and reviews results.
- Ask the owner only about choices that change how the game *feels*. Decide technical details yourself.
- Log helper mistakes worth remembering in `docs/JESTER.md` (date, task, mistake, how found, fix, lesson).

## Before starting work
Read `docs/STATUS.md` only (short). Open other docs only when the task needs them.

## After each round
Only `main` remains: delete helper branches and worktrees (`tools/merge_wave.sh clean`).

## Owner bug reports
The owner reports problems with the `report-issue` skill; they land in `docs/ISSUES.md` (pictures in `docs/issues/`). When planning a round, turn `open`/`checked` rows into tasks, set them to `planned`, then `fixed` with the commit.
