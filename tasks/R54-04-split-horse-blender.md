# R54-04: split the horse Blender scripts (pure moves, same models)

Wave 1. Read first: `tasks/R54-common.md` (section B), `tools/blender/animals/horse_mesh.py` (849 lines), `tools/blender/animals/build_horse.py` (654 lines), `tools/blender/animals/saddle_horse.py` (its `import horse_mesh` lines), `tools/blender/animals/build_horse.py` lines 26-36 (the `sys.path` lines and `import common`), `tools/README_TOOLS.md` (Blender section).

Test: horse_clip

Files: tools/blender/animals/horse_mesh.py, tools/blender/animals/horse_mesh_legs.py (NEW), tools/blender/animals/horse_mesh_head.py (NEW), tools/blender/animals/horse_mesh_torso.py (NEW), tools/blender/animals/horse_mesh_spots.py (NEW), tools/blender/animals/horse_mesh_loft.py (NEW), tools/blender/animals/build_horse.py, tools/blender/animals/build_horse_checks.py (NEW), tools/blender/animals/build_horse_sheets.py (NEW), tasks/R54-04-split-horse-blender.md

## Goal
No file over about 300 lines, and the horse models are the same as before. This is a pure move: no function body changes, no new numbers, no change to the order of random calls.

## Map of horse_mesh.py (lines as of R54 scout; re-check)
- 1-85: header, constants (`DAPPLE_SEED` at line 20, `COATS` at line 22), imports. KEEP in `horse_mesh.py`.
- 86-160: `_tangent_frame`, `_loft`, `_symmetric_loft`. Shared by the body parts: move to a new `horse_mesh_loft.py` (helper's choice; `horse_mesh.py` must end under 300 lines).
- 161-322: `_bilinear`, `_band_tris`, `_band_is_valid`, `_emit_band`, `_place_spot`, `_apply_dapple_spots`. Move to `horse_mesh_spots.py`.
- 323-332: `_body_color_fn`. Move to `horse_mesh_legs.py` or keep with the spots (helper's choice, check imports).
- 333-464: `_make_hoof`, `_make_leg_parts`. Move to `horse_mesh_legs.py`.
- 465-492: `_head_color_fn`, `_neck_right_x`. Move to `horse_mesh_head.py`.
- 493-663: `_make_head_and_neck`. Move to `horse_mesh_head.py` (about 170 lines; if the file goes over 300, split the neck into `horse_mesh_neck.py`).
- 664-817: `_torso_profile`, `_station`, `_sculpt_chest_pectorals`, `_make_torso_and_tail`. Move to `horse_mesh_torso.py`.
- 818-849: `build_mesh`, `triangle_count`. KEEP in `horse_mesh.py` (the public entry points `build_mesh`, `triangle_count`, `COATS`, `DAPPLE_SEED` must still be importable from `horse_mesh` because `build_horse.py` and `saddle_horse.py` use them).

## Map of build_horse.py (scout)
- 1-47: header, `sys.path`, imports, constants (`FPS` 60, `BUDGET_*`, `PIC_DIR`, `FRAME_W/H`).
- 48-112: scene setup, camera, render, pose helpers. KEEP in `build_horse.py` (used by the main build).
- 113-335: `_glb_skin_joints`, `_verify_*`, `_measure_rest`, `_save_rest_preview`. Move to `build_horse_checks.py`.
- 336-562: `_render_views_sheet`, `shots_paths`, `_render_bend_sheet`, `_render_spine_sheet`, `_render_close_sheet`, `_render_eye_sheet`. Move to `build_horse_sheets.py`.
- 563-654: `build_coat`, `main`. KEEP.
Every moved function keeps its name. `build_horse.py` calls them through an import (`from build_horse_checks import ...`), so `sys.path` must include the folder the same way `build_horse.py` already does (line 28-29).

## Do
1. Move the functions as listed, unchanged. Add the imports each file needs. Keep `horse_mesh.py` the name every caller imports.
2. Do not rename functions, change constants, or change arguments.
3. Check `saddle_horse.py` still imports the names it uses (`horse_mesh.build_mesh`, etc.).
4. **Proof of no change (required, in Worker notes)**: before any edit, run the horse build ONCE on the current code and save the outputs (the four horse `.glb` files and the saddle `.glb` if built, plus the preview list) to a scratch folder with `sha256sum`. After the move, run again and compare the hashes. If Blender's export is not byte-identical from run to run (test it: run the OLD code twice first), compare the mesh vertex and triangle counts and the bone list instead, and say so.
   - Blender only: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py` (check the script's own arguments in `README_TOOLS.md`). Write previews only to the scratch folder, not into `/tmp/r51-pics` if that folder is the owner's; use `/tmp/r54-04-pics`.
   - If the models are not byte-identical and the vertex counts differ, STOP and write the question under Worker notes.
5. Models must not need a bake: confirm the `.glb` hashes are unchanged, so `assets/models.pack` stays as it is. Do not run the baker.
6. Gate: `tools/gate.sh --task tasks/R54-04-split-horse-blender.md --quick` (cargo gate, runs the `horse_clip` tests; it does not test Python). Then the full gate. Also run `python3 -I -m py_compile` on each changed Python file (`-I` as the README says).
7. Every new file stays under about 300 lines (check with `wc -l`).

## Pictures
Helper: the preview sheets must look the same as before (same file sizes and same pixels: compare the PNG hashes too if they are written). Lead looks at one horse sheet.

## Do not
- Do not change any number, colour, seed, loop or order of random calls.
- Do not touch `tools/blender/animals/horse_poses.py`, the rig, or the saddle files beyond the import lines.
- Do not commit `.glb` or `.pack` changes (there should be none).

## Worker notes
- **What changed (pure move, no body/number/seed/order change)**: every top-level name of `horse_mesh.py` and `build_horse.py` was moved by copying its source text from HEAD. An AST check compared all 53 top-level names old vs new: all structurally identical, none missing, none extra.
- **Where things went**
  - `horse_mesh.py` (117 lines): docstring, `COATS`, `build_mesh`, `triangle_count`; imports the part builders and re-exports `DAPPLE_SEED`.
  - `horse_mesh_loft.py` (82): `_tangent_frame`, `_loft`, `_symmetric_loft`.
  - `horse_mesh_spots.py` (170): `DAPPLE_SEED` (its only user is here), `_bilinear` ... `_apply_dapple_spots`.
  - `horse_mesh_legs.py` (149): `_body_color_fn`, `_make_hoof`, `_make_leg_parts`.
  - `horse_mesh_head.py` (206): `_head_color_fn`, `_neck_right_x`, `_make_head_and_neck` (no neck split needed).
  - `horse_mesh_torso.py` (162): `_torso_profile`, `_station`, `_sculpt_chest_pectorals`, `_make_torso_and_tail`.
  - `build_horse.py` (157): docstring, `BUDGET_MIN/MAX`, `ANIMALS_DIR`, `_remove_side_textures`, `build_coat`, `main`, `__main__` guard.
  - `build_horse_checks.py` (266): `_glb_skin_joints`, `_verify_*`, `_bone_tris_in_pose`, `_slice_radial_profile`, `_measure_rest`, `_save_rest_preview`.
  - `build_horse_sheets.py` (282): `FPS`, `PIC_DIR`, `FRAME_W`, `FRAME_H`, `_setup_scene`, `_aim_camera`, `_render_view`, `_rest_all`, `_set_pose`, `_render_views_sheet`, `shots_paths`, `_render_bend_sheet`, `_render_spine_sheet`, `_render_close_sheet`, `_render_eye_sheet`.
- **Deviation from the map (needed to avoid an import cycle)**: the map kept `_setup_scene`, the camera helpers, `_rest_all`, `_set_pose` and the constants `FPS`, `PIC_DIR`, `FRAME_W`, `FRAME_H` in `build_horse.py`. The checks and sheets need them, and `build_horse.py` imports the checks and sheets, so they now live in `build_horse_sheets.py`. `build_horse.py` imports them back from there. Values are unchanged.
- **Import lines changed**: `horse_mesh.py` drops `math`/`random` and `Vector`, and imports the five part modules. `build_horse.py` drops the `json`, `math`, `shutil`, `struct`, `tempfile` and `numpy` imports it no longer uses, and imports from `build_horse_checks` and `build_horse_sheets`. The new modules carry the imports they need (pyflakes clean, except the intended `DAPPLE_SEED` re-export marked `# noqa: F401`).
- **Shared-file lines for the lead**: none. No `Cargo.toml`, `lib.rs`, or `assets/models.pack` change.
- **Proof of no change (Blender, `flock /tmp/rotland-blender.lock blender -b --python <scratch wrapper>`)**:
  - Old code run twice: identical hashes run to run. Hash list in `/tmp/claude-1000/-home-aymen--t3-worktrees-rotland-rust-t3-95368596-8d2659c56e2ee2f2/fe356bb1-2de8-44a2-9e99-8788b4ede8b1/scratchpad/base1.sha` (and `base2.sha`).
  - New code run once: `new1.sha` is identical to `base1.sha` line for line. That covers the 4 horse `.glb` files, the 4 `_previews/horse_*.png` files, and the 14 picture files written to `/tmp/r54-04-pics`.
  - `horse_saddle.glb` comes from `build_saddle.py`, which does not import `horse_mesh`. Not rebuilt; unchanged in git.
  - `git status` shows no change under `assets/`. The four horse `.glb` files match HEAD byte for byte. The baker was not run.
  - Imports in Blender: `saddle_horse`, `horse_mesh`, `build_horse`, `build_horse_checks`, `build_horse_sheets` all import; `horse_mesh.DAPPLE_SEED == 5151`, 4 coats, `build_mesh` and `triangle_count` callable.
  - Every changed Python file passes `python3 -I -m py_compile` and `pyflakes`.
- **Open question (not changed, no edit allowed)**: `build_horse.py` and `horse_clip_keys.py` still default `PIC_DIR` to `/tmp/r51-pics`. The run used a scratch wrapper that sets `PIC_DIR` to `/tmp/r54-04-pics` in memory. A plain run of `build_horse.py` still writes to `/tmp/r51-pics`, as before.

## Gate report
- date: 2026-12-03
- base: main
- files changed (10): tasks/R54-04-split-horse-blender.md, tools/blender/animals/build_horse_checks.py, tools/blender/animals/build_horse.py, tools/blender/animals/build_horse_sheets.py, tools/blender/animals/horse_mesh_head.py, tools/blender/animals/horse_mesh_legs.py, tools/blender/animals/horse_mesh_loft.py, tools/blender/animals/horse_mesh.py, tools/blender/animals/horse_mesh_spots.py, tools/blender/animals/horse_mesh_torso.py
- tests passed: 2379
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
