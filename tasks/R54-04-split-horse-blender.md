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
(fill in: the hashes before and after, the import lines changed, final line counts, shared-file lines for the lead)

## Gate report
