use std::path::Path;

use super::types::{BenchOutput, BenchStepResult};

pub(super) fn write_bench_json(path: &Path, output: &BenchOutput) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(output) {
        Ok(json) => {
            if let Err(e) = std::fs::write(path, json) {
                eprintln!("Failed to write bench output to {}: {e}", path.display());
            } else {
                println!("Wrote benchmark results to {}", path.display());
            }
        }
        Err(e) => eprintln!("Failed to serialize bench results: {e}"),
    }
}

pub(super) fn median_u64(vals: &[u64]) -> u64 {
    if vals.is_empty() {
        return 0;
    }
    let mut sorted = vals.to_vec();
    sorted.sort_unstable();
    sorted[sorted.len() / 2]
}

pub fn bench_step_summary(
    step: usize,
    copies: usize,
    mut samples: Vec<f64>,
    triangles: u64,
    shadow_triangles: u64,
    draw_calls: u64,
) -> BenchStepResult {
    let n = samples.len();
    if n == 0 {
        return BenchStepResult {
            step,
            copies,
            triangles,
            shadow_triangles,
            draw_calls,
            median_frame_ms: 0.0,
            p95_frame_ms: 0.0,
        };
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f64| samples[((n as f64 - 1.0) * p).round() as usize];
    BenchStepResult {
        step,
        copies,
        triangles,
        shadow_triangles,
        draw_calls,
        median_frame_ms: pct(0.5),
        p95_frame_ms: pct(0.95),
    }
}

pub fn bench_should_stop(steps: &[BenchStepResult], max_steps: usize, threshold_ms: f64) -> bool {
    if steps.len() >= max_steps {
        return true;
    }
    if let Some(last) = steps.last()
        && last.median_frame_ms > threshold_ms
    {
        return true;
    }
    false
}

pub fn bench_interpolate_or_extrapolate(steps: &[BenchStepResult], target_ms: f64) -> (u64, bool) {
    if steps.is_empty() {
        return (0, true);
    }
    // Check if target_ms is bracketed by any two adjacent steps
    for i in 1..steps.len() {
        let prev = &steps[i - 1];
        let curr = &steps[i];
        if (prev.median_frame_ms <= target_ms && curr.median_frame_ms >= target_ms)
            || (prev.median_frame_ms >= target_ms && curr.median_frame_ms <= target_ms)
        {
            let diff_m = curr.median_frame_ms - prev.median_frame_ms;
            if diff_m.abs() < 1e-6 {
                return (curr.triangles, false);
            }
            let t = (target_ms - prev.median_frame_ms) / diff_m;
            let tris = prev.triangles as f64 + t * (curr.triangles as f64 - prev.triangles as f64);
            return (tris.round().max(0.0) as u64, false);
        }
    }
    // Target is outside the range: extrapolate from last two steps
    if steps.len() >= 2 {
        let s1 = &steps[steps.len() - 2];
        let s2 = &steps[steps.len() - 1];
        let diff_m = s2.median_frame_ms - s1.median_frame_ms;
        if diff_m.abs() > 1e-6 {
            let slope = (s2.triangles as f64 - s1.triangles as f64) / diff_m;
            let tris = s2.triangles as f64 + (target_ms - s2.median_frame_ms) * slope;
            return (tris.round().max(0.0) as u64, true);
        }
        return (s2.triangles, true);
    }
    // Single step fallback
    let s0 = &steps[0];
    if s0.median_frame_ms > 0.0 {
        let tris = (s0.triangles as f64 * (target_ms / s0.median_frame_ms)).round().max(0.0) as u64;
        return (tris, true);
    }
    (s0.triangles, true)
}

pub fn bench_compute_output(steps: Vec<BenchStepResult>) -> BenchOutput {
    let (triangles_at_60, _) = bench_interpolate_or_extrapolate(&steps, 16.7);
    let (triangles_at_30, extrapolated) = bench_interpolate_or_extrapolate(&steps, 1000.0 / 30.0);
    BenchOutput {
        steps,
        triangles_at_60,
        triangles_at_30,
        extrapolated,
    }
}
