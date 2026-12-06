use super::*;

/// What the game crate plugs into the engine. The engine owns the window, GPU, frame image,
/// screenshots and stats, and calls these each frame.
pub trait Game: 'static {
    /// Once, after the GPU is ready: create pipelines and upload meshes here.
    fn init(&mut self, gpu: &Gpu, args: &EngineArgs);
    /// Game rules for one frame. `dt` is seconds since the last frame.
    fn update(&mut self, input: &Input, dt: f32);
    /// SCRIPTED RUNS ONLY: may press keys and turn the view (`Input::script_*`) before `update`.
    /// Only the `--horse=tame|home` runs use it; every other run leaves the input alone.
    fn script_input(&mut self, _input: &mut Input, _dt: f32) {}
    /// Draw the frame into `target` (its color and depth images).
    fn render(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder);
    /// Extra numbers for the stats JSON and screenshot JSON.
    fn stats(&self) -> GameStats {
        GameStats::new()
    }
    /// A scripted run (snapshot preset, test) returns a path here to have this frame saved as a PNG.
    fn screenshot_request(&mut self) -> Option<PathBuf> {
        None
    }
    /// Return true to end the run (a scripted scene finished, the quit button).
    fn should_quit(&self) -> bool {
        false
    }
    /// Sharpness of the upscale in stops (0 = sharpest). Used only when the frame is drawn smaller
    /// than the window (R75). Rotland reads it from `data/upscale.json`.
    fn upscale_stops(&self) -> f32 {
        0.0
    }
    /// Desired mouse cursor capture: Some(true) = capture and hide, Some(false) = release and show, None = no management.
    fn cursor_grab(&self) -> Option<bool> {
        None
    }
    /// Build UI for one frame using egui.
    fn ui(&mut self, _ctx: &egui::Context) {}
    /// Dynamic display settings (render scale, vsync) requested by the game. Read each frame.
    fn display(&self) -> Option<DisplayRequest> {
        None
    }
}
