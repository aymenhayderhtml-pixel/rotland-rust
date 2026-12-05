//! Speed benchmark summary (R71): turns the engine's `--stats` JSON of each stress scene into one
//! benchmark JSON (average FPS, p99 frame time, draw calls) and marks each scene pass or fail
//! against the FPS floor in `data/scene_bench.json`.
//!
//! `rotland --bench-summary=<out.json> --inputs=<name>=<stats.json>,<name>=<stats.json>,...`

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::value_of;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct BenchConfig {
    /// Average FPS a changed scene must reach at 1080p.
    pub fps_floor: f64,
}

/// Reads `data/scene_bench.json`.
pub fn load_config() -> Result<BenchConfig, String> {
    let path = paths::repo_path("data/scene_bench.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BenchRow {
    pub scene: String,
    pub frames: u64,
    pub avg_fps: f64,
    pub p99_frame_ms: f64,
    pub draw_calls: u64,
    pub shadow_draw_calls: u64,
    pub pass: bool,
}

fn number(json: &Value, key: &str) -> Result<f64, String> {
    json.get(key).and_then(Value::as_f64).ok_or_else(|| format!("stats have no number '{key}'"))
}

/// One benchmark row from one engine stats JSON.
pub fn row_from_stats(scene: &str, stats: &Value, fps_floor: f64) -> Result<BenchRow, String> {
    let avg_fps = number(stats, "avgFps")?;
    let game = stats.get("game").ok_or("stats have no 'game' block")?;
    let draw_calls = number(game, "drawCalls")? as u64;
    let shadow_draw_calls = number(game, "shadowDrawCalls").unwrap_or(0.0) as u64;
    Ok(BenchRow {
        scene: scene.to_string(),
        frames: number(stats, "frames")? as u64,
        avg_fps,
        p99_frame_ms: number(stats, "p99FrameMs")?,
        draw_calls,
        shadow_draw_calls,
        pass: avg_fps >= fps_floor,
    })
}

/// The whole benchmark as one JSON value: the floor and the rows.
pub fn summary_json(rows: &[BenchRow], fps_floor: f64) -> Value {
    serde_json::json!({
        "resolution": "1920x1080",
        "fpsFloor": fps_floor,
        "allPass": rows.iter().all(|r| r.pass),
        "scenes": rows,
    })
}

/// Reads `name=path` pairs and writes the summary. Returns the exit code.
pub fn run_cli(raw: &[String]) -> i32 {
    let Some(out) = value_of(raw, "--bench-summary") else {
        eprintln!("BENCH: FAIL (no output path)");
        return 2;
    };
    let inputs = value_of(raw, "--inputs").unwrap_or("");
    let cfg = match load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("BENCH: FAIL ({e})");
            return 2;
        }
    };
    let mut rows = Vec::new();
    for pair in inputs.split(',').filter(|p| !p.is_empty()) {
        let Some((name, path)) = pair.split_once('=') else {
            eprintln!("BENCH: FAIL (input '{pair}' is not name=path)");
            return 2;
        };
        let read = std::fs::read_to_string(path)
            .map_err(|e| format!("{path}: {e}"))
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| format!("{path}: {e}")))
            .and_then(|v| row_from_stats(name, &v, cfg.fps_floor));
        match read {
            Ok(row) => rows.push(row),
            Err(e) => {
                eprintln!("BENCH: FAIL ({e})");
                return 2;
            }
        }
    }
    let json = summary_json(&rows, cfg.fps_floor);
    if let Err(e) = std::fs::write(out, serde_json::to_string_pretty(&json).unwrap_or_default()) {
        eprintln!("BENCH: FAIL (cannot write {out}: {e})");
        return 2;
    }
    let all_pass = rows.iter().all(|r| r.pass);
    println!("BENCH: {} ({} scenes, floor {} FPS) -> {out}", if all_pass { "PASS" } else { "FAIL" }, rows.len(), cfg.fps_floor);
    i32::from(!all_pass)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stats(avg: f64, p99: f64) -> Value {
        json!({"frames": 900, "avgFps": avg, "p99FrameMs": p99,
               "game": {"drawCalls": 1234, "shadowDrawCalls": 210}})
    }

    #[test]
    fn row_reads_fps_p99_and_draw_calls() {
        let row = row_from_stats("metro", &stats(41.5, 33.2), 20.0).expect("valid");
        assert_eq!(row.frames, 900);
        assert_eq!(row.avg_fps, 41.5);
        assert_eq!(row.p99_frame_ms, 33.2);
        assert_eq!((row.draw_calls, row.shadow_draw_calls), (1234, 210));
        assert!(row.pass);
    }

    #[test]
    fn a_scene_under_the_floor_fails() {
        assert!(!row_from_stats("siege", &stats(19.9, 60.0), 20.0).expect("valid").pass);
        assert!(row_from_stats("siege", &stats(20.0, 60.0), 20.0).expect("valid").pass);
    }

    #[test]
    fn missing_numbers_are_errors() {
        assert!(row_from_stats("x", &json!({"avgFps": 30.0}), 20.0).is_err());
        assert!(row_from_stats("x", &json!({"avgFps": 30.0, "p99FrameMs": 1.0, "frames": 1}), 20.0).is_err());
    }

    #[test]
    fn summary_has_the_floor_and_an_all_pass_flag() {
        let rows = vec![
            row_from_stats("a", &stats(30.0, 40.0), 20.0).expect("valid"),
            row_from_stats("b", &stats(10.0, 90.0), 20.0).expect("valid"),
        ];
        let v = summary_json(&rows, 20.0);
        assert_eq!(v["allPass"], json!(false));
        assert_eq!(v["fpsFloor"], json!(20.0));
        assert_eq!(v["scenes"][0]["scene"], json!("a"));
        assert_eq!(v["scenes"][1]["pass"], json!(false));
    }

    #[test]
    fn the_config_file_parses() {
        assert_eq!(load_config().expect("data/scene_bench.json must parse").fps_floor, 20.0);
    }
}
