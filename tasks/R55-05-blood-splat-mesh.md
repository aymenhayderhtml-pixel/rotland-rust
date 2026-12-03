# R55-05: low-poly ground blood splat mesh & single-batch renderer

Wave 1 (compiles WITHOUT R55-02). Read first: `tasks/R55-common.md` (section D), `rotland/src/explosion_view.rs` (lines 108-128, 314-390), `rotland/src/main.rs` (module list).

Test: blood_splat

Files: rotland/src/blood_marks.rs, tasks/R55-05-blood-splat-mesh.md

## Goal
Create the GPU low-poly dark-red blood splat mesh and single-batch `SkinnedBatch` builder in `rotland/src/blood_marks.rs` so Wave 2 can draw all pooled ground blood marks in 1 draw call while keeping grass green.

## Do
1. `rotland/src/blood_marks.rs` (under 180 lines):
   - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct BloodSplatInstance { pub pos: Vec3, pub normal: Vec3, pub yaw: f32, pub radius: f32 }`
   - `pub struct BloodSplatRenderer { mesh: Option<GpuMesh> }` with `Default` / `pub fn new() -> Self`.
   - `pub fn init(&mut self, device: &wgpu::Device)`: builds the `GpuMesh` once lazily.
   - Pure mesh builder `pub(crate) fn build_splat_vertices() -> Vec<PackVertex>`:
     - Flat irregular 10-lobe splat on the XZ plane (`y = 0.0`, normal `[0.0, 1.0, 0.0]`), center `(0, 0, 0)`, alternating lobe radii between ~`0.52` and `1.0` (10 triangles = 30 vertices, CCW outward facing `+Y`).
     - Dark red vertex colors (`alpha = 255` so lit normally by sun/moon/flashlight and NOT glowing): center `[96, 10, 10, 255]`, outer vertices `[72, 8, 8, 255]` (`// new: DECISIONS 2026-12-03`).
   - Pure transform helper `pub(crate) fn splat_matrix(inst: &BloodSplatInstance, y_offset: f32) -> Mat4`:
     - `let n = if inst.normal.length_squared() > 1e-4 { inst.normal.normalize() } else { Vec3::Y };`
     - `let rot = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(inst.yaw);`
     - `Mat4::from_translation(inst.pos + n * y_offset) * Mat4::from_quat(rot) * Mat4::from_scale(Vec3::new(inst.radius, 1.0, inst.radius))`
   - `pub fn build_batch<'a>(&'a mut self, device: &wgpu::Device, splats: &[BloodSplatInstance], y_offset: f32) -> Option<SkinnedBatch<'a>>`:
     - If `splats.is_empty()`, return `None` (zero work when empty!).
     - Ensure `self.init(device)`.
     - Build ONE `Vec<SkinInstance>` with `SkinInstance::new(splat_matrix(s, y_offset), 0)` (`bone_base = 0` = identity) and return `Some(SkinnedBatch { mesh, instances })`.
2. Inline `#[cfg(test)] mod tests` (prefix `blood_splat_`):
   - `blood_splat_mesh_is_flat_dark_red_ccw_and_non_glowing`: vertex count == 30, every normal is `[0.0, 1.0, 0.0]`, `y == 0.0`, `color[3] == 255`, `color[0] > color[1]` and `color[0] > color[2]` (dark red, non-zero, <= 120), CCW winding (`(p1 - p0).cross(p2 - p0).y > 0.0` for every triangle).
   - `blood_splat_matrix_places_above_sloped_surface`: sloped normal shifts `pos` along normal by `y_offset` and scales XZ by `radius`.

## Do not
- Shared file `rotland/src/main.rs`: add `mod blood_marks;` ONLY to run `tools/gate.sh --task`, then `git checkout -- rotland/src/main.rs` before committing and write `mod blood_marks;` in `## Worker notes`.
- No changes to terrain, ground grass, or save files. No sounds.
