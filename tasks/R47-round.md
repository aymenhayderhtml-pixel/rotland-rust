# R47 round: polish before tagging v1.1 (pillars, camera at a wall, three file splits). Lead file

Files: world/src/metro/*, world/src/metro/subway_pillars.rs, data/subway.json, game/src/camera_rig.rs, game/tests/all/*, rotland/src/camp.rs, rotland/src/camp/*, rotland/src/app/frame_world*, rotland/src/app/frame_ui*, rotland/src/app/render_frame*, rotland/src/app/metro_flags*.rs, rotland/src/streaming_metro.rs, docs/DECISIONS.md, tasks/R47-*
Rules: `tasks/LEAD.md` + `tasks/R47-common.md` (shared rules, shared names). Style: `tasks/R46b-round.md`.

## Goal
One last polish round before the v1.1 tag. The owner play-tested v1.1 and is happy. Fix the two play-test problems (pillars with no collider; the camera inside the head at a wall), and split three oversized Rust files. No new content. The owner's FPS check (`tools/owner_fps.sh`) is after the merge.

## Tasks
| Task | What | Wave | Files |
|---|---|---|---|
| `R47-02-pillar-colliders.md` | box colliders for the 18 subway pillars (`pillar` data key, `pillar_colliders`) | 1 | world/src/metro/subway_pillars.rs (new), subway_props.rs, subway.rs, subway_walk.rs, data/subway.json, rotland/src/streaming_metro.rs |
| `R47-04-split-camp.md` | `rotland/src/camp.rs` (717 lines) into `camp.rs` root + `camp/*.rs`, pure move | 1 | rotland/src/camp.rs, rotland/src/camp/ |
| `R47-05-split-frames.md` | `frame_world.rs` (741), `frame_ui.rs` (662), `render_frame.rs` (689) into child files, pure move | 1 | rotland/src/app/frame_world*, frame_ui*, render_frame* |
| `R47-03-camera-wall.md` | camera pull-in: body hidden under 1.0 m (`CAMERA_BODY_HIDE_M`), `--metro=wallback` picture | 2 (after 05) | game/src/camera_rig.rs, game/tests/all/camera_wall_tests.rs, metro_flags.rs, metro_flags_r47*.rs, data/subway.json, render_frame* |
| `R47-06-docs-checks.md` | full gate on merged main, 4 pictures, FPS, README only if a flag was added | 3 (after 02-05) | tasks/R47-06-docs-checks.md, tools/README_TOOLS.md |

Wave 1 = 02, 04, 05 in parallel (their Files lists do not overlap: subway files / camp files / app frame files). Wave 2 = 03 (it edits the on-foot body draw in `render_frame*`, which 05 moves; start it only after 05 is merged, and use the path 05 writes in its Worker notes). Wave 3 = 06.

## Shared lines the lead adds (after each merge, then `touch` the file and rebuild)
- `world/src/metro/mod.rs`: `pub mod subway_pillars;` (02).
- `game/tests/all/main.rs`: `mod camera_wall_tests;` (03).
- `rotland/src/app/mod.rs`: `mod metro_flags_r47;` and `mod metro_flags_r47_tests;` (03). Nothing else: 04 and 05 keep the root file paths (`camp.rs`, `frame_world.rs`, `frame_ui.rs`, `render_frame.rs`) and only add child `mod` lines inside those files.
- Child `mod` lines inside `rotland/src/camp.rs` (04) and the three frame root files (05) are written by those workers; the lead only checks them.
- Already on main (R47-01, do not redo): `rotland/src/app/mod.rs:30` `pub(crate) mod metro_flags;`.

## Decisions (Claude defaults, 2026-11-29; the owner may change them later)
1. Pillars: box colliders from `data/subway.json` `pillar` (1.0 m square, 3.32 m tall, the model's widest part). Positions do not change.
2. Camera at a wall: the pull-in stays (the camera never passes a wall). When it is closer than `CAMERA_BODY_HIDE_M` = 1.0 m, the on-foot body is not drawn. Row added to `docs/DECISIONS.md` (2026-11-29). Open question for the owner, not blocking: a fade may feel better than a hide.
3. File splits: pure moves. Root file paths stay the same (no `mod.rs` folders), so `app/mod.rs` does not change. Big functions (`update_world_interactions`, `draw_ui`, `render_frame`) are split into helpers called in the same order.
4. No sounds. No new content. No change to terrain or grass.

## Risks the lead must check
1. **Pure move of the three big functions** (`frame_world.rs:79`, `frame_ui.rs:88`, `render_frame.rs:14`): splitting a 500-650 line function needs helper parameters. A `return` inside a moved block changes behaviour unless the helper returns a value. The 05 worker must keep the order; the lead should run one picture per flag (`--metro=core`, `--metro=subway_platform`) and compare with the R46b pictures.
2. **`#[path]` attributes in `rotland/src/camp.rs`** (`guild_play.rs`, `camp_upgrade_view.rs`): they resolve from the directory of `camp.rs`. The recommended layout keeps `camp.rs` as the root, so they stay valid. If a worker moves to `camp/mod.rs`, the paths must change to `../`.
3. **Private methods across files** (04): a method called from another child file must be `pub(super)`. The compiler catches it; the lead checks the diff only touches what was needed.
4. **Camera and body hide** (03): it must not hide the body on the street (`--metro=core` picture). The threshold only applies when the wall is within about 1.1 m behind the pivot.
5. **Pillar colliders and streaming** (02): each pillar set is kept by the chunk of its centre (the same rule as the walls). A pillar on a chunk edge is still added once. The walk path is 7 m from the nearest pillar (test checks it).
6. **Golden test** `world/tests/golden.rs` must stay unedited. If 02's pillar boxes change a golden chunk (they should not: colliders are not in the golden props), report it and stop.
7. **Test count**: the count goes up (R47-01 had 1747). Not a pass/fail; record it.

## Lead checks at the end (after 06)
- `tools/merge_wave.sh check` (under the flock), one `cargo build --profile play`.
- Pictures as one sheet: `python3 tools/pic_sheet.py /tmp/r47-pics/sheet.jpg /tmp/r47-pics` and look at every picture.
- FPS (metro only, average): `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r47/perf_after.txt`. Pass = average at least 20. The 1% low is information only. The owner runs `tools/owner_fps.sh` after the merge.
- `docs/STATUS.md`: the lead updates it (the lead only, not a worker). Add the v1.1 tag decision for the owner.
- Remove helper branches and worktrees (`tools/merge_wave.sh clean`). Only `main` remains.

## Safety
- Saves: always `--save-dir=/tmp/r47-saves`. Heavy commands under `flock /tmp/rotland-heavy.lock`.
- Never `pkill -f`. No sounds. Ground stays green. Files under about 300-350 lines.

## Worker notes
