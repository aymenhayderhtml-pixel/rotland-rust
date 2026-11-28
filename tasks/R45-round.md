# R45 round: New Halden wild park + stadium horde. Lead file for the gate

Files: world/*, game_zombie/*, game_camp/*, game_world/*, game/*, rotland/*, rotland_ui/*, data/*, tools/blender/*, tools/README_TOOLS.md, assets/models/*, assets/models.pack, docs/WORLD.md, game/tests/all/*, tasks/R45-*
Rules: `tasks/LEAD.md` + `tasks/R45-common.md` (what is true today, decisions, "Shared names": follow them EXACTLY).

## Phase 0 (lead)
- Bake the current models once in the worktree: `cargo run --release -p baker` (under the flock). `assets/models.pack` is not in git.
- FPS before (metro ONLY): `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r45/perf_before.txt`.
- Shots before (optional, hour 12): `--metro=core` -> `/tmp/r45/before_core.png`.

## Tasks (6)
| Task | What | Run |
|---|---|---|
| `R45-01-park-stadium-models.md` | Blender: 12 park and stadium models; `build_r45_models.py` ends "R45 BUILD OK" | 1st wave, at once |
| `R45-02-park-placement.md` | `world/src/metro/park.rs`, `data/park.json`, park loot tables `metro_park` and `metro_stadium` in `data/loot_tables.json`, tests | 1st wave, at once |
| `R45-03-stadium-placement.md` | `world/src/metro/stadium.rs`, `data/stadium.json` (stands, gates, pitch, relief camp, crates), tests | 1st wave, at once |
| `R45-04-horde-and-park-calm.md` | `game_zombie/src/stadium_horde.rs` (timetable, split counts, gates), `data/stadium_horde.json`, `park_calm` in `metro_spawn.rs` and `spawning.json`, tests | 1st wave, at once |
| `R45-05-wiring.md` | chunk contents, danger for park and stadium, the horde's real zombies (`stadium_horde_play.rs`), props rules, stats keys | 2nd wave, after 01-04 merged |
| `R45-06-flags-map-docs-checks.md` | flags `park`, `park_pond`, `stadium`, `stadium_in`, `stadium_night`; map labels "Park" and "Stadium"; docs; then the checks (run by the lead) | 3rd wave, after 05 merged |

Start 01-04 at once (4 subagents, the T3 limit). Each one writes its `mod` / `pub use` lines into Worker notes; the lead adds them to shared files (see `R45-common.md`, "Lines for the lead"). 05 and 06 use names from 02-04, so they start only after those are merged.

## After each merge (lead)
- Read each task's Worker notes. Check the premises in `R45-common.md` still hold (the park is 3x3 reserved blocks, the horde takes the hour not the day, `park_calm` is new).
- Run ONE `cargo build`, `cargo test`, `cargo clippy --all-targets` under the flock after the last wave, not after each task.
- `flock /tmp/rotland-heavy.lock` for every game run. Build the owner binary: `cargo build --profile play`.
- Stale build after merging helper worktrees: `touch` the changed file and rebuild (R43.5 lesson).

## Checks after the gate (`target/play/rotland`, `--save-dir=/tmp/r45-saves`, pictures to `/tmp/r45/`)
These are written in full in `R45-06-flags-map-docs-checks.md` (section "Checks after the gate"). Summary:
- **Pictures, one per flag:** `park`, `park_pond`, `stadium`, `stadium_in`, `stadium_night`, plus `--map` with the "Park" / "Stadium" labels. Look at every one.
- **Horde by day and night (stats):** hour 12 = 30 inside / 0 outside; hour 23 = 0 inside / 30 outside with real zombies near the player; hour 6 = returning (between). Zombies never above `hardCap` (60).
- **Park danger lower than the street (stats):** `metroDensity` in the park (`--metro=park`) is lower than on the avenue beside the stadium (`--metro=stadium`); `inPark` true / false.
- **FPS (metro only):** `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r45/perf_after.txt`. Pass = **average FPS at least 20**. The 1% low is for information only (do not report it as a pass or fail).
- **Tests:** `cargo test` passes; the count is more than R44's 1579.
- Nothing floats, sinks or z-fights; the ground stays green; the horde does not exceed the zombie cap.

## Owner questions (Claude defaults, owner may change: write them in the summary, do not ask mid-round)
- The park covers the whole reserved 3x3 area (about 192 m), not 2x2 as the brief said. A 2x2 park would change `metro.json` `reserved` and so the city layout.
- The horde is 30 members, leaves 20:00-22:00, walks back 05:00-07:00 (`stadium_horde.json`).
- The park is calm (0.4 x the zombie density, specials -0.05).

## Lead notes
- **R45-06 gate:** GATE: PASS (clippy PASS, test 1626 passed; R44 was 1579). Build: `cargo build --profile play` OK.
- **Pictures (`/tmp/r45/`), all looked at:**
  - `park.png` / `park2.png` (final, camera 28 deg / 24 m): dense trees, half-covered paths, the pond with reeds, a fallen log and bushes. A pine stands at the right edge. The fountain, bandstand and playground are not in this view (they sit away from the pond view). Ground green.
  - `park_pond.png`: pond with reeds, flat dark water, no floating props. Pass.
  - `stadium.png` (day, 25 m out from the north gate): gate, stands with flags, floodlights and avenue. Pass.
  - `stadium_in.png` (hour 12, on the pitch): pitch lines, relief camp (tents, bus, crates), idle zombies on the pitch. Pass.
  - `stadium_night.png` (hour 23, 12 m out from the north gate): zombies at the gate and on the avenue. Dark night. Pass.
  - `map.png` (`--map --metro=core`): "Stadium" label at top right, "Stairs", "Rooftop Camp", "Safe House" labels present. "Park" label is NOT visible at this zoom (it sits just above the map view; see Worker notes). OPEN: zoom out or pan to see it.
- **Horde stats (`--frames=120`):**
  - hour 12 (`stadium_in`): inside 30, outside 0, real 30, zombies 30.
  - hour 23 (`stadium_night`): inside 0, outside 30, real 30, zombies 30.
  - hour 6 (`--metro=core --hour=6`): inside 15, outside 15, real 0 (dawn: between).
  - Zombies never above 60 (max seen 30).
- **Park danger (stats):** `--metro=park --hour=12`: inPark true, metroDensity 1.04. `--metro=stadium --hour=12` (street beside the stadium): inPark false, metroDensity 3.20. Park is lower. Pass.
- **Outside zombies move:** two positions in one long run (see R45-06 Worker notes): moved 8 m and 3.5 m in about 25 s. Pass, but slow.
- **FPS (metro only, average):** `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland`: AVERAGE 67.9 FPS (pass, >= 20). 1% low 32.8 (info only). Before-round number not measured in this worker run.
- **Tests:** `cargo test` passes, 1626 (> 1579).
- **Claude must check:** (1) the Park label on the big map, (2) the roam is slow (members walk 3-8 m per 25 s; a faster roam needs a new brain state or longer walks), (3) park pictures show a pine at the right edge, (4) `spot_hour` returns Option (a small deviation), (5) the horde does not save (as briefed).

### Fix pass
- **1. Stadium trees (fixed):** biome scatter, tufts and bushes keep out of the stadium's outer oval plus a 10 m apron (`data/stadium.json` `apronM`; `stadium::in_stadium_clear`, used by `generator_contents.rs` `keep_scattered_prop` and `ground_detail.rs`). Unit test `clear_zone_covers_the_oval_the_apron_and_the_gate_plazas`. Pictures: `/tmp/r45fix/stadium_in.png` (pitch clear, no trees), `/tmp/r45fix/stadium.png` (pines now stand outside the wall, beside the gate plaza).
- **2. Park paths (fixed):** the slabs were turned across their walkway (that made the grid). Now each slab's long side runs along its line (`park_scatter.rs` `path_items`, yaw = path yaw + quarter turn), laid end to end (`pathSlabSpacingM` 2.0), with a small yaw turn, ~6% missing and ~8% pushed sideways (new keys in `data/park.json`). Walkways run from four edge entrances to the fountain, pond, cafe and bandstand. Tests: `walkways_start_at_the_park_edge_and_reach_the_features`, `path_slabs_run_along_their_walkway_not_across_it`, `some_path_slabs_are_missing_and_most_are_laid`. Pictures: `/tmp/r45fix/park.png`, `/tmp/r45fix/park_pond.png`.
- **3. Park label (fixed):** the park centre is off the default map frame (about 200 px above the top edge, at the 100% view). The label now rides on the frame edge in the park's direction (`draw_map.rs` `frame_point`, `LABEL_EDGE_PX` 16, new). Stadium uses the same rule. Picture: `/tmp/r45fix/map.png` shows "Park" at the top edge, next to "Stairs". Test `off_frame_label_rides_the_frame_edge_in_its_direction`.
- **Open for Claude:** in `park_pond.png` the south walkway into the pond is not in the frame (the camera stands on snow). The walkways are seen in `park.png` (right side).
- **Gate:** `tools/gate.sh --task tasks/R45-round.md` GATE: PASS (clippy PASS, test 1631 passed). `world/tests/golden.rs` unedited.

## Gate report
- date: 2026-11-28
- base: main
- files changed (11): data/park.json, data/stadium.json, rotland/src/ground_detail.rs, rotland_ui/src/metro_ui/draw_map.rs, tasks/R45-round.md, world/src/generator_contents.rs, world/src/metro/park.rs, world/src/metro/park_scatter.rs, world/src/metro/park_tests.rs, world/src/metro/stadium.rs, world/src/metro/stadium_tests.rs
- tests passed: 1631
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
