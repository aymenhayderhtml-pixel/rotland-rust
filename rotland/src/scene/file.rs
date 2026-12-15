//! Scene files (R71): one JSON file in `data/scenes/` describes one scripted run.
//!
//! A scene file names the place (as game flags in `flags`), the time, the seed, the fixed time step,
//! the number of frames, and the picture to write. `engine_args` turns it into the engine and game
//! options the run needs. Pure: no files, no window.

use std::path::Path;

use serde::Deserialize;

use super::setup::SceneSetup;
use super::steps::{self, StepDef};

/// Options the scene file writes itself. A scene file's `flags` may not repeat them.
const GENERATED: [&str; 14] = [
    "--seed", "--hour", "--fixed-dt", "--frames", "--shot", "--shot-frame", "--stats", "--size",
    "--weather", "--zombies", "--give", "--no-fps", "--seconds", "--save-dir",
];

/// Smallest and largest picture the scene may ask for (width, height).
const MIN_SIZE: (u32, u32) = (320, 240);
const MAX_SIZE: (u32, u32) = (7680, 4320);

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SceneFile {
    /// Short name; also the file name of the picture and stats (`<id>.stats.json`).
    pub id: String,
    #[serde(default)]
    pub title: String,
    /// What the place is, in words (documentation only).
    #[serde(default)]
    pub place: String,
    /// In-game hour the clock is frozen at (0-24), unless `run_clock` is set.
    pub hour: f32,
    /// R89: true lets the clock run from `hour` (fire and weather need game time to move in a picture).
    #[serde(default)]
    pub run_clock: bool,
    pub seed: u64,
    /// Seconds of game time per frame (the same every run). Absent: the wall clock (benchmarks).
    #[serde(default)]
    pub fixed_dt: Option<f32>,
    /// Frames to run before the run ends. Absent: the caller gives `--seconds=`.
    #[serde(default)]
    pub frames: Option<u64>,
    /// Picture file name (`name.png`), written at the last frame. Absent: no picture.
    #[serde(default)]
    pub picture: Option<String>,
    /// Window size `[width, height]`. Absent: 1920x1080.
    #[serde(default)]
    pub size: Option<[u32; 2]>,
    #[serde(default)]
    pub weather: Option<String>,
    /// Zombies to start with (`--zombies=N`).
    #[serde(default)]
    pub zombies: Option<usize>,
    /// Items to put in the bag, as `id:count` (`--give=`).
    #[serde(default)]
    pub items: Vec<String>,
    /// Extra game flags for the place and the camera pose, e.g. `--autowalk`, `--at=-384,1792`.
    #[serde(default)]
    pub flags: Vec<String>,
    /// Named places and poses (R72): biome, town, metro, horse, hit feel and so on.
    #[serde(default)]
    pub setup: SceneSetup,
    /// Timed actions and `expect` checks (V3.1): see `steps.rs`.
    #[serde(default)]
    pub steps: Vec<StepDef>,
}

impl SceneFile {
    /// Reads and checks a scene file's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        let scene: SceneFile = serde_json::from_str(text).map_err(|e| format!("scene file: {e}"))?;
        scene.check()?;
        Ok(scene)
    }

    fn check(&self) -> Result<(), String> {
        let id_ok = !self.id.is_empty()
            && self.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !id_ok {
            return Err(format!("scene id '{}' must be letters, digits, _ or -", self.id));
        }
        if let Some(dt) = self.fixed_dt
            && !(dt > 0.0 && dt <= 0.1)
        {
            return Err(format!("{}: fixed_dt {dt} must be above 0 and at most 0.1", self.id));
        }
        if self.frames == Some(0) {
            return Err(format!("{}: frames must be at least 1", self.id));
        }
        if self.picture.is_some() && self.frames.is_none() {
            return Err(format!("{}: a picture needs frames (the picture is taken at the last frame)", self.id));
        }
        if !(0.0..24.0).contains(&self.hour) {
            return Err(format!("{}: hour {} must be from 0 up to 24", self.id, self.hour));
        }
        if let Some([w, h]) = self.size {
            let ok = (MIN_SIZE.0..=MAX_SIZE.0).contains(&w) && (MIN_SIZE.1..=MAX_SIZE.1).contains(&h);
            if !ok {
                return Err(format!("{}: size {w}x{h} is outside the allowed range", self.id));
            }
        }
        if let Some(name) = &self.picture
            && (!name.ends_with(".png") || name.contains('/') || name.contains('\\'))
        {
            return Err(format!("{}: picture '{name}' must be a plain name ending in .png", self.id));
        }
        crate::app::test_flags::check_scene_setup(&self.setup)
            .map_err(|e| format!("{}: {e}", self.id))?;
        steps::check(&self.steps, self.frames).map_err(|e| format!("{}: {e}", self.id))?;
        for flag in &self.flags {
            let key = flag.split('=').next().unwrap_or("");
            if !key.starts_with("--") {
                return Err(format!("{}: flag '{flag}' must start with --", self.id));
            }
            if GENERATED.contains(&key) {
                return Err(format!("{}: flag '{key}' is set by the scene file itself", self.id));
            }
        }
        Ok(())
    }

    /// The engine and game options this scene stands for.
    /// `out` is the folder for the picture and stats. `with_picture` writes the picture at the last
    /// frame; `with_frames` adds `--frames` (off when the caller gives its own `--seconds`/`--frames`).
    pub fn engine_args(&self, out: &str, with_picture: bool, with_frames: bool) -> Vec<String> {
        let mut args = vec![
            format!("--seed={}", self.seed),
            format!("--hour={}", self.hour),
            "--no-fps".to_string(),
            format!("--stats={}", Path::new(out).join(format!("{}.stats.json", self.id)).display()),
        ];
        if let Some(dt) = self.fixed_dt {
            args.push(format!("--fixed-dt={dt}"));
        }
        if self.run_clock {
            args.push("--run-clock".to_string());
        }
        if let (true, Some(frames)) = (with_frames, self.frames) {
            args.push(format!("--frames={frames}"));
        }
        if let (true, Some(name), Some(frames)) = (with_picture, &self.picture, self.frames) {
            args.push(format!("--shot={}", Path::new(out).join(name).display()));
            args.push(format!("--shot-frame={frames}"));
        }
        if let Some([w, h]) = self.size {
            args.push(format!("--size={w}x{h}"));
        }
        if let Some(weather) = &self.weather {
            args.push(format!("--weather={weather}"));
        }
        if let Some(n) = self.zombies {
            args.push(format!("--zombies={n}"));
        }
        if !self.items.is_empty() {
            args.push(format!("--give={}", self.items.join(",")));
        }
        args.extend(self.flags.iter().cloned());
        args
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOREST: &str = r#"{
        "id": "forest", "title": "t", "place": "forest", "hour": 12, "seed": 42,
        "fixed_dt": 0.0333, "frames": 150, "picture": "forest.png", "size": [960, 540],
        "flags": ["--autowalk"],
        "setup": {"game_mode": "forest", "autowalk": true}
    }"#;

    #[test]
    fn parses_a_full_scene_file() {
        let s = SceneFile::parse(FOREST).expect("valid");
        assert_eq!(s.id, "forest");
        assert_eq!(s.frames, Some(150));
        assert_eq!(s.size, Some([960, 540]));
        assert!(s.items.is_empty());
    }

    #[test]
    fn engine_args_have_the_fixed_options() {
        let s = SceneFile::parse(FOREST).expect("valid");
        let args = s.engine_args("/tmp/out", true, true);
        assert!(args.contains(&"--seed=42".to_string()));
        assert!(args.contains(&"--hour=12".to_string()));
        assert!(args.contains(&"--fixed-dt=0.0333".to_string()));
        assert!(args.contains(&"--frames=150".to_string()));
        assert!(args.contains(&"--shot=/tmp/out/forest.png".to_string()));
        assert!(args.contains(&"--shot-frame=150".to_string()));
        assert!(args.contains(&"--stats=/tmp/out/forest.stats.json".to_string()));
        assert!(args.contains(&"--size=960x540".to_string()));
        assert!(args.contains(&"--autowalk".to_string()), "a game flag passes through");
        assert!(args.contains(&"--no-fps".to_string()));
    }

    #[test]
    fn picture_and_frames_can_be_left_out() {
        let s = SceneFile::parse(FOREST).expect("valid");
        let args = s.engine_args("/tmp/out", false, false);
        assert!(!args.iter().any(|a| a.starts_with("--shot")));
        assert!(!args.iter().any(|a| a.starts_with("--frames")));
    }

    #[test]
    fn zombies_items_and_weather_become_flags() {
        let text = r#"{"id":"z","hour":12,"seed":1,"fixed_dt":0.03,"frames":9,
            "zombies":50,"items":["pistol:1","beans:2"],"weather":"rain"}"#;
        let args = SceneFile::parse(text).expect("valid").engine_args("/o", false, true);
        assert!(args.contains(&"--zombies=50".to_string()));
        assert!(args.contains(&"--give=pistol:1,beans:2".to_string()));
        assert!(args.contains(&"--weather=rain".to_string()));
    }

    #[test]
    fn wall_clock_scenes_leave_out_fixed_dt_and_frames() {
        let s = SceneFile::parse(r#"{"id":"p","hour":12,"seed":1}"#).expect("valid");
        let args = s.engine_args("/o", true, true);
        assert!(!args.iter().any(|a| a.starts_with("--fixed-dt") || a.starts_with("--frames")));
        assert!(SceneFile::parse(r#"{"id":"p","hour":12,"seed":1,"picture":"p.png"}"#).is_err());
    }

    #[test]
    fn unknown_keys_and_bad_values_are_refused() {
        let typo = r#"{"id":"a","hour":12,"seed":1,"fixed_dt":0.03,"frames":9,"frame":3}"#;
        assert!(SceneFile::parse(typo).is_err());
        let base = |edit: &str| format!(r#"{{"id":"a","hour":12,"seed":1,"fixed_dt":0.03,"frames":9,{edit}}}"#);
        assert!(SceneFile::parse(&base(r#""fixed_dt":0"#)).is_err());
        assert!(SceneFile::parse(&base(r#""frames":0"#)).is_err());
        assert!(SceneFile::parse(&base(r#""hour":24"#)).is_err());
        assert!(SceneFile::parse(&base(r#""size":[100,100]"#)).is_err());
        assert!(SceneFile::parse(&base(r#""picture":"../x.png""#)).is_err());
        assert!(SceneFile::parse(&base(r#""picture":"x.jpg""#)).is_err());
        assert!(SceneFile::parse(&base(r#""flags":["--frames=5"]"#)).is_err());
        assert!(SceneFile::parse(&base(r#""flags":["autowalk"]"#)).is_err());
        assert!(SceneFile::parse(r#"{"id":"bad id","hour":12,"seed":1,"fixed_dt":0.03,"frames":9}"#).is_err());
    }
}
