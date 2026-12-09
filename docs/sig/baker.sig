baker/src/bake.rs
pub fn bake_glb(path: &Path, name: String, folder: String) -> Result<Model, String> // Bake a single Blender `.glb` file into a compact GPU-ready `Model`.

baker/src/budget.rs
pub struct FrameBudget { triangles: u64, shadow_triangles: u64, draw_calls: u64 }
pub struct Budgets { frame: FrameBudget, models: HashMap<String, u32> }
Budgets::load(path: &Path) -> Result<Self, String>
pub fn parse_budgets_json(text: &str) -> Result<Budgets, String>
pub fn calculate_folder_cap(current_biggest: usize) -> u32
pub struct ModelBudgetReport { folder: String, model: String, tris: usize, cap: u32, over_budget: bool }
pub fn check_model_budget(folder: &str, model: &str, tris: usize, cap: Option<u32>) -> ModelBudgetReport

baker/src/color.rs
pub fn sample_palette_nearest(img: &gltf::image::Data, u: f32, v: f32, base_color_factor: [f32 // Sample palette image at (u, v) with NEAREST interpolation and multiply by base color factor.
pub fn factor_to_srgb(factor: [f32 // Convert linear base color factor float to sRGB u8 bytes.

baker/src/lib.rs
pub mod bake
pub mod budget
pub mod color
pub mod mesh
pub mod skeleton
pub mod transform

baker/src/main.rs

baker/src/mesh.rs
pub struct ExtractedGeometry { vertices: Vec<PackVertex>, colliders: Vec<ConvexCollider>, bounds_min: [f32; 3], bounds_max: [f32; 3] } // Result of extracting all drawable geometry and collision shapes from a glTF file.
pub fn extract_geometry(doc: &gltf::Document, buffers: &[gltf::buffer::Data], images: &[gltf::image::Data], world_transforms: &[Mat4],) -> ExtractedGeometry // Extract drawable vertices and convex colliders from document meshes.

baker/src/skeleton.rs
pub fn extract_skeleton_and_clips(doc: &gltf::Document, buffers: &[gltf::buffer::Data],) -> (Option<Skeleton>, Vec<Clip>) // Extract skeleton hierarchy and animation clips from glTF document.

baker/src/transform.rs
pub fn compute_world_transforms(doc: &gltf::Document) -> Vec<Mat4> // Compute model-space transformation matrix for every node in the glTF document.
pub fn collect_skeleton_nodes(doc: &gltf::Document) -> HashSet<usize> // Collect node indices that belong to a skeleton or armature.
pub fn extract_markers(doc: &gltf::Document, world_transforms: &[Mat4], skeleton_nodes: &HashSet<usize>,) -> Vec<Marker> // Extract model-space markers from empty nodes (nodes without meshes).
