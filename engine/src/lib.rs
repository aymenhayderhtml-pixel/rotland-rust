//! Rotland's own engine: window, input, GPU (wgpu on Vulkan), frame image, screenshots and stats.
//! Kept small on purpose: the game crates own all game rules; the engine draws, reads input and measures.
//! See README.md for the commands AI workers use (screenshots, stats, fixed-length runs).

pub mod anim;
pub mod blit;
pub mod app;
pub mod capture;
pub mod cli;
pub mod gpu;
pub mod gpu_timing;
pub mod input;
pub mod render;
pub mod stats;
pub mod target;
pub mod timing;
pub mod timing_totals;
pub mod ui;

pub use app::{check_display_change, run, DisplayChange, DisplayRequest, Game, GameStats};
pub use cli::EngineArgs;
pub use egui;
pub use gpu::Gpu;
pub use input::Input;
pub use target::FrameTarget;
pub use ui::UiLayer;
