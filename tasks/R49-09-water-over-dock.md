# R49-09: lake water drawn over the dock, boat and player (pre-existing bug)

Wave 3 (parallel with 06b). Read first: `tasks/R49-common.md`, AGENTS.md.

Files: engine/src/render/water.rs, engine/src/render/mod.rs, engine/src/render/pipelines.rs, the water shader file(s) it loads (find them), a test file next to them if needed, tasks/R49-09-water-over-dock.md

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
