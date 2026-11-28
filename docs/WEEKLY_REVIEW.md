# Weekly review log

Every week (when the Claude limit resets) the owner stops rounds and reviews how we work.
Start each review by reading the newest week here, check its "To check next week" list,
then add a new week at the top. Same categories every week, so changes are easy to compare.

---

## Week 1 — 2026-11-28 (after R45)

### Models and tokens
- **Changed:** only the Claude Pro limit is left (Hydrogen, DeepSeek, Neon and Gemini Flash are no longer used).
  - Sonnet (medium thinking) leads rounds.
  - Opus (high thinking) handles weekly reviews, big plans and hard bugs.
  - Haiku helpers do all reading and coding.
- **Changed:** Haiku scouts read the code and write the task files; the lead only writes short briefs and reviews.
- **Changed:** one report per wave, not per helper; pictures are checked as one sheet (`tools/pic_sheet.py`).
- **Decided:** Caveman (output compression) not used. It saved ~3% vs "answer short", added ~1,200 tokens per message and broke the plain-English rule.
- **Decided:** squeezing code into fewer lines does not save tokens; reading less code does (small files, CODEMAP, exact pointers).

### Workflow
- **Changed:** the `round` skill (`.claude/skills/round/SKILL.md`) runs a whole round. It ends with "Start a NEW session" plus the next model and thinking level. One session per round.
- **Changed:** test flags/poses go in wave 1, so every helper can take pictures of its own work early. R44 and R45 each needed an extra fix pass without this.
- **Changed:** `tools/merge_wave.sh merge|check|clean` merges helper branches, tests them and cleans up.
- **Changed:** `tasks/LEAD.md`, `CLAUDE.md` and `AGENTS.md` were rewritten for Haiku helpers and trimmed.
- **Changed:** big rounds are split: R46 became R46a (stations) and R46b (tunnels).

### Builds and tests
- **Found:** the gate wiped all 17 of our crates before every helper build (shared target dir mix-up), so every check took 2+ minutes.
- **Changed:** every worktree has its own `target/`, seeded with main's third-party crates as hard links (`tools/seed_target.sh`). First build ~2 min, then **~7 s per edit**.
- **Tried, dropped:** sccache: 0 cache hits across worktrees (path-based keys); a fresh build took 15 min.
- **Changed:** `tools/gate.sh --quick` (clippy + the task's tests) while fixing; the full gate once before committing.
- **Found:** test count (1631) is not the cost: 6 tests that each built the whole city took 39 of the 40 s.
- **Changed:** shared city fixtures: world tests went from 43 s to 10 s.
- **Lesson:** never put worktrees or build folders in `/tmp`. It is small and RAM-backed, and it filled up.

### FPS
- **Changed:** helper FPS numbers are only a rough guide; only the average counts, the 1% low is ignored.
- **Changed:** the owner runs `tools/owner_fps.sh` with everything closed (3 runs, average, logged in `docs/OWNER_FPS.md`).
- **Measured:** owner check after R45 gave a city average of **63.2 FPS** (60.5 / 61.3 / 67.7). With T3 running, helpers saw 47-68.

### Game quality
- **Changed:** the owner plays ~10 minutes each week and reports problems with the `report-issue` skill; those go first in the next round.
- **Changed:** R46a adds a test that an old save still loads (R43-R45 added the radio, safe house and horde to saves).

### Code health
- **Changed:** `docs/STATUS.md` keeps only the last 3 round rows (older ones go to `docs/archive/STATUS_HISTORY.md`): 77 down to 57 lines.
- **Open:** long files: camp.rs 717, frame_world / frame_ui / render_frame ~650, climb.rs 521. A cheap Haiku split job.
- **Changed:** each weekly review, a Haiku helper refreshes CODEMAP and lists long files and dead code (report only).

### To check next week
- [ ] Did helper builds really take ~7 s per edit in R46a/R46b? (look at how long the rounds took)
- [ ] Were fix passes still needed with test flags in wave 1?
- [ ] How much of the weekly limit did one Sonnet-led round use? (owner: check the usage page)
- [ ] Owner FPS after R46b vs 63.2.
- [ ] Old-save test added and passing?
- [ ] Long files split?
- [ ] Owner's 10-minute play: what problems came up?
