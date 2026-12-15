//! `data/sweep.json`: how long to wait at each stop and the FPS floor.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SweepConfig {
    /// Frames to wait at each stop so chunks stream in before the checks run.
    pub wait_frames: u32,
    /// Average FPS at a stop below this is a problem.
    pub fps_floor: f32,
}

impl Default for SweepConfig {
    fn default() -> Self {
        Self { wait_frames: 300, fps_floor: 20.0 }
    }
}

impl SweepConfig {
    pub fn load() -> Self {
        let path = paths::repo_path("data/sweep.json");
        match std::fs::read_to_string(&path).map(|s| serde_json::from_str::<Self>(&s)) {
            Ok(Ok(cfg)) => cfg,
            _ => {
                log::warn!("data/sweep.json missing or broken, using sweep defaults");
                Self::default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_numbers_from_json() {
        let cfg: SweepConfig = serde_json::from_str(r#"{"waitFrames": 90, "fpsFloor": 25}"#).unwrap();
        assert_eq!(cfg.wait_frames, 90);
        assert_eq!(cfg.fps_floor, 25.0);
    }
}
