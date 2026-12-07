//! Benchmark mode for measuring rendering throughput (triangles and draw calls at 60 FPS).

mod state;
mod stats;
mod types;

pub use state::BenchState;
#[allow(unused_imports)]
pub use stats::{
    bench_compute_output, bench_interpolate_or_extrapolate, bench_should_stop, bench_step_summary,
};
#[allow(unused_imports)]
pub use types::{BenchOutput, BenchStepResult};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bench_step_percentiles() {
        let samples = vec![10.0, 12.0, 14.0, 16.0, 18.0];
        let res = bench_step_summary(0, 50, samples, 1000, 500, 10);
        assert_eq!(res.step, 0);
        assert_eq!(res.copies, 50);
        assert_eq!(res.median_frame_ms, 14.0);
    }

    #[test]
    fn bench_stops_when_median_exceeds_16_7() {
        let steps = vec![
            BenchStepResult {
                step: 0,
                copies: 50,
                triangles: 50000,
                shadow_triangles: 20000,
                draw_calls: 30,
                median_frame_ms: 12.0,
                p95_frame_ms: 13.0,
            },
            BenchStepResult {
                step: 1,
                copies: 100,
                triangles: 100000,
                shadow_triangles: 40000,
                draw_calls: 40,
                median_frame_ms: 18.5,
                p95_frame_ms: 20.0,
            },
        ];
        assert!(bench_should_stop(&steps, 12, 16.7));
    }

    #[test]
    fn bench_stops_at_12_steps() {
        let mut steps = Vec::new();
        for i in 0..12 {
            steps.push(BenchStepResult {
                step: i,
                copies: 50 * (i + 1),
                triangles: 10000 * (i as u64 + 1),
                shadow_triangles: 5000 * (i as u64 + 1),
                draw_calls: 20,
                median_frame_ms: 10.0,
                p95_frame_ms: 11.0,
            });
        }
        assert!(bench_should_stop(&steps, 12, 16.7));
    }

    #[test]
    fn bench_interpolates_target_within_range() {
        let steps = vec![
            BenchStepResult {
                step: 0,
                copies: 50,
                triangles: 100_000,
                shadow_triangles: 50_000,
                draw_calls: 30,
                median_frame_ms: 10.0,
                p95_frame_ms: 11.0,
            },
            BenchStepResult {
                step: 1,
                copies: 100,
                triangles: 200_000,
                shadow_triangles: 100_000,
                draw_calls: 40,
                median_frame_ms: 20.0,
                p95_frame_ms: 22.0,
            },
        ];
        let (tris, extrapolated) = bench_interpolate_or_extrapolate(&steps, 15.0);
        assert_eq!(tris, 150_000);
        assert!(!extrapolated);
    }

    #[test]
    fn bench_extrapolates_target_above_range() {
        let steps = vec![
            BenchStepResult {
                step: 0,
                copies: 50,
                triangles: 100_000,
                shadow_triangles: 50_000,
                draw_calls: 30,
                median_frame_ms: 10.0,
                p95_frame_ms: 11.0,
            },
            BenchStepResult {
                step: 1,
                copies: 100,
                triangles: 200_000,
                shadow_triangles: 100_000,
                draw_calls: 40,
                median_frame_ms: 20.0,
                p95_frame_ms: 22.0,
            },
        ];
        let (tris, extrapolated) = bench_interpolate_or_extrapolate(&steps, 30.0);
        assert_eq!(tris, 300_000);
        assert!(extrapolated);
    }
}
