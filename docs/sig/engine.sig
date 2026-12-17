engine/src/anim.rs
pub struct Rig { order: Vec<usize>, parents: Vec<Option<usize>>, inverse_bind: Vec<Mat4>, rest: Vec<(Vec3, Quat, Vec3)>, names: Vec<String> } // A skeleton prepared for fast sampling: joints in parent-first order and inverse binds as matrices.
Rig::new(skeleton: &Skeleton) -> Self
Rig::joint_count(&self) -> usize
Rig::rest_pose(&self) -> &[(Vec3, Quat, Vec3)] // Returns the skeleton's rest pose as `(translation, rotation, scale)` per joint.
Rig::sample(&self, clip: &Clip, time: f32, out: &mut [Mat4]) // Writes the skin matrices of `clip` at `time` (looped) into `out` (one per joint).
Rig::sample_blend(&self, a: &Clip, time_a: f32, b: &Clip, time_b: f32, weight: f32, out: &mut [Mat4]) // Like `sample`, but mixes two clips: `weight` 0 = all `a`, 1 = all `b` (walk to run by speed, and so on).
Rig::local_pose_into(&self, clip: &Clip, time: f32, out: &mut [(Vec3, Quat, Vec3)]) // Writes each joint's own translation, rotation and scale for `clip` at `time` (looped) into `out`.
Rig::local_pose(&self, clip: &Clip, time: f32) -> Vec<(Vec3, Quat, Vec3)> // Each joint's own translation, rotation and scale for `clip` at `time` (looped).
Rig::skin(&self, local: &[(Vec3, Quat, Vec3)], out: &mut [Mat4]) // Turns a local pose into skin matrices (parents first, then the inverse bind).
Rig::globals(&self, local: &[(Vec3, Quat, Vec3)]) -> Vec<Mat4> // Model-space matrix of every joint for a local pose (parents first). Used by ragdolls (R86).
Rig::skin_from_globals(&self, globals: &[Mat4], out: &mut [Mat4]) // Skin matrices from model-space joint matrices (`globals` times the inverse bind). R86.
Rig::parents(&self) -> &[Option<usize>] // Parent joint index of each joint (None for roots).
Rig::joint_names(&self) -> &[String] // Joint names in rig order.
Rig::joint_index(&self, name: &str) -> Option<usize> // World-space matrix of joint `name` in the pose (for things held in a hand: weapons, the flashlight).
Rig::joint_model_matrix(&self, skin: &[Mat4], j: usize) -> Mat4 // Model-space transform of joint `j` given skin matrices from `sample`: skin * bind.

engine/src/app.rs

engine/src/app/display.rs
pub struct DisplayRequest { render_scale: f32, vsync: bool } // Request from the game to change dynamic display settings (render scale and vsync).
DisplayRequest::new(render_scale: f32, vsync: bool) -> Self
pub struct DisplayChange { new_scale: Option<f32>, new_vsync: Option<bool> } // Detected changes to display settings to be applied by the engine.
pub fn check_display_change(args: &EngineArgs, current_scale: f32, current_vsync: bool, req: Option<DisplayRequest>,) -> Option<DisplayChange> // Checks if the game requested display settings changes that differ from the current state,

engine/src/app/frame.rs

engine/src/app/game_trait.rs
pub trait Game: 'static // What the game crate plugs into the engine. The engine owns the window, GPU, frame image,
Game::init(&mut self, gpu: &Gpu, args: &EngineArgs)
Game::update(&mut self, input: &Input, dt: f32)
Game::script_input(&mut self, _input: &mut Input, _dt: f32)
Game::render(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder)
Game::stats(&self) -> GameStats
Game::screenshot_request(&mut self) -> Option<PathBuf>
Game::should_quit(&self) -> bool
Game::upscale_stops(&self) -> f32
Game::cursor_grab(&self) -> Option<bool>
Game::ui(&mut self, _ctx: &egui::Context)
Game::display(&self) -> Option<DisplayRequest>

engine/src/app/runner.rs
pub fn run<G: Game>(game: G, title: &str, args: EngineArgs) // Opens the window and runs the game until it quits, the window is closed, or a command-line limit is hit.

engine/src/blit.rs
pub struct Blit { pipeline: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, sampler: wgpu::Sampler, bind: wgpu::BindGroup } // Copies the frame image onto the window with a linear stretch (one full-screen triangle).
Blit::new(gpu: &Gpu, target: &FrameTarget) -> Self
Blit::retarget(&mut self, device: &wgpu::Device, target: &FrameTarget) // Call after the frame target was re-created (window resized, render scale changed).
Blit::draw(&self, encoder: &mut wgpu::CommandEncoder, window_view: &wgpu::TextureView)

engine/src/capture.rs
pub fn save_png(device: &wgpu::Device, queue: &wgpu::Queue, target: &FrameTarget, path: &Path) -> Result<(), String> // Reads the frame image back from the GPU and writes it as a PNG. Blocks until the GPU is done

engine/src/cli.rs
pub struct EngineArgs { shot: Option<PathBuf>, shot_frame: u64, frames: Option<u64>, seconds: Option<f32>, warmup: f32, stats: Option<PathBuf>, bench: Option<PathBuf>, spikes: Option<PathBuf>, width: u32, height: u32, scale: f32, vsync: bool, fixed_dt: Option<f32>, water_test: bool, all: Vec<String> }
EngineArgs::from_env() -> Self
EngineArgs::parse(all: Vec<String>) -> Self
EngineArgs::value(&self, key: &str) -> Option<&str> // The value of a game option such as `--scene=forest`, if given.
EngineArgs::flag(&self, key: &str) -> bool

engine/src/gpu.rs
pub struct Gpu { surface: wgpu::Surface<'static>, device: wgpu::Device, queue: wgpu::Queue, config: wgpu::SurfaceConfiguration, adapter_info: wgpu::AdapterInfo, window: Arc<Window>, supported_present_modes: Vec<wgpu::PresentMode> } // The GPU connection: device, queue and the window's swapchain. The depth buffer lives in FrameTarget.
pub const DEPTH_FORMAT: wgpu::TextureFormat
Gpu::new(window: Arc<Window>, vsync: bool) -> Self // Vulkan only: the owner's laptop (Intel UHD, Mesa) is the one target.
Gpu::choose_present_mode(modes: &[wgpu::PresentMode], vsync: bool) -> wgpu::PresentMode // Selects the appropriate present mode based on requested vsync state and adapter capabilities.
Gpu::set_vsync(&mut self, vsync: bool) // Updates the surface present mode for vsync if it changed and reconfigures the surface.
Gpu::resize(&mut self, width: u32, height: u32)

engine/src/gpu_timing.rs
pub struct PassTime { label: String, ms: f64 } // One timed scope: its label and GPU milliseconds.
pub struct Averages { sums: BTreeMap<String, (f64, u32)>, latest: Vec<PassTime> } // Running averages of the per-frame pass times. Pure logic, unit-tested.
Averages::add_frame(&mut self, frame: &[PassTime]) // Adds one finished frame: it becomes `latest` and counts in the averages.
Averages::latest(&self) -> &[PassTime]
Averages::averages(&self) -> Vec<PassTime> // Mean ms per label over all frames added so far, sorted by label.
Averages::frames(&self) -> u32
pub const FEATURE_ON: bool // True when this build was made with the `gpu-profiler` feature (timing may still be off if the GPU lacks timestamps).
pub struct State { profiler: GpuProfiler, period: f32, averages: Averages, latest_nested: Vec<PassTime> }
pub static STATE: Mutex<Option<State>>
pub fn init(device: &wgpu::Device, queue: &wgpu::Queue)
pub fn begin(encoder: &mut wgpu::CommandEncoder, label: &str) -> Mark
pub fn end(encoder: &mut wgpu::CommandEncoder, mark: Mark)
pub fn resolve(encoder: &mut wgpu::CommandEncoder)
pub fn end_frame() // Call after the frame's encoder is submitted; then collects any finished frames.
pub fn snapshot() -> (Vec<PassTime>, Vec<PassTime>)
pub fn begin(encoder: &mut wgpu::CommandEncoder, label: &str) -> Mark // Starts timing one pass or step. Does nothing without the feature.
pub fn begin(encoder: &mut wgpu::CommandEncoder, label: &str) -> Mark
pub fn end(encoder: &mut wgpu::CommandEncoder, mark: Mark) // Stops the timing started by `begin`.
pub fn end(encoder: &mut wgpu::CommandEncoder, mark: Mark)
pub fn init(device: &wgpu::Device, queue: &wgpu::Queue) // Creates the profiler if the device allows timestamps. Call once after the device exists.
pub fn init(device: &wgpu::Device, queue: &wgpu::Queue)
pub fn resolve(encoder: &mut wgpu::CommandEncoder) // The frame's encoder, before it is finished: writes the timestamps out.
pub fn resolve(encoder: &mut wgpu::CommandEncoder)
pub fn end_frame() // After the frame is submitted: collects finished frames.
pub fn end_frame()
pub fn snapshot() -> (Vec<PassTime>, Vec<PassTime>) // (latest frame, averages since start). Both empty without the feature or timestamp support.
pub fn snapshot() -> (Vec<PassTime>, Vec<PassTime>)

engine/src/input.rs
pub enum ScriptedPointer { Move, Button } // One scripted pointer step for the UI (rotctl `click`). `x`, `y` are window pixels (as `shot` pictures).
pub struct Input { held: HashSet<KeyCode>, pressed: HashSet<KeyCode>, mouse_held: HashSet<MouseButton>, mouse_pressed: HashSet<MouseButton>, mouse_delta: (f32, f32), wheel: f32, scripted_held: HashSet<KeyCode>, scripted_pressed: HashSet<KeyCode>, scripted_mouse: HashSet<MouseButton>, scripted_mouse_pressed: HashSet<MouseButton>, scripted_pointer: Vec<ScriptedPointer> } // Keyboard and mouse state for one frame. Keys are physical (the same place on any keyboard layout).
Input::held(&self, key: KeyCode) -> bool
Input::pressed(&self, key: KeyCode) -> bool // True only on the frame the key went down.
Input::pressed_keys(&self) -> Vec<KeyCode> // The keys that went down this frame (key rebinding waits for one).
Input::script_hold(&mut self, key: KeyCode, down: bool) // SCRIPTED RUNS ONLY (`--horse=tame|home`): holds or releases a key as if the player did.
Input::script_press(&mut self, key: KeyCode) // SCRIPTED RUNS ONLY: a single key press for this frame, as a real key press gives.
Input::script_release_all(&mut self) // SCRIPTED RUNS ONLY: releases every scripted key (the run's last frame).
Input::mouse_held(&self, button: MouseButton) -> bool
Input::mouse_pressed(&self, button: MouseButton) -> bool
Input::script_mouse(&mut self, button: MouseButton, down: bool) // SCRIPTED RUNS ONLY (rotctl): holds or releases a mouse button, as the player would.
Input::script_pointer(&mut self, step: ScriptedPointer) // SCRIPTED RUNS ONLY (rotctl): queues a pointer move or button edge for egui this frame.
Input::take_scripted_pointer(&mut self) -> Vec<ScriptedPointer> // The pointer steps queued since the last call (the UI pass takes them once per frame).

engine/src/lib.rs
pub mod anim
pub mod blit
pub mod app
pub mod capture
pub mod cli
pub mod gpu
pub mod gpu_timing
pub mod input
pub mod render
pub mod stats
pub mod target
pub mod timing
pub mod timing_totals
pub mod ui

engine/src/render/bloom.rs
pub struct BloomPass { down: wgpu::RenderPipeline, blur_h: wgpu::RenderPipeline, blur_v: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, sampler: wgpu::Sampler, uniform: wgpu::Buffer } // The three glow passes: bright cut, horizontal blur, vertical blur.
BloomPass::new(device: &wgpu::Device) -> Self
BloomPass::run(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, threshold: f32) // Runs the three passes: scene -> bloom_a (bright part), -> bloom_b (blur across), -> bloom_a (blur down).

engine/src/render/camera.rs
pub struct Camera { position: Vec3, yaw: f32, pitch: f32, fov_y_deg: f32, near: f32 } // A first-person style camera: position plus yaw/pitch. Yaw 0 looks toward -Z (Godot's forward).
Camera::forward(&self) -> Vec3
Camera::look_at(&mut self, target: Vec3) // Points the camera from its position at `target`.
Camera::view(&self) -> Mat4 // Right-handed view matrix (camera looks down its -Z), written out so it never depends on library naming.
Camera::projection(&self, aspect: f32) -> Mat4 // Reverse-Z infinite projection: depth 1 at the near plane, 0 at infinity. Far more depth precision
Camera::view_proj(&self, aspect: f32) -> Mat4
pub fn view_matrix(eye: Vec3, forward: Vec3) -> Mat4 // Right-handed view matrix looking from `eye` along `forward` (the shadow camera uses it too).
pub fn ortho(half_width: f32, half_height: f32, near: f32, far: f32) -> Mat4 // Orthographic projection with wgpu's 0..1 depth (0 at `near`, 1 at `far`).

engine/src/render/curves.rs
pub enum Curve { Filmic, Aces, Agx } // The look chosen in `data/post_look.json`.
Curve::parse(name: &str) -> Option<Curve> // Parses the name in the data file (`filmic`, `aces`, `agx`), ignoring case.
Curve::index(self) -> f32 // The number the shader switches on (`post.look.x`).
Curve::key(self) -> &'static str // The name used in the data file and the F1 panel.
pub fn filmic(c: f32) -> f32 // CPU copy of the shader's `filmic` with white = 1 (linear in, linear out, before the sRGB step).
pub fn mul3(m: &[[f32 // Row-major 3x3 matrix times a vector.
pub fn inverse3(m: &[[f32 // Inverse of a row-major 3x3 matrix, or `None` when it is singular.
pub const ACES_IN: [[f32 // ACES input colour matrix (linear sRGB -> the fit's working space).
pub const ACES_OUT: [[f32 // ACES output colour matrix (back to linear sRGB).
pub fn aces_fitted(rgb: [f32 // ACES fitted on one colour: input matrix, exposure, fitted curve, output matrix, clamp to 0..1.
pub const AGX_INSET: [[f32 // AgX inset matrix (linear sRGB -> AgX working space). Its inverse is the outset matrix.
pub const AGX_MIN_EV: f32 // log2 exposure range AgX maps onto 0..1 (from the AgX description).
pub const AGX_MAX_EV: f32
pub fn agx_outset() -> [[f32 // AgX outset matrix: the inverse of the inset, computed here (falls back to identity if singular).
pub fn agx_sigmoid(x: f32) -> f32 // The 6th-order sigmoid that maps the 0..1 log value to a display value (AgX polynomial).
pub fn agx(rgb: [f32 // AgX on one colour: inset, log2 encode to 0..1, sigmoid, outset, clamp, then the power 2.2 that

engine/src/render/frustum.rs
pub struct Frustum { planes: [Vec4; 6] } // The six planes of the camera's view, for skipping meshes that are off screen.
Frustum::from_view_proj(m: &Mat4) -> Self // Planes from a view-projection matrix with wgpu's 0..1 depth range (works for reverse-Z too;
Frustum::intersects_aabb(&self, min: Vec3, max: Vec3) -> bool // False only when the box is fully outside one plane.
pub fn aabb_distance_sq(point: Vec3, min: Vec3, max: Vec3) -> f32 // Squared distance from `point` to the nearest point of the box `min..max` (0 inside).

engine/src/render/fullscreen.rs
pub fn module(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule // Builds a shader module from WGSL source.
pub fn pipeline(device: &wgpu::Device, label: &str, layout: &wgpu::PipelineLayout, module: &wgpu::ShaderModule, fragment: &str, format: wgpu::TextureFormat,) -> wgpu::RenderPipeline // A render pipeline that draws the full-screen triangle with `vs` and the fragment entry `fragment`
pub fn begin<'a>(encoder: &'a mut wgpu::CommandEncoder, label: &str, view: &wgpu::TextureView) -> wgpu::RenderPass<'a> // Begins a pass that writes all of `view` (cleared first; the triangle covers every pixel anyway).
pub fn linear_sampler(device: &wgpu::Device) -> wgpu::Sampler // Linear filtering sampler, clamped at the edges (used for the glow and the blur).
pub fn texture_entry(binding: u32, filterable: bool) -> wgpu::BindGroupLayoutEntry // A 2D float texture entry (filterable or not) for a fragment shader.
pub fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry // A small uniform buffer entry for a fragment shader.
pub fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry // A filtering sampler entry for a fragment shader.

engine/src/render/fxaa.rs
pub struct FxaaUniform { params: [f32; 4] } // The FXAA settings uniform: `x` absolute edge threshold, `y` relative threshold, `z` blend.
pub struct FxaaPass { pipeline: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, uniform: wgpu::Buffer }
FxaaPass::new(device: &wgpu::Device) -> Self
FxaaPass::draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, params: FxaaUniform) // Reads `target.ldr` and writes `target.color`.

engine/src/render/lit.rs
pub fn srgb_to_linear(c: Vec3) -> Vec3
pub const MAX_LAMPS: usize // R76: most small lights the shader reads (campfires, street lamps, burning cars).
pub struct DrawItem<'a> { mesh: &'a GpuMesh, lod: u8, offset: Vec3, fog_scale: f32, baked: Option<[f32; 3]> } // One mesh to draw this frame, placed at `offset` (for chunks: the chunk origin).
pub struct FrameCounts { draws: u32, triangles: u64, shadow_draws: u32, shadow_triangles: u64 } // Counts of the last frame, for the stats JSON.
pub struct LitRenderer { layouts: Layouts, pipes: Pipelines, scene_buf: wgpu::Buffer, lamp_buf: wgpu::Buffer, lamp_grid_buf: wgpu::Buffer, scene_bind: wgpu::BindGroup, scene_shadow_bind: wgpu::BindGroup, draw_buf: wgpu::Buffer, draw_bind: wgpu::BindGroup, bones: GrowBuffer, bones_bind: wgpu::BindGroup, instances: GrowBuffer, shadow: ShadowMap, offsets_scratch: Vec<u8>, visible_scratch: Vec<usize>, instances_scratch: Vec<SkinInstance>, normal_ranges: Vec<(usize, u32, u32)>, fade_ranges: Vec<(usize, u32, u32)>, shadows: ShadowSettings, last: FrameCounts } // Draws the world into the frame target: sun shadow map, lit meshes, skinned instances, sky.
LitRenderer::new(gpu: &Gpu) -> Self
LitRenderer::with_shadows(gpu: &Gpu, shadows: ShadowSettings) -> Self
LitRenderer::draw(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, light: &Lighting, items: &[DrawItem], instanced: &[SkinnedBatch], shadow_instanced: &[SkinnedBatch], bones: &[Mat4],) // Draws one frame of the world. `items` are static meshes (culled here). `instanced` are the batches

engine/src/render/lit/lamp_grid.rs

engine/src/render/lit/record.rs

engine/src/render/lit/types.rs
pub struct Lighting { sun_toward: Vec3, sun_energy: f32, sun_color: Vec3, sky_top: Vec3, sky_horizon: Vec3, ground_horizon: Vec3, ground_bottom: Vec3, ambient_energy: f32, fog_begin: f32, fog_end: f32, fog_density: f32, fog_color: Vec3, moon_toward: Vec3, moon_energy: f32, moon_color: Vec3, spots: [Option<SpotLight>; 3], sky_strength: f32, wind: [f32; 4], wind2: [f32; 4], wetness: f32, snow: f32, lamps: [Option<SpotLight>; MAX_LAMPS] } // The light and fog of one moment of the day. Colours are sRGB like in the Godot scene files;
pub struct SpotLight { position: Vec3, direction: Vec3, range: f32, angle_deg: f32, color: Vec3, energy: f32 } // A cone of light from a point, like Godot's SpotLight3D. Colour is sRGB.
pub struct SpotLightUniform { pos: [f32; 4], dir: [f32; 4], color: [f32; 4] }

engine/src/render/lit/uniforms.rs

engine/src/render/mesh.rs
pub const COLOR_VERTEX_LAYOUT: wgpu::VertexBufferLayout<'static> // GPU layout of ColorVertex (32 bytes: position, normal, sRGB colour, bone + padding).
pub struct GpuMesh { vertices: wgpu::Buffer, vertex_count: u32, indices: wgpu::Buffer, index_count: u32, lods: Vec<(u32, u32)>, index_format: wgpu::IndexFormat, min: glam::Vec3, max: glam::Vec3 } // A mesh living on the GPU, drawn through an index buffer. The vertices are de-duplicated on
pub fn index_vertices(src: &[ColorVertex]) -> (Vec<ColorVertex>, Vec<u32>) // Merges vertices that share position (exact bits), colour and bone. Returns the unique vertices
GpuMesh::lod_range(&self, lod: u8) -> std::ops::Range<u32> // The index range to draw for a level. A level the mesh does not have uses its farthest one.
GpuMesh::new(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self // A mesh with only its full level (triangles reordered for the vertex cache). Ground, props and
GpuMesh::new_quick(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self // A mesh built as fast as possible (plain 0..n indices, no merging or reordering), for big meshes
GpuMesh::new_with_lods(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self // A mesh with automatic far levels (`data/mesh_lod.json`), for characters drawn by distance.
GpuMesh::new_prop(device: &wgpu::Device, label: &str, vertices: &[ColorVertex]) -> Self // Like `new_with_lods` for props: the far levels may also drop tiny loose parts (v3.2).

engine/src/render/mesh_lod.rs
pub struct MeshLodConfig { lod1_ratio: f32, lod2_ratio: f32, target_error: f32, min_triangles: usize, min_saving: f32 } // The settings of `data/mesh_lod.json` that the mesh builder reads (other keys are for the game).
pub fn config() -> &'static MeshLodConfig // The settings from `data/mesh_lod.json`, read once.
pub fn cache_order(vertices: &[ColorVertex], indices: &[u32]) -> Vec<u32> // Level 0 only: the same triangles, reordered for the GPU vertex cache.
pub fn build_levels(vertices: &[ColorVertex], indices: &[u32], cfg: &MeshLodConfig, drop_loose: bool) -> Vec<Vec<u32>> // Builds the index levels of a mesh. Level 0 is the full mesh with its triangles reordered for the
pub fn pack_levels(levels: &[Vec<u32>]) -> (Vec<u32>, Vec<(u32, u32)>) // Joins the levels into one index list. Returns the list and `(start, count)` of each level in it.

engine/src/render/mod.rs
pub mod bloom
pub mod camera
pub mod curves
pub mod fullscreen
pub mod fxaa
pub mod frustum
pub mod lit
pub mod mesh
pub mod mesh_lod
pub mod particles
pub mod pipelines
pub mod post
pub mod shadow
pub mod skinned
pub mod upscale
pub mod sky
pub mod water
pub mod weather

engine/src/render/particles.rs
pub const MAX_INSTANCES: usize // Most particle instances drawn in one frame (both lists together). Game budgets stay below it.
pub struct ParticleVertex { pos: [f32; 3], size: f32, color: [f32; 4] } // One particle as the GPU reads it: centre, size in metres, colour (linear RGBA).
pub struct ParticleCamera { view_proj: Mat4, right: Vec3, up: Vec3 } // Camera values the particle billboards need: the view-projection and the camera's right and up.
pub struct ParticleRenderer { alpha_pipeline: wgpu::RenderPipeline, add_pipeline: wgpu::RenderPipeline, bind_group: wgpu::BindGroup, uniform_buf: wgpu::Buffer, quad_buf: wgpu::Buffer, instance_buf: wgpu::Buffer } // Draws the particles of one frame.
ParticleRenderer::new(gpu: &Gpu, format: wgpu::TextureFormat, depth_format: wgpu::TextureFormat) -> Self // Builds both pipelines and the buffers once.
ParticleRenderer::draw(&self, pass: &mut wgpu::RenderPass<'_>, queue: &wgpu::Queue, cam: ParticleCamera, alpha: &[ParticleVertex], additive: &[ParticleVertex],) // Records the particles into an already-begun pass. `alpha` (smoke, dust) and `additive`

engine/src/render/pipelines.rs
pub struct Layouts { scene: wgpu::BindGroupLayout, scene_uniform: wgpu::BindGroupLayout, draw: wgpu::BindGroupLayout, bones: wgpu::BindGroupLayout }
pub struct Pipelines { sky: wgpu::RenderPipeline, mesh: wgpu::RenderPipeline, skinned: wgpu::RenderPipeline, skinned_fade: wgpu::RenderPipeline, depth_mesh: wgpu::RenderPipeline, depth_skinned: wgpu::RenderPipeline, shadow_mesh: wgpu::RenderPipeline, shadow_skinned: wgpu::RenderPipeline }
Layouts::new(device: &wgpu::Device) -> Self
pub fn depth_state(format: wgpu::TextureFormat, write: bool, compare: wgpu::CompareFunction, bias: wgpu::DepthBiasState) -> wgpu::DepthStencilState
Pipelines::new(device: &wgpu::Device, module: &wgpu::ShaderModule, l: &Layouts) -> Self

engine/src/render/post.rs
pub struct PostParams { nvg: [f32; 4], nvg_tint: [f32; 4], look: [f32; 4], inset: [[f32; 4]; 3], outset: [[f32; 4]; 3] } // Per-frame settings for the post pass. Night vision is off when `nvg[0]` is 0.
PostParams::night_vision(strength: f32, gain: f32, noise: f32, time: f32, tint: [f32 // Night vision on at `strength` (0..1). Other values come from the boosts data file.
PostParams::with_curve(mut self, curve: Curve, exposure: f32) -> Self // The same parameters with the tone curve and its exposure set (from `data/post_look.json`).
pub struct Glow { threshold: f32, strength: f32 } // The glow settings for one frame: bright cut and strength (both from `data/post_look.json`).
pub struct PostOptions { glow: Option<Glow>, fxaa: Option<FxaaUniform> } // What the frame's post work includes. `glow: None` skips the glow passes (Low preset);
pub struct PostPass { pipeline: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, pipeline_layout: wgpu::PipelineLayout, uniform: wgpu::Buffer, sampler: wgpu::Sampler, glow: BloomPass, fxaa: FxaaPass } // The pass itself: one pipeline, one uniform buffer, plus the glow and edge passes. Build it once.
PostPass::new(device: &wgpu::Device) -> Self
PostPass::reload(&mut self, device: &wgpu::Device, source: &str) -> Result<(), String> // Hot reload (R73): builds the pass again from `source` (the shader text). If the new text does
PostPass::draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, params: &PostParams, options: &PostOptions) // Runs the frame's post work: glow (if on), the curve into `target.color` (or `target.ldr` when

engine/src/render/shadow.rs
pub const SHADOW_FORMAT: wgpu::TextureFormat
pub struct ShadowSettings { enabled: bool, size: u32, distance: f32 } // How the sun shadow is set up. 50 m, 1024 px.
pub struct ShadowMap { view: wgpu::TextureView, sampler: wgpu::Sampler, size: u32 }
ShadowMap::new(device: &wgpu::Device, size: u32) -> Self
pub fn light_view_proj(camera: &Camera, sun_toward: Vec3, settings: &ShadowSettings) -> Mat4 // The sun's view-projection: a box `distance` wide around the area in front of the camera,

engine/src/render/skinned.rs
pub struct SkinInstance { model: [[f32; 4]; 4], bone_base: u32, _pad: [u32; 3] } // Per-instance data of a skinned draw: world matrix and the index of this instance's first joint.
SkinInstance::new(model: Mat4, bone_base: u32) -> Self
SkinInstance::with_fade(model: Mat4, bone_base: u32, fade: f32, complementary: bool) -> Self
SkinInstance::fade(&self) -> (f32, bool)
SkinInstance::is_fading(&self) -> bool // Returns true if this instance is inside an LOD cross-fade band (requires dither discard).
SkinInstance::with_hit_flash(mut self, amount: f32) -> Self
SkinInstance::with_sway(mut self, amount: f32) -> Self // Wind sway weight (R75): 0 = still, 1 = the full sway of `data/wind.json`. Grass, bushes and
SkinInstance::sway(&self) -> f32
pub struct SkinnedBatch<'a> { mesh: &'a GpuMesh, instances: Vec<SkinInstance>, lod: u8 } // All instances of one skinned model for this frame: drawn with one instanced draw call.
SkinnedBatch<'a>::new(mesh: &'a GpuMesh, instances: Vec<SkinInstance>) -> Self // A batch at full detail (level 0).
SkinnedBatch<'a>::with_lod(mut self, lod: u8) -> Self
pub fn split_instances(instances: &[SkinInstance]) -> (Vec<SkinInstance>, Vec<SkinInstance>) // Pure helper: splits a list of instances into normal (fade 1.0, non-complementary) and fading.
pub fn split_batches<'a>(batches: &[SkinnedBatch<'a>],) -> (Vec<SkinnedBatch<'a>>, Vec<SkinnedBatch<'a>>) // Pure helper: splits instanced batches into normal (fade 1.0) and fading batches.
GrowBuffer::new(device: &wgpu::Device, label: &'static str, usage: wgpu::BufferUsages, size: u64) -> Self
GrowBuffer::write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &[u8]) -> bool // Uploads `data`; returns true when the buffer was replaced (bind groups using it must be rebuilt).

engine/src/render/sky.rs
pub struct SkyParams { cover: f32, softness: f32, scale: f32, max_alpha: f32, wind_offset: [f32; 2], sunlit_color: [f32; 3], shadow_color: [f32; 3], sun_dir: [f32; 3], camera_pos: [f32; 3], stars: [f32; 4], star_tint: [f32; 4] } // Per-frame parameters for [`SkyRenderer`].
pub struct SkyRenderer { pipeline: wgpu::RenderPipeline, bind_group: wgpu::BindGroup, uniform_buf: wgpu::Buffer } // Renders procedural low-poly clouds onto sky pixels in one draw call.
SkyRenderer::new(gpu: &Gpu, format: wgpu::TextureFormat, depth_format: wgpu::TextureFormat) -> Self // Creates the cloud pipeline and uniform buffer for `format` and `depth_format`.
SkyRenderer::draw(&self, pass: &mut wgpu::RenderPass, queue: &wgpu::Queue, view_proj: Mat4, params: &SkyParams,) // Draws clouds in a single full-screen triangle draw call into an active render pass.

engine/src/render/upscale.rs
pub struct UpscaleUniform { src_size: [f32; 4], sharp: [f32; 4] } // The uniform both passes read: source and output sizes in texels, and the sharpness weight.
UpscaleUniform::new(src: (u32, u32), out: (u32, u32), sharpness_stops: f32) -> Self
pub fn sharpness_weight(stops: f32) -> f32 // Sharpness in stops (0 = sharpest, larger = softer) to the weight the sharpen pass multiplies by.
pub struct Upscaler { easu: wgpu::RenderPipeline, rcas: wgpu::RenderPipeline, layout: wgpu::BindGroupLayout, easu_uniform: wgpu::Buffer, rcas_uniform: wgpu::Buffer }
Upscaler::new(device: &wgpu::Device) -> Self
Upscaler::draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, sharpness_stops: f32) // Runs both passes when the frame is smaller than the window; does nothing otherwise.

engine/src/render/water.rs

engine/src/render/water/cache.rs

engine/src/render/water/depth_copy.rs

engine/src/render/water/patch.rs
pub struct WaterPatch { min: Vec2, max: Vec2, level: f32 } // One horizontal rectangular water surface patch.
WaterPatch::new(min: Vec2, max: Vec2, level: f32) -> Self
pub struct WaterStyle { shallow_color: [f32; 4], deep_color: [f32; 4], wave_amplitude: f32, wave_frequency: f32, wave_speed: f32, specular_strength: f32, specular_power: f32, fresnel_power: f32 } // Visual and wave parameters for the water surface.
pub struct WaterVertex { position: [f32; 3], flow: [f32; 2] } // Per-vertex data for water surfaces (`position` + horizontal `flow` direction).
WaterVertex::still(pos: Vec3) -> Self
WaterVertex::with_flow(pos: Vec3, flow: Vec2) -> Self
pub fn build_water_grid(patch: &WaterPatch) -> Vec<Vec3> // Builds a non-indexed triangle list for a 4 m cell grid over the patch.
pub fn water_patch_visible(frustum: &Frustum, patch: &WaterPatch, wave_amplitude: f32) -> bool // Returns true if the water patch intersects the camera frustum.

engine/src/render/water/renderer.rs
pub struct WaterRenderer { pipeline: wgpu::RenderPipeline, bind_group_layout: wgpu::BindGroupLayout, uniform_buf: wgpu::Buffer, depth_copy: Option<DepthCopy>, cache: HashMap<PatchKey, CachedMesh>, custom_cache: HashMap<u64, CachedMesh>, style: WaterStyle } // Renders water surfaces with alpha blending and depth testing (depth write disabled).
WaterRenderer::new(gpu: &Gpu) -> Self
WaterRenderer::with_style(gpu: &Gpu, style: WaterStyle) -> Self
WaterRenderer::draw(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, light: &Lighting, time: f32, patches: &[WaterPatch],) // Draws all visible water patches in a separate pass after the opaque scene.
WaterRenderer::draw_all(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, light: &Lighting, time: f32, patches: &[WaterPatch], custom_mesh: Option<(u64, (Vec3, Vec3), &[Vec3])>,) // Draws all visible water patches and an optional custom water mesh (still water) in a single pass.
WaterRenderer::draw_all_with_flow(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, light: &Lighting, time: f32, patches: &[WaterPatch], custom_mesh: Option<(u64, (Vec3, Vec3), &[WaterVertex])>,) // Draws all visible water patches and an optional custom water mesh with per-vertex flow vectors.

engine/src/render/water/uniforms.rs

engine/src/render/weather.rs
pub const KIND_RAIN: u32 // Weather kind indices for `WeatherParams::kind_index` (shared names: 1 rain .. 3 sandstorm).
pub const KIND_SNOW: u32 // Snow: soft round flakes with a little sideways sway.
pub const KIND_SANDSTORM: u32 // Sandstorm: larger faint almost-horizontal blobs hugging the box bottom.
pub const MAX_PARTICLES: u32 // Maximum particle instances (N), made once as instanced quads.
pub struct WeatherParams { kind_index: u32, intensity: f32, wind: [f32; 2], tint: [f32; 3], camera_pos: [f32; 3], time: f32 } // Per-frame weather render input. `kind_index` is one of the `KIND_*` consts; `tint` is the
pub struct WeatherRenderer { pipeline: wgpu::RenderPipeline, bind_group: wgpu::BindGroup, uniform_buf: wgpu::Buffer, quad_buf: wgpu::Buffer } // Renders rain / snow / sandstorm particles over the lit scene.
WeatherRenderer::new(gpu: &Gpu, format: wgpu::TextureFormat, depth_format: wgpu::TextureFormat) -> Self // Builds the pipeline, the uniform buffer and the static quad buffer (all once).
WeatherRenderer::instance_count(kind_index: u32, intensity: f32) -> u32 // Instances to draw this frame: `N x intensity x density_factor`, 0 for clear, fog and
WeatherRenderer::draw(&mut self, pass: &mut wgpu::RenderPass<'_>, queue: &wgpu::Queue, view_proj: Mat4, params: &WeatherParams,) // Records the weather into an already-begun render pass. Call it every frame after the

engine/src/stats.rs
pub struct FrameStats { frame_ms: Vec<f64> } // Frame times of one run, summarised the same way as the Godot benchmark JSON (so the two can be compared).
pub struct StatsSummary { frames: usize, avg_fps: f64, p50_frame_ms: f64, p95_frame_ms: f64, p99_frame_ms: f64, worst1_percent_fps: f64 }
FrameStats::push(&mut self, ms: f64)
FrameStats::summary(&self) -> StatsSummary

engine/src/target.rs
pub struct FrameTarget { color_texture: wgpu::Texture, depth_texture: wgpu::Texture, scene_texture: wgpu::Texture, ldr_texture: wgpu::Texture, bloom_a_texture: wgpu::Texture, bloom_b_texture: wgpu::Texture, color: wgpu::TextureView, scene: wgpu::TextureView, depth: wgpu::TextureView, ldr: wgpu::TextureView, bloom_a: wgpu::TextureView, bloom_b: wgpu::TextureView, upscale: Option<UpscaleImages>, width: u32, height: u32, out_width: u32, out_height: u32 } // The image the game draws into. It can be smaller than the window (render scale). When it is
pub struct UpscaleImages { easu_texture: wgpu::Texture, easu: wgpu::TextureView, out_texture: wgpu::Texture, out: wgpu::TextureView } // The two window-size images of the upscale: `easu` (first pass) and `out` (sharpened, drawn on).
pub const COLOR_FORMAT: wgpu::TextureFormat
pub const SCENE_FORMAT: wgpu::TextureFormat // Linear HDR format for the 3D passes (R73): values above 1 are kept until the post pass.
pub const BLOOM_DIVISOR: u32 // The glow images are a quarter of the frame size (R74): cheap on the integrated graphics.
pub fn needs_upscale(render: (u32, u32), out: (u32, u32)) -> bool // True when the frame must be upscaled to reach the window size (render size below window size).
FrameTarget::new(device: &wgpu::Device, width: u32, height: u32) -> Self // A target at window size (no upscale).
FrameTarget::new_scaled(device: &wgpu::Device, width: u32, height: u32, out_width: u32, out_height: u32) -> Self // A target drawn at `width` x `height`, shown at `out_width` x `out_height` (R75 upscale).
FrameTarget::aspect(&self) -> f32
FrameTarget::bloom_size(&self) -> (u32, u32) // Size of the glow images (quarter of the frame).
FrameTarget::out_size(&self) -> (u32, u32) // Window size of the image the HUD is drawn on and the window shows: (width, height).
FrameTarget::out_view(&self) -> &wgpu::TextureView // The image the HUD is drawn on and the blit shows (window size).
FrameTarget::out_texture(&self) -> &wgpu::Texture // The texture behind `out_view`, for screenshots.

engine/src/timing.rs
pub fn set_fps(fps: f32) // Records the FPS figure refreshed once a second.
pub fn fps() -> f32 // The last FPS figure (0 until the first second has passed).
pub struct FrameTimer { last: Instant, window_start: Instant, frames: u32, fps: f32 } // Frame timer: delta time for the game, and an FPS figure refreshed once a second.
FrameTimer::new() -> Self
FrameTimer::tick(&mut self) -> (f32, bool) // Seconds since the last call (capped so a long stall does not explode the simulation),
pub struct FramePhases { input: f64, world_streaming: f64, physics: f64, zombies_actors: f64, camp: f64, ui_egui: f64, render_submit: f64, gpu_wait_present: f64, render: f64, update_all: f64, surface_acquire: f64, world_streaming_alias: f64, zombies_actors_alias: f64, ui_egui_alias: f64, render_submit_alias: f64, gpu_wait_present_alias: f64 }
FramePhases::record_phase(&mut self, phase: &str, ms: f64)
pub struct FrameEvents { new_chunks: u32, new_pipelines: u32, new_meshes: u32, saves_written: u32 }
FrameEvents::count(&mut self, event: &str)
pub struct SpikeRecord { frame: u64, total_ms: f64, work_ms: f64, since_last_ms: f64, phases: FramePhases, events: FrameEvents }
pub fn init_spike_recorder(path: Option<&Path>)
pub fn start_frame()
pub fn mark_render_start()
pub fn mark_render_draw()
pub fn record_phase(phase: &str, ms: f64)
pub fn count_event(event: &str)
pub fn count_new_chunk()
pub fn count_new_pipeline()
pub fn count_new_mesh()
pub fn count_save_written()
pub fn finish_frame(frame: u64, dt_ms: f64) -> Option<SpikeRecord>
pub struct PhaseScope { phase: &'static str, start: Instant }
PhaseScope::new(phase: &'static str) -> Self

engine/src/timing_totals.rs
pub fn frame_started() // One frame has started (the divisor of the averages).
pub fn add_phase(phase: &str, ms: f64) // Adds `ms` to a named phase.
pub fn cumulative_phase_averages_ms() -> BTreeMap<String, f64> // Average milliseconds per frame of every named phase. Nested phases (such as "zombie AI" inside

engine/src/ui.rs
pub struct UiLayer { ctx: egui::Context, state: egui_winit::State, renderer: egui_wgpu::Renderer, fixed_step: Option<f32>, ui_frames: u64, pending_pointer: Vec<ScriptedPointer> } // Owns the egui context, winit event state, and wgpu renderer.
UiLayer::new(device: &wgpu::Device, output_color_format: wgpu::TextureFormat, window: &Window,) -> Self
UiLayer::queue_pointer(&mut self, steps: Vec<ScriptedPointer>) // Queues scripted pointer steps (rotctl `click`) for the next UI pass.
UiLayer::on_window_event(&mut self, window: &Window, event: &winit::event::WindowEvent,) -> egui_winit::EventResponse // Forward a window event from winit into egui.
UiLayer::draw(&mut self, gpu: &Gpu, target: &FrameTarget, window: &Window, encoder: &mut wgpu::CommandEncoder, cursor_grabbed: bool, mut build_ui: impl FnMut(&egui::Context),) -> Vec<wgpu::CommandBuffer> // Run UI building and render shapes into the window-size image (`target.out_view`) if any UI was drawn.
