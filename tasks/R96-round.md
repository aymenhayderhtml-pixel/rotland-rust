# R96: Polish and long-file splits (v2.0)

Plan: `docs/PLAN_2.0.md` (R96 row). Shared rules: `tasks/R96-common.md`. Rules: `AGENTS.md`, `tasks/LEAD.md`.

## Goal
Split the 13 oversized non-test Rust files into smaller modules with NO behaviour change. Pure move. Every hub keeps its old path and its `pub` surface (`pub use`), so callers do not change. Target: each new file about 300 lines, at most 400. No visual change, no new numbers, no data changes.

The 13 files (the R96 brief said 14; the list has 13 entries): engine/src/app.rs (686), game_zombie/src/wandering_herds/manager.rs (651), engine/src/render/water.rs (629), rotland/src/app/render_frame.rs (625), rotland/src/app/metro_flags.rs (583), humanoid/src/motion.rs (577), humanoid/src/foot_ik.rs (547), physics/src/world.rs (552), rotland/src/app/frame_actors_combat.rs (543), rotland/src/horse_tame_play/run.rs (539), rotland/src/app/test_flags/apply.rs (533), rotland/src/app/start_world.rs (527), world/src/metro/climb.rs (524). Test files are not touched.

## Wave table
| Wave | Task | Helper | Why |
|---|---|---|---|
| 1 | R96-01 + R96-02 + R96-03: split all 13 files (done in order 01, 02, 03) | Haiku 1 (ONE helper) | Owner rule: one helper per round (builds are slow). One worktree, one commit. |
| 2 | R96-04 size check, full gate, play build (checks only) | Haiku 1 again, same worktree | After the 13 splits are done |

Only one helper runs. The lead merges with `tools/merge_wave.sh`, then the lead runs the checks.

## File ownership
| Helper | Files (hub + children folder) |
|---|---|
| 01 | `engine/src/app.rs`, `engine/src/app/`, `engine/src/render/water.rs`, `engine/src/render/water/`, `humanoid/src/motion.rs`, `humanoid/src/motion/`, `humanoid/src/foot_ik.rs`, `humanoid/src/foot_ik/`, `physics/src/world.rs`, `physics/src/world/` |
| 02 | `rotland/src/app/render_frame.rs`, `rotland/src/app/render_frame/`, `rotland/src/app/metro_flags.rs`, `rotland/src/app/metro_flags/`, `rotland/src/app/frame_actors_combat.rs`, `rotland/src/app/frame_actors_combat/`, `rotland/src/app/test_flags/apply.rs`, `rotland/src/app/test_flags/apply/`, `rotland/src/app/start_world.rs`, `rotland/src/app/start_world/`, `rotland/src/horse_tame_play/run.rs`, `rotland/src/horse_tame_play/run/` |
| 03 | `game_zombie/src/wandering_herds/manager.rs`, `game_zombie/src/wandering_herds/manager/`, `world/src/metro/climb.rs`, `world/src/metro/climb/` |
| 04 | none (checks only; writes its Worker notes) |
| lead | `*/src/lib.rs`, `engine/src/render/mod.rs`, `humanoid/src/lib.rs`, `physics/src/lib.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/test_flags/mod.rs`, `rotland/src/main.rs`, `world/src/metro/mod.rs`, `game_zombie/src/wandering_herds/mod.rs`, `docs/`, `AGENTS.md`, `CLAUDE.md`, `data/`, `Cargo.toml` |

No parent `mod.rs` is planned to change. The hubs keep the old file names, so `mod` lines in parents stay the same. If a helper needs a shared line, it writes the exact line under Worker notes and the lead adds it.

## Checks
1. Helper: `tools/gate.sh --task tasks/<file>.md --quick` while fixing, full gate `GATE: PASS` before its one commit.
2. Lead merge (after wave 1): `tools/merge_wave.sh check`, then the full `tools/gate.sh` on main.
3. Wave 2 (R96-04): size check (13 files: hubs under 300, children under 400), full gate, `cargo build --profile play` under `flock /tmp/rotland-heavy.lock`.
4. Lead: `tools/merge_wave.sh clean` (only `main` remains). Update `docs/STATUS.md` and `docs/CODEMAP.md` (line counts and new folders only).
5. Log helper mistakes in `docs/JESTER.md`.

## Pictures
None. This round has no visual change (pure move). No picture sheet, no scene run.

## FPS
No engine change in behaviour, so no scene FPS check is needed for the merge. The owner's real check is `tools/owner_fps.sh` (the owner runs it; logged in `docs/OWNER_FPS.md`).

## Numbers and DECISIONS
None new. No `data/` file changes. No DECISIONS rows.

## Risks (lead to watch)
- Two single big functions (`render_frame` in rotland/src/app/render_frame.rs, 600 lines; `start_world` in rotland/src/app/start_world.rs, 500 lines) must be cut into phase functions. This is the only step that is more than a copy. If a helper must change logic to make the borrow checker happy, it stops and reports. Lead decides then.
- `include_str!` paths change when a file moves into a folder: `engine/src/render/water.rs` (`water.wgsl`) and `humanoid/src/foot_ik.rs` (`data/foot_ik.json`). Helpers fix them with one more `../`.
- `rotland/src/app/test_flags/apply/` sits next to `boat.rs`, `horse.rs`, `gear.rs`, `tp.rs` (name clash risk for `super::` imports).

## Open questions
None.

## Worker notes
(lead only)
