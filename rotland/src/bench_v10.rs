//! V10 P7: the 60 s flythrough benchmark. Four 15 s sections: forest, city, a 100-zombie horde and the
//! mine inside. Pure logic: the frame loop passes in each frame's start time and frame time, and
//! `write_stats` writes `bench_v10.stats.json` (average FPS, 1% low and frame time per section).

use std::path::{Path, PathBuf};

use serde::Serialize;

/// Length of each section in seconds.
pub const SECTION_SECONDS: f32 = 15.0;
/// File name of the stats written by `write_stats`.
pub const STATS_FILE: &str = "bench_v10.stats.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Forest,
    City,
    Horde,
    Mine,
}

pub const SECTIONS: [Section; 4] = [Section::Forest, Section::City, Section::Horde, Section::Mine];

impl Section {
    /// Key used in the stats file.
    pub fn key(self) -> &'static str {
        match self {
            Section::Forest => "forest",
            Section::City => "city",
            Section::Horde => "horde100",
            Section::Mine => "mine",
        }
    }

    fn index(self) -> usize {
        match self {
            Section::Forest => 0,
            Section::City => 1,
            Section::Horde => 2,
            Section::Mine => 3,
        }
    }
}

/// The section running `t` seconds after the start. `None` before the start and from 60 s on.
pub fn section_at(t: f32) -> Option<Section> {
    if t.is_nan() || t < 0.0 {
        return None;
    }
    SECTIONS.get((t / SECTION_SECONDS).floor() as usize).copied()
}

/// Frame times (seconds) of each section, kept until the run ends.
#[derive(Debug, Clone, Default)]
pub struct Recorder {
    frames: [Vec<f32>; 4],
}

impl Recorder {
    /// Adds one frame that started `t` seconds into the run and took `dt` seconds.
    /// Frames outside the 60 s run, or with a bad frame time, are skipped.
    pub fn push(&mut self, t: f32, dt: f32) {
        if !(dt > 0.0 && dt.is_finite()) {
            return;
        }
        if let Some(section) = section_at(t) {
            self.frames[section.index()].push(dt);
        }
    }

    /// The whole run as a report, judged against the FPS floor (average over all frames).
    pub fn report(&self, fps_floor: f64) -> Report {
        let sections: Vec<SectionStats> =
            SECTIONS.iter().map(|s| section_stats(*s, &self.frames[s.index()])).collect();
        let total_frames: usize = self.frames.iter().map(Vec::len).sum();
        let total_s: f64 = self.frames.iter().flatten().map(|t| *t as f64).sum();
        let avg_fps = if total_s > 0.0 { total_frames as f64 / total_s } else { 0.0 };
        Report { sections, avg_fps, fps_floor, pass: avg_fps >= fps_floor }
    }
}

/// Stats of one section.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionStats {
    pub section: String,
    pub frames: u64,
    pub avg_fps: f64,
    /// Average FPS of the worst 1% of frames (at least one frame).
    pub one_pct_low_fps: f64,
    pub frame_ms_avg: f64,
}

/// The whole run: one entry per section, the overall average and the pass or fail mark.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sections: Vec<SectionStats>,
    pub avg_fps: f64,
    pub fps_floor: f64,
    pub pass: bool,
}

/// Stats of one section from its frame times (seconds). Empty input gives zeros.
pub fn section_stats(section: Section, times: &[f32]) -> SectionStats {
    let frames = times.len() as u64;
    let total: f64 = times.iter().map(|t| *t as f64).sum();
    if times.is_empty() || total <= 0.0 {
        return SectionStats {
            section: section.key().to_string(),
            frames,
            avg_fps: 0.0,
            one_pct_low_fps: 0.0,
            frame_ms_avg: 0.0,
        };
    }
    let mut worst_first = times.to_vec();
    worst_first.sort_by(|a, b| b.total_cmp(a));
    let k = ((times.len() as f64 * 0.01).ceil() as usize).max(1);
    let worst_ms: f64 = worst_first[..k].iter().map(|t| *t as f64 * 1000.0).sum::<f64>() / k as f64;
    SectionStats {
        section: section.key().to_string(),
        frames,
        avg_fps: frames as f64 / total,
        one_pct_low_fps: 1000.0 / worst_ms,
        frame_ms_avg: total * 1000.0 / frames as f64,
    }
}

/// One line for the console: every section, then the overall average and PASS or FAIL.
pub fn summary_line(report: &Report) -> String {
    let parts: Vec<String> = report
        .sections
        .iter()
        .map(|s| {
            format!(
                "{} {:.1} fps (1% low {:.1}, {:.2} ms)",
                s.section, s.avg_fps, s.one_pct_low_fps, s.frame_ms_avg
            )
        })
        .collect();
    let mark = if report.pass { "PASS" } else { "FAIL" };
    format!(
        "bench_v10: {} | avg {:.1} fps, floor {:.0}: {mark}",
        parts.join(" | "),
        report.avg_fps,
        report.fps_floor
    )
}

/// Writes `bench_v10.stats.json` into `out_dir` and returns its path.
pub fn write_stats(out_dir: &Path, report: &Report) -> Result<PathBuf, String> {
    let path = out_dir.join(STATS_FILE);
    let text = serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;
    std::fs::write(&path, text + "\n").map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_follow_the_clock_and_end_at_60_seconds() {
        assert_eq!(section_at(0.0), Some(Section::Forest));
        assert_eq!(section_at(14.99), Some(Section::Forest));
        assert_eq!(section_at(15.0), Some(Section::City));
        assert_eq!(section_at(30.0), Some(Section::Horde));
        assert_eq!(section_at(45.0), Some(Section::Mine));
        assert_eq!(section_at(59.9), Some(Section::Mine));
        assert_eq!(section_at(60.0), None);
        assert_eq!(section_at(-0.1), None);
        assert_eq!(section_at(f32::NAN), None);
    }

    #[test]
    fn sixty_fps_gives_sixty_fps_in_every_section() {
        let mut rec = Recorder::default();
        for i in 0..3600 {
            rec.push(i as f32 / 60.0, 1.0 / 60.0);
        }
        let report = rec.report(20.0);
        assert_eq!(report.sections.len(), 4);
        for s in &report.sections {
            assert_eq!(s.frames, 900);
            assert!((s.avg_fps - 60.0).abs() < 0.01, "{}: {}", s.section, s.avg_fps);
        }
        assert!((report.avg_fps - 60.0).abs() < 0.01);
        assert!(report.pass);
    }

    #[test]
    fn one_percent_low_is_the_worst_frames_average() {
        // 200 frames: two slow frames of 50 ms, the rest 10 ms.
        let mut times = vec![0.010_f32; 198];
        times.extend([0.050, 0.050]);
        let s = section_stats(Section::Horde, &times);
        assert!((s.one_pct_low_fps - 20.0).abs() < 1e-6, "{}", s.one_pct_low_fps);
        assert_eq!(s.frames, 200);
    }

    #[test]
    fn a_slow_run_fails_the_floor() {
        let mut rec = Recorder::default();
        for i in 0..600 {
            rec.push(i as f32 * 0.1, 0.1);
        }
        let report = rec.report(20.0);
        assert!(!report.pass);
        assert!(summary_line(&report).ends_with("FAIL"));
    }

    #[test]
    fn bad_frames_and_frames_outside_the_run_are_skipped() {
        let mut rec = Recorder::default();
        rec.push(-1.0, 0.016);
        rec.push(61.0, 0.016);
        rec.push(5.0, 0.0);
        rec.push(5.0, f32::NAN);
        let report = rec.report(20.0);
        assert!(report.sections.iter().all(|s| s.frames == 0));
        assert_eq!(report.avg_fps, 0.0);
        assert!(!report.pass);
    }
}
