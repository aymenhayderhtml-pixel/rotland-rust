//! Glue for the F1 free-fly camera (R73): keys and mouse move the pose, "copy camera" writes a
//! scene-file fragment next to the saves. The maths is in `free_fly.rs`.

use std::path::Path;

use engine::render::Camera;
use engine::Input;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use crate::dev_panel::DevPanelState;
use crate::free_fly::{scene_snippet, FlyConfig, FlyInput, FlyPose};

/// File name of the copied camera (in the save folder, never in the game data).
pub const COPY_FILE: &str = "camera_copy.json";

/// Runs once per frame, from the game's update.
pub fn step(state: &mut DevPanelState, camera: &Camera, input: &Input, dt: f32, cfg: &FlyConfig, save_dir: &Path) {
    if state.fly_wanted && state.fly.is_none() {
        state.fly = Some(FlyPose::from_camera(camera));
    }
    if !state.fly_wanted {
        state.fly = None;
    }
    if let Some(pose) = state.fly.as_mut() {
        let fly_input = read_keys(input, state.wants_keyboard_input);
        pose.step(fly_input, dt, cfg);
    }
    if state.copy_wanted {
        state.copy_wanted = false;
        let pose = state.fly.unwrap_or_else(|| FlyPose::from_camera(camera));
        state.status_msg = Some(copy_camera(&pose, save_dir));
    }
}

/// W/S forward and back, A/D sideways, Space up, Ctrl down, Shift fast; right mouse turns.
fn read_keys(input: &Input, typing: bool) -> FlyInput {
    if typing {
        return FlyInput::default();
    }
    let axis = |plus: KeyCode, minus: KeyCode| {
        (input.held(plus) as i32 - input.held(minus) as i32) as f32
    };
    FlyInput {
        forward: axis(KeyCode::KeyW, KeyCode::KeyS),
        right: axis(KeyCode::KeyD, KeyCode::KeyA),
        up: axis(KeyCode::Space, KeyCode::ControlLeft),
        fast: input.held(KeyCode::ShiftLeft),
        turn_px: if input.mouse_held(MouseButton::Right) { input.mouse_delta } else { (0.0, 0.0) },
    }
}

/// Writes the pose as a scene-file fragment and returns the message for the panel.
fn copy_camera(pose: &FlyPose, save_dir: &Path) -> String {
    let path = save_dir.join(COPY_FILE);
    let text = serde_json::to_string_pretty(&scene_snippet(pose)).unwrap_or_default();
    let _ = std::fs::create_dir_all(save_dir);
    match std::fs::write(&path, text) {
        Ok(()) => format!("Camera copied to {} (paste the setup part into a scene file)", path.display()),
        Err(e) => format!("Could not copy the camera: {e}"),
    }
}

/// The camera to draw this frame: the free-fly pose, else the scene's fixed pose, else the game camera.
pub fn draw_camera(state: &DevPanelState, scene_pose: Option<&crate::scene::setup::CameraPose>, game: Camera) -> Camera {
    if let Some(pose) = state.fly.as_ref() {
        return pose.to_camera(&game);
    }
    match scene_pose {
        Some(c) => Camera { position: glam::Vec3::from(c.pos), yaw: c.yaw, pitch: c.pitch, ..game },
        None => game,
    }
}
