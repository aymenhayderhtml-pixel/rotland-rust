# Weekly review log

Every week (when the Claude limit resets) the owner stops rounds and reviews how we work.
Start each review by reading the newest week here, check its "To check next week" list,
then add a new week at the top. Same categories every week, so changes are easy to compare.

---

## Week 4 — 2026-12-05 (R61 finishing, R62-R69 removed, new big update planned)

Owner led; Claude (Opus) discussed; Haiku helpers read and wrote.

### Models and tokens
- **Owner:** Haiku helpers do all reading and writing, also in weekly reviews.
- **Decided (Claude):** Opus discussed the plan with the owner; no change to who does what for rounds.

### Workflow
- **Decided (owner):** R61 finishes as planned; R62-R69 removed. Next is one new big update with everything in `docs/LOCKED_AFTER_R61.md`: graphics (HDR, glow, colour style, FXAA, FSR 1 upscale, small lights, instancing), free code (wgpu-profiler, tracy, dodgy_2d, VAT, rerecast + landmass, CC0 models), extra features (picture checks, save backups, wind, fire/sparks/smoke, wetness, stars, ragdolls, wounds, furnished houses), dev tools (scene files replacing test flags, bug snapshot, crash catcher, code map, model sheets, free-fly camera, hot reload, day simulator, shader check, speed benchmark, picture diff, data link check, debug views) and smart systems S1-S18.
- **Found:** two outside AI reviews were used; all links and licences were checked by Haiku helpers (several search results were wrong and were dropped).

### Game quality
- **Decided (owner):** mixing free outside models with Rotland's own models is fine; owner is open to a new colour look picked from pictures; no switch to Bevy, only copy small pieces of maths.

### Code health
- **Rule:** only MIT, Apache 2.0, BSD, zlib, Unlicense, CC0 code; keep a credits file.
- **Done 2026-12-05 (after R61 merged):** `docs/STATUS.md` Next, `docs/PLAN_1.3.md` R62-R69 marked removed, `docs/DECISIONS.md` row; round split in `docs/PLAN_2.0.md`.

### Open
- None: plan OK'd, gore medium, horde about 100, colour look AgX rule (2026-12-05).

### To check next week
- [x] Wound gore level chosen by the owner? Medium (owner: "you choose").
- [x] Final phase order and round split agreed (next Opus session)? Plan written, waiting for owner OK.
- [x] After R61 merges: STATUS Next, PLAN_1.3 (R62-R69 removed) and DECISIONS row done?

---

## Week 3 — 2026-12-03 (R49-R54, after v1.2)

### Models and tokens
- **Owner:** "plenty left" of the weekly limit per round; no change to who does what.
- **Tried:** Neon (browser, no repo access) as an outside game designer. Claude wrote the game description and a strict prompt; the owner pasted it in and brought the answer back. Two passes gave a strong plan (`docs/PLAN_1.3.md`).
- **Found:** Claude's first description left out half the game (bounties, guild, camp upgrades, build mode, hordes, weather...), so Neon's first pass planned things that already exist (JESTER 2026-12-03). The second pass used an 18-feature Haiku audit.

### Workflow
- **Found (git times, task files to the end):** R50 about 11 h (3 fix passes), R51 about 4 h 20 min, R52 over a day (hours of 20-minute runs into a river), R53 about 2 h (1 fix pass), R54 about 50 min (no fix pass).
- **Changed:** no scripted run over ~3 minutes; the owner tests by playing (memory rule since R52).
- **Changed:** the gate now accepts `(new)`/`(NEW)` after a path on the `Files:` line. Scouts added it in R53 and R54 and 4 tasks failed the gate (`tools/gate_checks.py` `clean_item`).
- **Checked (bug rule from Week 2):** no wrong cause reached the owner this week. Helpers still guessed causes in notes (R51 gallop, legs); the lead caught them, and each guess cost a fix pass.

### Builds and tests
- **Tests:** 1768 -> 2414.
- **Not measured:** helper build time per edit in a worktree.

### FPS
- **Measured (owner):** R50 61.5, R53 52.9 (Week 2: 57.3). About 9 FPS lost with boats and horses; still more than 2.5x the 20 floor. R54 (graphics setting) not measured.

### Game quality
- **Owner's play:** v1.2 "all good"; the horse is good.
- **Audit (2026-12-03, code only):** WIRED: guild, siege of built parts, night horde to the camp gate, weather and cold, rescue and teammates, radio mast and safe house, fog-of-war map. PARTLY: bounties (deliver can't finish), camp upgrades (mostly text, walls never damaged), thirst (no dirty water), hit feel (no hit pause, flash, blood or melee shake), vehicle storage (car trunk only), map pins (no death spot or parked car), POI cars, magazine restore, dog go-home. MISSING: long goal or ending, difficulty at New Game, changing prices.
- **Decided (owner):** v1.3 = "Make it all count + Signal Fire", one big version (~15 rounds): camp nights with sieges every 5th night, a long goal with an ending, harsher biomes. See `docs/DECISIONS.md` 2026-12-03.

### Code health
- **Changed:** `docs/PARITY_OPEN.md`: removed graphics presets (done R54) and the guild row (the guild exists); difficulty screen and dog go-home stay (R55, R69).
- **Changed:** CODEMAP refreshed (boats, horses, graphics presets, animator split; 108 data files).
- **Open:** 40 game-code files over 400 lines (Week 2: 36). Longest: `engine/src/app.rs` 637, `engine/src/render/water.rs` 629, `metro_flags.rs` 583, `humanoid/src/motion.rs` 577, `foot_ik.rs` 547. Split each when a round works in it. 26 Blender scripts over 400 lines (left alone).
- **Decided (Claude):** keep the ~120 functions used only by tests. Several are v1.3 hooks waiting to be called: `refill_can` (watering can), `pay_recruit_wages`, `scale_incoming` (difficulty, R69), `on_attack_landed` (biome zombies, R64), `available_items` (guild shop). Unused loot tables `pharmacy`, `warehouse`, `ruin`: check in R56.

### To check next week
- [ ] Owner FPS for v1.2/R55 (graphics High) vs 52.9; a siege scene (R58) >= 20 average.
- [ ] Did hit feel (R55) make fights better? Owner's play.
- [ ] Old save still loads after each v1.3 round (bounties, guild, rescue data kept).
- [ ] Helper build time per edit in a worktree (still not timed).
- [ ] Is there a test that subway tunnel walls are solid where drawn? (still not checked)
- [ ] Neon as a designer: use it again for the Signal Fire details (R67) with an audited description?

---

## Week 2 — 2026-11-29 (R48, after v1.1)

Held one day after Week 1, because v1.1 was finished.

### Models and tokens
- **Owner:** all good, no changes to who does what.
- **Not measured:** how much of the weekly limit a round uses. The owner did not report a problem with it.

### Workflow
- **Found:** fix passes were still needed in R46a, R46b and R47, even with test flags in wave 1. Most were about wrong test spots.
- **Found (git times, task files to the end):** R46a about 1 h 25 min, R46b about 1 h 15 min, R47 about 1 h 20 min.
- **Changed:** new bug rule in the `round` skill: failing test or measured number first, then the fix, then a new picture. No cause is reported before that. (Wrong causes were given in both R47 and R48, see `docs/JESTER.md`.)
- **Changed:** solid parts are built from the same list as the visible parts, and tests check every piece.

### Builds and tests
- **Measured:** a dev build after a small edit took about 10 s in the main checkout; play builds took 14-44 s. Helper worktree builds were not measured (no helper changed code this round).
- **Tests:** 1761 -> 1768.

### FPS
- **Measured:** owner check after R46b 63.7 (Week 1: 63.2), after R47 57.3. All far above 20; the cause of the drop was not looked into.

### Game quality
- **Owner's play:** no problems, "All good".
- **Fixed:** camera in walls on your right (whole game), subway walls, crates, benches and zombies stuck in walls (see STATUS R48).
- **Decided (owner):** v1.2 = boats + horse, 6 rounds: `docs/PLAN_1.2.md`.

### Code health
- **Changed:** CODEMAP refreshed; 11 finished rows removed from `docs/PARITY_OPEN.md`; unused `hit_with_height` removed; STATUS trimmed, old rows moved to the archive.
- **Checked:** the old-save test exists (R46a, `save/tests/fixtures/pre_r46a_save.json`) and passes in the full run. R47 split the four long files listed in Week 1; `climb.rs` (524) is still long.
- **Open:** 36 game-code files over 400 lines. Worst: `animator.rs` 1038, `engine/src/app.rs` 633, `water.rs` 629, `metro_flags.rs` 583. Split each one when a round needs to work in it (R49: `water.rs`, R52-R53: `animator.rs`), the rest in R54.
- **Open:** `data/graphics_presets.json` is never read, so the graphics setting does nothing (R54). 24 more functions are used only by tests (kept for now). GitHub issues were only read, none closed.

### To check next week
- [ ] Did the new bug rule stop wrong causes and cut fix passes?
- [ ] Owner FPS after the next rounds vs 57.3.
- [ ] How much of the weekly limit did one Sonnet-led round use? (owner: check the usage page)
- [ ] Helper build time per edit in a worktree (time one).
- [ ] Are the subway tunnel walls solid where you see them? (same test as the stations)
- [ ] Owner's 10-minute play: boats, and the subway near walls.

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
