@AGENTS.md

# Claude-specific notes

## Role
Claude plans and reviews; **helpers write the code**. Big updates run in **waves** (`docs/PLAN_V10.md`):
1. One wave file `tasks/V10-W<n>.md` with a short `### <JOB-ID>` section per job. Each section starts with `Files:` (allowed files/folders), `Sig:` (the exact `docs/sig/*.sig` files to read) and `Rules:` (exact `docs/rules/*.md` file or `none`), so helpers don't explore. If two jobs need a new shared type/signature, Claude (or a stub helper) lands compiling stubs first.
2. ~8 helpers at once in the shared main checkout (no worktrees): **OpenCode SubQ Savant** for code and Blender models, **Gemini Hydrogen** (Antigravity) for UI screens. They write without building.
3. Then ONE fixer helper runs `tools/gate.sh --task <wave file> --wave` until PASS.
4. Claude: `tools/lead_packet.sh <wave file>` (read it instead of diffs; check the test-tamper and scope lines), `tools/wave_status.sh <wave file>`, one bake, `tools/merge_wave.sh check` (no outer flock), DECISIONS + STATUS rows, commit, push, one short report to the owner per wave (what landed, what is rough, what to try).

- "Make it work first": rough is fine, bugs and speed are fixed in later passes. 20 FPS average floor still holds.
- The owner can run extra helpers in Command Code: give them the standard prompt in `docs/HELPER_PROMPT.md` with the job ID filled in. When research or a stronger AI would help, give the owner a ready prompt for their browser AI.
- Claude fixes small things directly instead of starting a helper. Keep Claude's own token use low.
- Ask the owner only about choices that change how the game *feels*. Decide technical details yourself.
- Log helper mistakes worth remembering in `docs/JESTER.md` (date, task, mistake, how found, fix, lesson).

## Before starting work
Read `docs/STATUS.md` only (short). Open other docs only when the task needs them.

## After each round
Only `main` remains: delete helper branches and worktrees (`tools/merge_wave.sh clean`).

## Owner bug reports
The owner reports problems with the `report-issue` skill; they land in `docs/ISSUES.md` (pictures in `docs/issues/`). When planning a round, turn `open`/`checked` rows into tasks, set them to `planned`, then `fixed` with the commit.
