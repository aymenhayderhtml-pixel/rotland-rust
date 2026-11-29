# R49-09: lake water drawn over the dock, boat and player (pre-existing bug)

Wave 3 (parallel with 06b). Read first: `tasks/R49-common.md`, AGENTS.md.

Files: engine/src/render/water.rs, engine/src/render/mod.rs, engine/src/render/pipelines.rs, the water shader file(s) it loads (find them), a test file next to them if needed, tasks/R49-09-water-over-dock.md. Lead addition (2026-11-29): engine/src/render/water.wgsl (the shader, foam range) and rotland/src/sky_play.rs (the one-line depth Store fix at the sky pass)

## The bug (seen on main 2ff995a too, so it is old)
`--boat=dock` and `--boat=getout` pictures: everything below the horizon is cyan and see-through, INCLUDING the dock deck, the boat gunwale and the player's torso, which all stand ABOVE the water. Measured (R49-06a): water level y 5.545, dock deck top 5.945, camera about 7.5. So the water surface should be hidden behind the dock and the player, but it is drawn over them.
Pictures: `/tmp/r49-pics/base-main-dock.png`, `/tmp/r49-pics/06a-fix-getout.png`.

## Rules (bug rule)
1. First MEASURE what is wrong, do not guess. Candidates to check with evidence: (a) the water pass runs with no depth buffer / a different or cleared depth texture than the scene; (b) the drawn water mesh height differs from 5.545 (print the vertex y used for the lake); (c) the shader's alpha/fog makes everything behind look tinted but this would not tint the torso ABOVE water; (d) an underwater/swim screen tint active while standing on the dock (swim zone is decided by distance from shore, `lake/layout.rs zone_at`). Write each check and its result in Worker notes.
2. Fix only the real cause. Keep reverse-Z (`GreaterEqual`) conventions. The ground must stay green; the lake must still look like water from the shore.
3. NEW pictures after the fix, same flags, plus `--boat=shore` and a normal forest shot (`--shot` default spot): copy main's `assets/models.pack` into your worktree, `--save-dir=/tmp/r49-09-saves`, under `flock /tmp/rotland-heavy.lock`. LOOK at them as one sheet (`tools/pic_sheet.py`): dock deck, boat and player clear above the water; water still visible around them.
4. If the cause is (d) (a game-side tint), the files are in `rotland/src/`: write what you found in Worker notes and STOP; do not edit outside Files.

Gate: `tools/gate.sh --task tasks/R49-09-water-over-dock.md --quick` while fixing, then the full gate until `GATE: PASS`. Commit only your files.

## Worker notes

Status (final, after the lead's decisions 2026-11-29):
- Fix applied: `rotland/src/sky_play.rs` depth `Discard` -> `Store` with comment `// R49-09: the water pass reads this depth` (lead allowed this file).
- Foam narrowed in `engine/src/render/water.wgsl`: band 0.06 m fade, cut at 0.09 m view depth (was 0.45 / 0.55). Tagged `// new: DECISIONS 2026-11-29 (R49-09 thin shore foam)`. Foam colour unchanged. The sun glint shows again in the rowing picture.
- Pictures: `/tmp/r49-09-pics/v2_sheet.jpg` (dock, getout, rowing, shore, forest; source files in `/tmp/r49-09-pics/v2/`).
- Gate: clippy PASS, test PASS (1813), numbers PASS, unused PASS. Scope FAIL only on `engine/src/render/water.wgsl` and `rotland/src/sky_play.rs`, both named by the lead (the gate reads the Files line from the merge-base, so this edit cannot widen it). `GATE: FAIL (checks)` only for that reason.
- The earlier "no code changed" notes below are history from the first pass.

### Measured cause (evidence)
1. Reproduced on e798299: `--boat=dock` shows the dock deck, boat and player faded under cyan water (`/tmp/r49-09-pics/before/dock.png`).
2. Check (a), depth buffer reaching the water pass: the frame order is `rotland/src/app/render_frame/post.rs` `draw_sky_water_weather`: sky, then water, then weather. The sky pass (`rotland/src/sky_play.rs:316-323`, pass label "sky_clouds") loads depth with `store: wgpu::StoreOp::Discard`. After a Discard the depth contents are undefined, so the water's depth test (`GreaterEqual`, `engine/src/render/water.rs:292-296`) and its depth copy (`water.rs:394-411`, used for foam) read garbage. The main pass was already fixed for this exact bug in d334690 ("main pass now stores depth for the water pass (was Discard)", see the comment at `engine/src/render/lit.rs:316-320`). The sky pass added in R35 (3e12802) was never fixed.
3. Test: change only `rotland/src/sky_play.rs:320` from `Discard` to `Store` (temporary, reverted). Same flag `--boat=dock`: the dock, boat and player are solid and the water is hidden behind them (`/tmp/r49-09-pics/exp-sky-store-dock.png`). This is the cause.
4. Check (b), water height: not the cause. Water mesh is drawn at the lake level (`rotland/src/water_view.rs` `lake_mesh_vertices`), same `view_proj` as the scene (`engine/src/render/camera.rs:51`, used in `lit.rs:235` and `water_view`).
5. Check (c), alpha/fog tint: not the cause. The tint only goes away with the depth change, and the fog math is identical in both cases.
6. Check (d), swim tint: not checked in detail, because (a) alone removes the bug and the swim screen is not what is drawn. Open for the lead if the shot looks tinted after the fix.

### Fix needed (one line, outside Files)
`rotland/src/sky_play.rs` line 320: `store: wgpu::StoreOp::Discard` -> `store: wgpu::StoreOp::Store`. Same as d334690 for the main pass.

### New finding that blocks merging that line as is
Once depth is valid, the shore-foam code in `engine/src/render/water.wgsl` (the `foam_band` block, threshold `depth_diff < 0.55`, `scene_dist - water_dist`) paints the whole shallow shelf white. The lake shelf is shallow for 12-40 m out (`world/src/lake/layout.rs` `depth_at`), so most of the lake turns into white streaks (`/tmp/r49-09-pics/after/exp-rowing.png`, `exp-getout.png`). Before the fix this never showed, because the foam read the same garbage depth. So the foam was dead code until now. This changes the look of the lake, so it is a feel decision.

### Pictures (scratch, not in git)
- Before (main e798299, this branch's code): `/tmp/r49-09-pics/before_sheet.jpg` (dock, getout, rowing, shore, forest)
- After the one-line sky fix, same flags: `/tmp/r49-09-pics/after_sheet.jpg`. Dock, boat and player are clear. The foam issue above is visible in rowing and getout.
- Individual files: `/tmp/r49-09-pics/before/` and `/tmp/r49-09-pics/after/`.
- Forest shot (default spot): the forest is unchanged by the fix (the sky line only changes the depth store).

### Ask (lead)
1. Allow `rotland/src/sky_play.rs` (one line, above) in this task, or give it to a new task.
2. Decide the foam look: (i) keep foam, but only a thin band right at the shore (for example a smaller threshold such as 0.05 m, or a distance from the shore), or (ii) turn foam off in water (`foam` stays 0). Owner feel choice, per AGENTS. My suggestion: (i), a thin shore band only.
3. The sun glint on the lake (visible in the before rowing shot) is gone in the after shot because the foam covers it. Check it again after the foam decision.

### Gate
Not run: no code changed on this branch (the task file is the only edit). Run the full gate after the lead's decisions above.

### Model note
Mistake (for `docs/JESTER.md`, not edited here): my first experiment changed `sky_play.rs` with `sed` without a Read first. I reverted it with an Edit after a Read. Lesson: edit experiment files through Read + Edit only.

## Gate report
- date: 2026-11-29
- base: main
- files changed (3): engine/src/render/water.wgsl, rotland/src/sky_play.rs, tasks/R49-09-water-over-dock.md
- tests passed: 1813
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
