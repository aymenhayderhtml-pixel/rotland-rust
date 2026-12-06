# R83 round: horde tactics + learning

Plan: `docs/PLAN_2.0.md` (R83 row). Lead: one worker agent (main checkout, no worktree, no commit).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, data/horde_tactics.json, data/scenes/siege_tactics.json, docs/CODEMAP.md, docs/DECISIONS.md, docs/PERFORMANCE.md, game/src/lib.rs, game/tests/all/horde_tactics_tests.rs, game/tests/all/main.rs, game_camp/src/camp_nights/learning.rs, game_camp/src/camp_nights/mod.rs, game_camp/src/camp_nights/runtime.rs, game_camp/src/camp_nights/state.rs, game_zombie/src/horde_tactics/, game_zombie/src/influence/maps.rs, game_zombie/src/influence/sectors.rs, game_zombie/src/lib.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/brain_actions.rs, game_zombie/src/zombie/brain_extras.rs, game_zombie/src/zombie/brain_helpers.rs, rotland/src/app/frame_camp_nights.rs, rotland/src/app/frame_sim_actors.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/render_frame.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/siege_horde.rs, rotland/src/camp_night_view.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/play/spawn.rs, rotland/src/scene/setup.rs, rotland/src/shooting/targets.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/influence_glue.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/specials.rs, rotland/src/zombies/step.rs, tasks/R83-round.md, tools/README_TOOLS.md

Test: horde_tactics

## Goal
1. S15 tactics by zombie kind (`data/horde_tactics.json`, `game_zombie/src/horde_tactics/`):
   - Runners flank (`flankShare`) around outer corner waypoints to an adjacent wall/gap.
   - Brutes target the weakest camp wall sector using real R79 `CampSectors` defence inputs (wall health, camp guards/towers, companion guards, and base parts).
   - Crawlers stay low (`hitboxHeightM`, `hitboxRadiusM`, `headRadiusM`, `guardMissBonus`) and keep moving on siege approaches instead of freezing in `Lurk`.
   - Blocked zombies pile up at camp walls (`minCountToStack`, `maxActiveClimbers`, `maxClimbersPerSpot`, `maxClimbOversPerSiege`) and top climbers cross over; killing support collapses the pile.
2. S16 learning (`game_camp/src/camp_nights/learning.rs`):
   - `CampNightsSave.learning` (`SiegeMemory`, serde defaults) remembers siege hits and undefended sides, biases the next siege's focus side (capped below 100%), and displays a data-driven pre-siege hint (`"They are coming from the east gate"`).
3. F1 debug view (`--f1-view=tactics`, off by default) showing target walls, flanking waypoints, weak-wall marker, and pile spots; scene `data/scenes/siege_tactics.json` + typed `setup.siege_focus` / `setup.siege_mode` + stats output (`siegeAttackersBySide`, `SIEGE SPLIT ...`).

## Worker notes
- **S15 tactics (`data/horde_tactics.json`, `game_zombie/src/horde_tactics/`)**:
  - Runners flank (`flankShare` 0.65) via outer corner waypoints to an adjacent wall/gap.
  - Brutes target the weakest wall sector (`CampSectors::weakest_or_least_defended`) using real defence inputs computed from wall health, camp guards/towers, companion guards, and player base parts.
  - Crawlers stay low (`hitboxHeightM` 0.42, `hitboxRadiusM` 0.25, `headRadiusM` 0.12, `guardMissBonus` 0.35), keep `AnimClip::Crawl`, and keep advancing during siege approaches.
  - Zombies pile up at intact walls (`minCountToStack` 4 within `clusterRadiusM` 2.8) and top climbers cross over with strict caps (`maxActiveClimbers` 4, `maxClimbersPerSpot` 2, `maxClimbOversPerSiege` 6, `spotCooldownSec` 3.0); killing base support collapses the pile, and climbers inside set `ignores_safe_zone(true)`.
- **S16 learning (`game_camp/src/camp_nights/learning.rs`, `state.rs`, `runtime.rs`)**:
  - `CampNightsSave.learning` (`SiegeMemory`, `#[serde(default)]`) tracks per-side siege hits and undefended scores, decays memory by `sideDecay` (0.65), picks the least-defended/hit side for the next siege (`focusShare` 0.55, capped at `maxFocusShare` 0.70 / 0.85), and shows the data-driven pre-siege hint (`"They are coming from the east gate"`).
- **Scene, F1 view, stats**:
  - `data/scenes/siege_tactics.json` (`setup.siege_focus = "east"`, `setup.siege_mode = "flank_and_pile"`).
  - F1 view toggle `--f1-view=tactics` (`DevPanelState.zombie_tactics`, off by default).
  - Stats output: `siegeAttackersBySide`, `siegeTargetsBySide`, `siegeClimbersActive`, `siegeClimbedOver`, `siegeFocusSide`, `siegePreHint`, and stdout `SIEGE SPLIT ...`.
- **Checks & artifacts**:
  - `tools/golden_check.sh` run twice: both `GOLDEN: PASS (6 pictures)`.
  - Old save (`slot1.json`) loaded cleanly in `/tmp/r83-old-save-test` (`ROTLAND DONE frames=30`, exit 0).
  - Benchmarks (`--set stress`, `--set crowds`, `siege100` 30s) all `>= 31.3` avg FPS (target >= 20 FPS); details in `docs/PERFORMANCE.md`.
  - Before/after renders & contact sheet inspected at `/tmp/r83/sheet.jpg` (`siege_tactics` F1 split: `SIEGE SPLIT focus=east pos=[N:1 E:26 S:8 W:7] targets=[N:9 E:25 S:9 W:5] climbers=2 climbed_over=2`).

## Gate report
- date: 2026-12-06
- base: main
- files changed (50): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/horde_tactics.json, data/scenes/siege_tactics.json, docs/CODEMAP.md, docs/DECISIONS.md, docs/PERFORMANCE.md, game_camp/src/camp_nights/learning.rs, game_camp/src/camp_nights/mod.rs, game_camp/src/camp_nights/runtime.rs, game_camp/src/camp_nights/state.rs, game/src/lib.rs, game/tests/all/horde_tactics_tests.rs, game/tests/all/main.rs, game_zombie/src/horde_tactics/config.rs, game_zombie/src/horde_tactics/mod.rs, game_zombie/src/horde_tactics/pile.rs, game_zombie/src/horde_tactics/tactics.rs, game_zombie/src/horde_tactics/tests.rs, game_zombie/src/influence/maps.rs, game_zombie/src/influence/sectors.rs, game_zombie/src/lib.rs, game_zombie/src/zombie/brain_actions.rs, game_zombie/src/zombie/brain_extras.rs, game_zombie/src/zombie/brain_helpers.rs, game_zombie/src/zombie/brain.rs, model, rotland/src/app/frame_camp_nights.rs, rotland/src/app/frame_sim_actors.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/render_frame.rs, rotland/src/app/stats.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/siege_horde.rs, rotland/src/camp_night_view.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/play/spawn.rs, rotland/src/scene/setup.rs, rotland/src/shooting/targets.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/influence_glue.rs, rotland/src/zombies/mod.rs, rotland/src/zombies/specials.rs, rotland/src/zombies/step.rs, tasks/R83-round.md, tools/README_TOOLS.md
- tests passed: 3072
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
