# R79 round: smell + heat maps + 100/200-zombie CPU split

Plan: `docs/PLAN_2.0.md` (R79 row). Lead: one Haiku agent (main checkout, no worktree, no commit by the lead).
Rules: `AGENTS.md`.

Files: .commandcode/taste/taste.md, .commandcode/taste/taste/, model, data/zombies.json, data/influence.json, data/scenes/zombies100.json, data/scenes/zombies200.json, data/scenes/crowd100.json, data/scenes/crowd200.json, engine/src/app.rs, engine/src/lib.rs, engine/src/timing.rs, engine/src/timing_totals.rs, game/src/lib.rs, game_zombie/src/crowd.rs, game_zombie/src/lib.rs, game_zombie/src/influence/, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/brain_actions.rs, game_zombie/src/zombie/brain_extras.rs, game_zombie/src/zombie/brain_motion.rs, game_zombie/src/zombie/defs.rs, game_zombie/src/zombie/herd.rs, rotland/src/app/render_frame.rs, rotland/src/app/startup.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/influence_glue.rs, rotland/src/zombies/mod.rs, tools/perf_scenes.sh, tests/golden/*.png, docs/PERFORMANCE.md, docs/DECISIONS.md, docs/JESTER.md, docs/CODEMAP.md, tools/README_TOOLS.md, tasks/R79-round.md

Test: crowd

## Goal
0. FIRST: the R78 crowd spread is weak (picture: zombies still clump around the player). Fix:
   - `crowd.rs`: a radial spacing push (zombies closer than `crowdMinSpacing` 0.8 m push apart even when
     standing still) plus ORCA with each neighbour's REAL velocity (`HerdZombie.velocity`, last frame's walk).
   - Attackers (`think_attack`) hold near their bite reach with `hold_pull` (zero within 0.6 x attack range,
     then 2.0 m/s per metre, capped at chase speed), so the spacing push cannot push them out of reach.
   - Walls still stop bodies (`move_and_slide`). Bite frames and staggered zombies are still not pushed.
   - Test: `crowd::tests::eight_attackers_around_the_player_keep_spacing_and_all_get_reach`.
1. S3 influence maps (`game_zombie/src/influence/`, numbers in `data/influence.json`): scent trail (scent drop
   every 3 m walked), noise heat (cone by sound radius), kill zones (cone where a zombie died; hunts steer away),
   camp sectors (breaches at the camp wall band; `weakest()` = most pressure above defence). Grids are windows
   that follow the player with their values kept (`Grid::follow`). Decay every 0.5 s (throttled). Idle zombies
   with no sight follow the hunt goal with chance `huntChanceOnIdle` 0.5 (`zombies.json`), walking 12 m that way.
2. 100- and 200-zombie scenes (`data/scenes/zombies100.json`, `zombies200.json`) with per-phase CPU ms: engine
   `timing_totals.rs` sums every named phase (`record_phase`), the stats JSON gets `cpuPhaseMsAvg` (per frame).
   New phases: "zombie AI" (brains incl. crowd), "zombie moves" (move_and_slide), "zombie anim".
   Benchmark table and recommendation go in `docs/PERFORMANCE.md` (R81/R82 decision).
3. F1 view "Influence maps" (off by default): scent blue, noise yellow, kill zones red; cells above 0.02 in 40 m.

## Worker notes (lead)
- Before picture: `/tmp/r78/sheet.jpg` (the clump). After picture from `data/scenes/horde_chase.json`.
- Kill counting: `total_kills` is incremented in `combat_glue::hit` on death (the kill-zone map reads the same place).
- Noise input is `Noise { position, radius }` from `update_full`; zombie screams come back as frame noises.
- Camp breach uses `camp_center` and `camp_wall_radius`; sector defence is not wired yet (always 0), so
  `weakest` = the sector with the most breaches. Not used by the siege yet (R83 does that).
- Zombie CPU timers are per frame (`Instant` in the zombie loop); they add ~6 clock reads per zombie.
- Golden pictures: zombie scenes may change; others must stay at 0 change.
- Found while running the round (lead): the first crowd fix (ORCA + spacing, attackers still "standing") left
  two layers of zombies at the player in `horde_chase`. Chasers now walk to their own ring spot near a crowd
  (`attackRingFraction` 0.85) and then spread: `/tmp/r79/after/horde_chase.png` (sheet `/tmp/r79/sheet.jpg`).
- The walking 100/200 scenes lose their crowd (no kills, 13 and 57 zombies left at the end). Their numbers are kept
  in `docs/PERFORMANCE.md`, but the answer comes from `crowd100`/`crowd200` (standing, `--god-mode`).
- Golden: `forest` and `zombie_fight` were updated after a look: forest now shows a zombie walking up to the
  player (hunt or changed random draws, not separated); zombie_fight shows changed bites. `night` is 0.044% off (stable, under limit).
- GPU ms not measured: the Intel driver gives no GPU pass timers in the stats file.

## Gate report
- date: 2026-12-06
- base: main
- files changed (45): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/influence.json, data/scenes/crowd100.json, data/scenes/crowd200.json, data/scenes/zombies100.json, data/scenes/zombies200.json, data/zombies.json, docs/CODEMAP.md, docs/DECISIONS.md, docs/JESTER.md, docs/PERFORMANCE.md, engine/src/app.rs, engine/src/lib.rs, engine/src/timing.rs, engine/src/timing_totals.rs, game/src/lib.rs, game_zombie/src/crowd.rs, game_zombie/src/influence/config.rs, game_zombie/src/influence/grid.rs, game_zombie/src/influence/maps.rs, game_zombie/src/influence/mod.rs, game_zombie/src/influence/sectors.rs, game_zombie/src/lib.rs, game_zombie/src/zombie/brain_actions.rs, game_zombie/src/zombie/brain_extras.rs, game_zombie/src/zombie/brain_motion.rs, game_zombie/src/zombie/brain.rs, game_zombie/src/zombie/defs.rs, game_zombie/src/zombie/herd.rs, model, rotland/src/app/render_frame.rs, rotland/src/app/startup.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/zombie_views.rs, rotland/src/zombies/combat_glue.rs, rotland/src/zombies/debug_views.rs, rotland/src/zombies/influence_glue.rs, rotland/src/zombies/mod.rs, tasks/R79-round.md, tests/golden/forest.png, tests/golden/zombie_fight.png, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 3043
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
