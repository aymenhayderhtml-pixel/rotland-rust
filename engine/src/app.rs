use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::capture;
use crate::cli::EngineArgs;
use crate::gpu::Gpu;
use crate::input::Input;
use crate::stats::FrameStats;
use crate::target::{Blit, FrameTarget};
use crate::render::upscale::Upscaler;
use crate::timing::FrameTimer;

/// Extra numbers a game adds to the stats JSON (draw calls, objects, triangles, ...).
pub type GameStats = serde_json::Map<String, serde_json::Value>;

mod display;
mod frame;
mod game_trait;
mod runner;

pub use display::{check_display_change, DisplayChange, DisplayRequest};
pub use game_trait::Game;
pub use runner::run;
use runner::gpu_pass_json;
struct App<G: Game> {
    game: G,
    title: String,
    args: EngineArgs,
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    target: Option<FrameTarget>,
    blit: Option<Blit>,
    upscaler: Option<Upscaler>,
    input: Input,
    timer: FrameTimer,
    stats: FrameStats,
    frame: u64,
    started: Instant,
    f12_count: u32,
    last_cursor_grab: Option<bool>,
    ui: Option<crate::ui::UiLayer>,
    current_scale: f32,
    current_vsync: bool,
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_scale_overrides_game_display_request() {
        let args = EngineArgs::parse(vec!["--scale=0.5".into()]);
        let req = Some(DisplayRequest {
            render_scale: 0.75,
            vsync: true,
        });
        let change = check_display_change(&args, 0.5, false, req);
        // Scale change ignored because CLI --scale was passed; vsync change still applies
        assert_eq!(
            change,
            Some(DisplayChange {
                new_scale: None,
                new_vsync: Some(true),
            })
        );
    }

    #[test]
    fn cli_vsync_overrides_game_display_request() {
        let args = EngineArgs::parse(vec!["--vsync".into()]);
        let req = Some(DisplayRequest {
            render_scale: 0.6,
            vsync: false,
        });
        let change = check_display_change(&args, 1.0, true, req);
        // Vsync change ignored because CLI --vsync was passed; scale change still applies
        assert_eq!(
            change,
            Some(DisplayChange {
                new_scale: Some(0.6),
                new_vsync: None,
            })
        );
    }

}
