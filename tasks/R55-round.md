# R55 round: Hit feel (helpers + lead)

Rules: `tasks/LEAD.md`, `tasks/R55-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-03 R55 row). Plan: `docs/PLAN_1.3.md` (R55 row, trap 4).

## Waves (no two tasks in one wave share a file)
| Wave | Task | What | Files (short) | Parallel with |
|---|---|---|---|---|
| 1 | R55-01 | Test flags `--hit-feel=fight\|gun\|horde20`, plains spot, weapon + idle/ring zombies, autoattack | `rotland/src/app/test_flags/{hit_feel,hit_feel_tests,mod,apply}.rs`, `rotland/src/app/startup.rs` | 02, 03, 04, 05 |
| 1 | R55-02 | `data/hit_feel.json` + pure rules `HitPause`, `MeleeShake`, `BloodPool` + unit tests | `data/hit_feel.json`, `game_player/src/hit_feel.rs`, `game/tests/all/hit_feel_tests.rs` | 01, 03, 04, 05 |
| 1 | R55-03 | `SkinInstance` flash (`_pad[1]`), `lit.wgsl` white mix, `Zombie` flash timer, `shooting` `source=1`, `blood_events` | `engine/src/render/{skinned.rs,lit.wgsl}`, `rotland/src/shooting/update.rs`, `rotland/src/zombies/{types,spawning,mod,combat_glue,rendering}.rs` | 01, 02, 04, 05 |
| 1 | R55-04 | Dog "go home" on `Shift+G`, off-chunk terrain snap, `dogs_tests` (incl. old save load) | `game_world/src/dogs/{dog,manager}.rs`, `rotland/src/app/{frame_input,frame_sim_actors}.rs`, `game/tests/all/dogs_tests.rs` | 01, 02, 03, 05 |
| 1 | R55-05 | Low-poly dark-red blood splat mesh & single-batch renderer + unit tests | `rotland/src/blood_marks.rs` | 01, 02, 03, 04 |
| 2 | R55-06 | Wire `HitPause`, `MeleeShake`, `BloodMarksView` into actor/sim/render loops, reset on `start_world`, stats | `rotland/src/blood_marks.rs`, `rotland/src/app/{frame_actors,frame_actors_combat,frame_actors_move,frame_sim,render_frame,start_world,stats}.rs` | alone (after Wave 1) |
| 3 | R55-07 | `horde20` FPS set in `perf_scenes.sh`, round pictures, old-save-copy load, `CODEMAP`, `README_TOOLS` | `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md` | alone (after Wave 2) |

## Overlap proof
- Wave 1:
  - 01 owns `rotland/src/app/test_flags/{hit_feel.rs,hit_feel_tests.rs,mod.rs,apply.rs}`, `rotland/src/app/startup.rs`.
  - 02 owns `data/hit_feel.json`, `game_player/src/hit_feel.rs`, `game/tests/all/hit_feel_tests.rs`.
  - 03 owns `engine/src/render/{skinned.rs,lit.wgsl}`, `rotland/src/shooting/update.rs`, `rotland/src/zombies/{types,spawning,mod,combat_glue,rendering}.rs`.
  - 04 owns `game_world/src/dogs/{dog,manager}.rs`, `rotland/src/app/{frame_input,frame_sim_actors}.rs`, `game/tests/all/dogs_tests.rs`.
  - 05 owns `rotland/src/blood_marks.rs`.
  - Completely disjoint.
- Wave 2: 06 runs alone after Wave 1 is merged and Pre-Wave-2 shared lines are applied.
- Wave 3: 07 runs alone after Wave 2 is merged.

## Lead-only shared lines (exact text from Worker notes; lead adds them)
- **Wave 1 merge**:
  - `game_player/src/lib.rs`: `pub mod hit_feel;` and `pub use hit_feel::{BloodMark, BloodPool, HitFeelConfig, HitPause, MeleeShake};` (02)
  - `game/src/lib.rs`: export `hit_feel` and `BloodMark, BloodPool, HitFeelConfig, HitPause, MeleeShake` from `game_player` (02)
  - `game/tests/all/main.rs`: `mod hit_feel_tests;` (02)
  - `rotland/src/main.rs`: `mod blood_marks;` (05)
  - `rotland/src/app/state.rs` (`KeyMap` + `from_bindings`): replace `pub dog_stay: KeyCode` with `pub dog_stay: (KeyCode, bool)` and add `pub dog_home: (KeyCode, bool)` using `kb.key_of("dog_stay").unwrap_or((KeyCode::KeyG, false))` and `kb.key_of("dog_home").unwrap_or((KeyCode::KeyG, true))` (04).
- **Pre-Wave-2 step (lead adds on `main` before branching R55-06)**:
  - In `rotland/src/blood_marks.rs` or `rotland/src/app/state.rs`:
    - On `RenderState`: `pub blood_marks: crate::blood_marks::BloodMarksView,` (or add `BloodMarksView` in Pre-Wave-2 or let 06 define `BloodMarksView` in `blood_marks.rs` and lead adds `pub blood_marks: crate::blood_marks::BloodMarksView` on `RenderState` at Wave 2 merge — OR Pre-Wave-2 defines `BloodMarksView` stub/fields? Cleaner: Pre-Wave-2 adds `pub hit_pause: game::HitPause`, `pub melee_shake: game::MeleeShake`, `pub hit_feel_cfg: game::HitFeelConfig` on `ActorsState` (with `HitFeelConfig::from_repo().unwrap_or_default()` in `Default` or `start_world`), and `pub blood_pool: game::BloodPool`, `pub blood_splat: crate::blood_marks::BloodSplatRenderer` on `RenderState`! Then `R55-06` needs ZERO `state.rs` changes and passes scope cleanly!).

## Merge order and bakes
1. Merge Wave 1 (`01`, `02`, `03`, `04`, `05`) + Wave 1 shared lines. Run `tools/merge_wave.sh check`.
2. Apply Pre-Wave-2 fields to `rotland/src/app/state.rs` (`ActorsState` + `RenderState`). Run `tools/merge_wave.sh check`.
3. Branch and run Wave 2 (`06`), merge, run `tools/merge_wave.sh check`.
4. Branch and run Wave 3 (`07`), merge, run `tools/merge_wave.sh check`.
5. **Bakes**: none (all geometry is procedural low-poly in `blood_marks.rs` + shader mix in `lit.wgsl`).
6. `tools/merge_wave.sh clean` once verified.

## Lead checks at the end
- `tools/merge_wave.sh check`; `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- Pictures from Wave 3 (`tools/pic_sheet.py`): melee hit white flash + blood on green grass, gun hit white flash + blood, blood marks after fight, grass still green.
- 20-zombie fight FPS (`tools/perf_scenes.sh --set horde20 --seconds 30`, release/play build): average >= 20 FPS at 1080p.
- Old save copy loaded in `/tmp/r55-saves` (real save folders untouched, sha256 unchanged).
- `docs/STATUS.md` updated (R55 row for owner play test); `docs/PLAN_1.3.md` R55 row updated if needed; `docs/JESTER.md` for any helper slips.

## Defaults the owner may tune after play test
1. `data/hit_feel.json`: `hitPauseSec` 0.045, `hitPauseCooldownSec` 0.08, `flashDurationSec` 0.12.
2. Melee shake: `shakeAmplitudeM` 0.045, `shakeDurationSec` 0.14, `shakeFreqHz` 38.0.
3. Blood marks: `bloodMaxMarks` 48, `bloodLifetimeSec` 25.0, `bloodFadeSec` 4.0, `bloodHitRadiusM` 0.38, `bloodKillRadiusM` 0.62.

## Known risks
- Timing the `--shot-frame` for melee/gun white flash: bat `impact` is 0.40 s (`data/melee_moves.json` `twoHand` step 0), pistol fires on frame 1-2 with `--autoattack`. Wave 3 tests/picks exact frames.
- `R55-03` (`engine/src/render/lit.wgsl`) changes `VsOut` / `SkinIn`: verify `pipelines.rs` (`mesh` + `skinned` + `skinned_fade` + `shadow_skinned`) all compile cleanly with no WGSL binding/location mismatch.
- `R55-04` (`Shift+G`): ensure pressing `Shift+G` does not also fire `G` (`dog_stay`).

## Done when
- Owner plays: melee hits pause briefly (~45 ms) and shake camera (not while driving); melee & gun hits flash zombies white; dark red blood splats pool on the ground and expire; Shift+G sends the dog home to camp; old saves load; 20-zombie fight averages >= 20 FPS at 1080p.
