//! Free-fly camera for the F1 panel (R73). Pure maths: WASD moves in the view direction, the right
//! mouse button turns the view. Numbers are in `data/free_fly.json`.

use engine::render::Camera;
use glam::Vec3;
use serde::Deserialize;

/// Tuning from `data/free_fly.json`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FlyConfig {
    /// Metres per second.
    pub speed: f32,
    /// Multiplier while Shift is held.
    pub fast_multiplier: f32,
    /// Radians of turn per mouse pixel.
    pub look_rad_per_pixel: f32,
    /// Pitch limit (radians) so the view never flips over.
    pub max_pitch: f32,
}

impl FlyConfig {
    /// Reads the data file; on a missing or broken file, logs it and uses the same numbers as the file.
    pub fn load() -> Self {
        let path = paths::repo_path("data/free_fly.json");
        match std::fs::read_to_string(&path).map(|s| serde_json::from_str::<Self>(&s)) {
            Ok(Ok(cfg)) => cfg,
            _ => {
                log::warn!("free fly: {} missing or broken, using 20 m/s", path.display());
                Self { speed: 20.0, fast_multiplier: 4.0, look_rad_per_pixel: 0.003, max_pitch: 1.5 }
            }
        }
    }
}

/// The free camera's position and view angles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlyPose {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

/// One frame of input: `forward`, `right` and `up` each -1..1; the mouse turn in pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FlyInput {
    pub forward: f32,
    pub right: f32,
    pub up: f32,
    pub fast: bool,
    pub turn_px: (f32, f32),
}

impl FlyPose {
    pub fn from_camera(cam: &Camera) -> Self {
        Self { position: cam.position, yaw: cam.yaw, pitch: cam.pitch }
    }

    /// The view direction (same maths as `Camera::forward`: yaw 0 looks toward -Z).
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(-sy * cp, sp, -cy * cp)
    }

    /// Moves and turns the pose for `dt` seconds.
    pub fn step(&mut self, input: FlyInput, dt: f32, cfg: &FlyConfig) {
        let (dx, dy) = input.turn_px;
        self.yaw -= dx * cfg.look_rad_per_pixel;
        self.pitch = (self.pitch - dy * cfg.look_rad_per_pixel).clamp(-cfg.max_pitch, cfg.max_pitch);
        let fwd = self.forward();
        let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
        let mut dir = fwd * input.forward + right * input.right + Vec3::Y * input.up;
        if dir.length_squared() > 1.0 {
            dir = dir.normalize();
        }
        let speed = cfg.speed * if input.fast { cfg.fast_multiplier } else { 1.0 };
        self.position += dir * speed * dt;
    }

    /// The engine camera for this pose; the lens (field of view, near plane) comes from `base`.
    pub fn to_camera(self, base: &Camera) -> Camera {
        Camera { position: self.position, yaw: self.yaw, pitch: self.pitch, ..*base }
    }
}

/// The pose as a scene-file fragment, the text "copy camera to scene file" writes.
pub fn scene_snippet(pose: &FlyPose) -> serde_json::Value {
    serde_json::json!({
        "setup": {
            "camera": {
                "pos": [round3(pose.position.x), round3(pose.position.y), round3(pose.position.z)],
                "yaw": round3(pose.yaw),
                "pitch": round3(pose.pitch)
            }
        }
    })
}

fn round3(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> FlyConfig {
        FlyConfig { speed: 10.0, fast_multiplier: 4.0, look_rad_per_pixel: 0.01, max_pitch: 1.5 }
    }

    fn near(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn yaw_zero_looks_toward_minus_z() {
        let p = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        assert!(near(p.forward(), Vec3::NEG_Z));
    }

    #[test]
    fn east_is_yaw_minus_half_pi() {
        let p = FlyPose { position: Vec3::ZERO, yaw: -std::f32::consts::FRAC_PI_2, pitch: 0.0 };
        assert!(near(p.forward(), Vec3::X), "facing east (+X) is yaw -PI/2");
    }

    #[test]
    fn forward_key_moves_along_the_view() {
        let mut p = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        p.step(FlyInput { forward: 1.0, ..Default::default() }, 1.0, &cfg());
        assert!(near(p.position, Vec3::new(0.0, 0.0, -10.0)));
    }

    #[test]
    fn right_key_moves_toward_plus_x_at_yaw_zero() {
        let mut p = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        p.step(FlyInput { right: 1.0, ..Default::default() }, 1.0, &cfg());
        assert!(near(p.position, Vec3::new(10.0, 0.0, 0.0)));
    }

    #[test]
    fn shift_is_faster_and_diagonal_is_not_faster() {
        let mut p = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        p.step(FlyInput { forward: 1.0, fast: true, ..Default::default() }, 1.0, &cfg());
        assert!((p.position.length() - 40.0).abs() < 1e-3);
        let mut q = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        q.step(FlyInput { forward: 1.0, right: 1.0, ..Default::default() }, 1.0, &cfg());
        assert!((q.position.length() - 10.0).abs() < 1e-3, "two keys at once stay at the set speed");
    }

    #[test]
    fn mouse_right_turns_right() {
        let mut p = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        p.step(FlyInput { turn_px: (100.0, 0.0), ..Default::default() }, 0.0, &cfg());
        assert!(p.yaw < 0.0, "turning right lowers yaw");
        assert!((p.yaw + 1.0).abs() < 1e-5);
    }

    #[test]
    fn pitch_is_clamped() {
        let mut p = FlyPose { position: Vec3::ZERO, yaw: 0.0, pitch: 0.0 };
        p.step(FlyInput { turn_px: (0.0, -1e6), ..Default::default() }, 0.0, &cfg());
        assert!((p.pitch - 1.5).abs() < 1e-6);
    }

    #[test]
    fn snippet_has_the_setup_camera_shape() {
        let p = FlyPose { position: Vec3::new(1.23456, 2.0, -3.0), yaw: 0.5, pitch: -0.25 };
        let v = scene_snippet(&p);
        let x = v["setup"]["camera"]["pos"][0].as_f64().expect("number");
        assert!((x - 1.235).abs() < 1e-6, "rounded to mm: {x}");
        assert_eq!(v["setup"]["camera"]["pitch"].as_f64(), Some(-0.25));
    }

    #[test]
    fn data_file_loads_with_the_same_numbers() {
        let text = std::fs::read_to_string(paths::repo_path("data/free_fly.json")).expect("data/free_fly.json");
        let parsed: FlyConfig = serde_json::from_str(&text).expect("parses");
        assert_eq!(parsed.speed, 20.0);
        assert_eq!(parsed.max_pitch, 1.5);
    }
}
