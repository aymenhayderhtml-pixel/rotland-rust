# R61-06: stalker model (Blender body) and eye glow mesh (pure, wave 2)

Wave 2 (after wave 1 is merged). Read first: `tasks/R61-common.md` (Night stalker and zombies: Models; Eye glow; Shared names 06), `tools/blender/characters/build_characters.py` (the entries list near `:134-240`, the output at `:643`), `tools/blender/characters/zombie_details.py` (the `add()` dispatch at `:18-30`, one helper per kind), `tools/blender/common.py` (`make_frustum`, `make_icosphere`, `paint`, `ObjectModel`-style helpers), `rotland/src/floodlight_glow.rs` (the glow mesh: `GLOW_COLOR`, `PackVertex` use, lines 1-55), `rotland/src/zombies/mod.rs` (the `mod` list).

Test: stalker_model_

Files: tools/blender/characters/stalker_details.py, tools/blender/characters/build_characters.py, assets/models/characters/zombie_stalker.glb, rotland/src/zombies/stalker_eyes.rs, rotland/src/zombies/mod.rs, tasks/R61-06-stalker-model.md

(Tests are inline `#[cfg(test)]` in `stalker_eyes.rs`: the `rotland` crate tests cannot live in `game/tests`.)

## Goal
A zombie look that reads as a stalker in the dark: thin, long-armed, dark coat, a hood or collar, sunken eyes. Its eyes are a separate small glow mesh built in Rust (vertex alpha 0 = self-lit, the same trick as `floodlight_glow.rs`), attached to the head bone. Blender cannot set vertex alpha (palette colours only), so the glow is NOT in the glb.

## Do
1. `tools/blender/characters/stalker_details.py` (NEW, under 200 lines): one function `add_stalker_details(mb, look, lm, ...)` in the same style as `zombie_details.py` (read that file's `add()` and one helper first). Body details only, painted with palette colours: a thin torso, dark coat with a raised collar, bare long hands, sunken eye sockets (dark paint, no glow). Budget: `BUDGET = 5000` tris (build_characters.py `:46`); say the tri count in Worker notes.
2. `tools/blender/characters/build_characters.py`: add one entry to the looks list named `zombie_stalker` (copy the shape of the `zombie_screamer` entry: `name`, `skin`, `hair`, `shirt`, `jacket`, `pants`, `shoes`, `blood`, `hunched`, `proportions`, `posture`). Choose `proportions` thin (width about 0.7, height about 1.12, the numbers are art choices: say them in Worker notes). Hook `stalker_details` in `zombie_details.add()` for `kind == "zombie_stalker"`. Do not change any other entry.
3. Build the look: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/build_characters.py -- <the same args the other looks use: grep `argv` at build_characters.py:660-668>`. Make sure only `zombie_stalker` is written (or rebuild all and check `git status` shows only the new glb, no other glb changes; if other glbs change, restore them with `git checkout -- <file>` and say so in Worker notes). Look at the contact sheet/preview PNG it writes.
4. Eye spots for the glow: in `stalker_details.py` print the two eye centres (x, y, z in the EXPORTED model space, Y up, metres) as one line `STALKER_EYES x y z x y z`. Copy those numbers into Rust as `pub const EYE_SPOTS: [[f32; 3]; 2]` in `stalker_eyes.rs` with the comment `// new: DECISIONS 2026-12-05 (eye spots printed by stalker_details.py)`.
5. NEW `rotland/src/zombies/stalker_eyes.rs` (under 150 lines):
   - `pub const EYE_RADIUS: f32 = ...` (a small sphere-ish fan, about 0.035 m; tag `// new: DECISIONS 2026-12-05 (eye glow size, lead default; check in the picture)`).
   - `pub const GLOW_COLOR: [u8; 4] = [255, 40, 40, 0];` (red eyes; alpha 0 = self-lit; tag `// new: DECISIONS 2026-12-05 (red eyes, owner: glowing eyes give it away)`).
   - `pub fn eye_glow_vertices(head_bone: u8) -> Vec<PackVertex>`: two small octagonal fans (8 segments) at `EYE_SPOTS`, each vertex `PackVertex { position, normal, color: GLOW_COLOR, bone: head_bone, _pad: [0; 3] }`. Pure: no device.
   - `pub fn eye_glow_triangle_count() -> usize` (for the test).
   - A `pub fn eye_glow_mesh(device: &wgpu::Device, head_bone: u8) -> GpuMesh` that uses the same upload helper as `floodlight_glow.rs::lens_mesh` (copy its approach; do NOT wire it into a draw call: task 11 does that).
6. `rotland/src/zombies/mod.rs`: `pub mod stalker_eyes;`.

## Tests (inline in `rotland/src/zombies/stalker_eyes.rs`, prefix `stalker_model_`)
- `stalker_model_glb_exists_and_is_gltf` (read `paths::repo_path("assets/models/characters/zombie_stalker.glb")`; the first 4 bytes are `glTF`; the file is under 8 MB).
- `stalker_model_glb_has_the_look_name` (the JSON chunk contains `"zombie_stalker"`).
- `stalker_model_eye_vertices_are_self_lit` (every vertex colour alpha is 0).
- `stalker_model_eye_vertices_follow_the_head_bone` (every vertex `bone == head_bone`).
- `stalker_model_eye_spots_are_two_and_above_the_hips` (y > 1.0 m, both x values differ in sign).
- `stalker_model_eye_mesh_has_two_fans` (vertex count = 2 * 8 * 3).

## Do not
- No glow in the glb. No light sources. No change to other looks. No sound.
- Do not commit `assets/models.pack` (gitignored; the lead bakes it at merge).
- Look at every picture the Blender run writes before you commit.

## Worker notes
- **Files changed:** `tools/blender/characters/stalker_details.py` (new), `tools/blender/characters/build_characters.py` (import line + one `zombie_stalker` entry), `assets/models/characters/zombie_stalker.glb` (new), `rotland/src/zombies/stalker_eyes.rs` (new), `rotland/src/zombies/mod.rs` (one line).
- **Other glb changed:** none. `git status` showed only the new `zombie_stalker.glb`. The palette PNGs did not change.
- **Blender argv:** `flock /tmp/rotland-blender.lock blender -b --python tools/blender/characters/build_characters.py -- --only=zombie_stalker` (exit 0, about 65 s). Result: `CHARACTER zombie_stalker: 3418 tris (budget 5000) OK`.
- **Proportions (art choices):** width 0.70, depth 1.00, height 1.12. The dict lives in `stalker_details.PROPORTIONS`, and the VARIANTS entry refers to it so the numbers cannot drift. At 1.12 the figure is about 2.0 m tall (`head_top` 1.80 x 1.12). Say so if that is too tall; lower `height` and the eye spots change with it (see below).
- **Stalker look:** skin `skin_pale`, shirt and jacket and pants `pants_dark` (dark coat), shoes `shoe_dark`, hair `hair_dark` with `hair_style` none, blood `blood_dark`, not hunched, posture forward lean spine -6, chest -5, neck -3, head -4. Details in `stalker_details.py`: sunken eye sockets and cheek hollows (dark paint), raised collar at the neck, hood cap on the crown and back (about 1.2 cm off the skull), long coat to below the knees with a taper. No glow in the glb.
- **EYE_SPOTS source:** the `STALKER_EYES` line from the build log: `0.0252 1.8648 -0.0960 -0.0252 1.8648 -0.0960`. Computed as Blender eye (x, y, z) = (±0.036, 0.096, 1.665) after the proportion scale, then glTF (x, z, -y). The Rust constant and the print match.
- **Lead line needed (NOT applied, `tools/blender/characters/zombie_details.py` is not in this task's Files):** in `zombie_details.py` add `import stalker_details` below `from mathutils import Vector`, and in `add()` add `elif kind == "zombie_stalker": stalker_details.add_stalker_details(mb, look, lm)` after the `zombie_bloater` branch. The committed glb was built WITH this hook (the coat, hood, collar and sockets are in it). Without the lead line, a rebuild of `zombie_stalker` gives a plain zombie body with no stalker details.
- **Rust (`stalker_eyes.rs`):** `EYE_RADIUS` 0.035 m, `GLOW_COLOR` `[255, 40, 40, 0]`, 8-segment fans (one triangle each), normal -Z, bone = the head index passed in (test uses 5, the `head` index in `BONE_NAMES`). Module is private (`mod stalker_eyes;`) because the gate's unused check flags `pub` items with no use. `eye_glow_mesh` is private with `#[allow(dead_code)]` until R61-11 wires the draw call; R61-11 must make it reachable (and may make the module `pub`).
- **Tests:** 7 `stalker_model_` tests (the 6 required, plus `stalker_model_eye_fans_face_forward`, an extra check on the fan normal). Results are in the gate report.
- **Preview pictures:** full look `/home/aymen/.t3/worktrees/rotland-rust/t3-09e7f7e5-fdbb90d6e66519d6/assets/models/_previews/zombie_stalker.png` (rest pose). Zoomed head and torso and a larger full view: `/tmp/claude-stalker-zoom/head_torso2.png` and `/tmp/claude-stalker-zoom/full.png`. Also the contact sheets `zombie_stalker_*.png` in the same folder (gitignored).
- **Known issues:** the hood reads as a dark cap more than a hood. The coat is fairly straight. The eye spots sit 2 mm in front of the sclera; the glow radius (0.035 m) is larger than the eye, so it will look like a red halo. Check in the R61-11 picture. No game run was done (task says only 12 runs the game).
- **No sounds, no light sources, no docs edits, no pack change.**

## Gate report
- date: 2026-12-05
- base: main
- files changed (6): assets/models/characters/zombie_stalker.glb, rotland/src/zombies/mod.rs, rotland/src/zombies/stalker_eyes.rs, tasks/R61-06-stalker-model.md, tools/blender/characters/build_characters.py, tools/blender/characters/stalker_details.py
- tests passed: 2803
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
