//! GPU time per render pass (R73). Real timings need the `gpu-profiler` cargo feature (dev builds
//! only; the play and dist builds leave it out, so every call here does nothing).
//! The F1 panel shows the latest frame; the benchmark JSON gets the averages.

use std::collections::BTreeMap;

/// One timed scope: its label and GPU milliseconds.
#[derive(Clone, Debug, PartialEq)]
pub struct PassTime {
    pub label: String,
    pub ms: f64,
}

/// Running averages of the per-frame pass times. Pure logic, unit-tested.
#[derive(Default, Debug)]
pub struct Averages {
    sums: BTreeMap<String, (f64, u32)>,
    latest: Vec<PassTime>,
}

impl Averages {
    /// Adds one finished frame: it becomes `latest` and counts in the averages.
    pub fn add_frame(&mut self, frame: &[PassTime]) {
        self.latest = frame.to_vec();
        for p in frame {
            let e = self.sums.entry(p.label.clone()).or_insert((0.0, 0));
            e.0 += p.ms;
            e.1 += 1;
        }
    }

    pub fn latest(&self) -> &[PassTime] {
        &self.latest
    }

    /// Mean ms per label over all frames added so far, sorted by label.
    pub fn averages(&self) -> Vec<PassTime> {
        self.sums
            .iter()
            .map(|(label, (sum, n))| PassTime { label: label.clone(), ms: sum / f64::from(*n.max(&1)) })
            .collect()
    }

    pub fn frames(&self) -> u32 {
        self.sums.values().map(|(_, n)| *n).max().unwrap_or(0)
    }
}

/// True when this build was made with the `gpu-profiler` feature (timing may still be off if the GPU lacks timestamps).
pub const FEATURE_ON: bool = cfg!(feature = "gpu-profiler");

#[cfg(feature = "gpu-profiler")]
mod imp {
    use super::{Averages, PassTime};
    use std::sync::Mutex;
    use wgpu_profiler::{GpuProfiler, GpuProfilerQuery, GpuProfilerSettings};

    pub type Mark = Option<GpuProfilerQuery>;

    pub struct State {
        pub profiler: GpuProfiler,
        pub period: f32,
        pub averages: Averages,
        pub latest_nested: Vec<PassTime>,
    }

    pub static STATE: Mutex<Option<State>> = Mutex::new(None);

    pub fn init(device: &wgpu::Device, queue: &wgpu::Queue) {
        let needed = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        if !device.features().contains(needed) {
            log::warn!("GPU timing off: the device has no timestamp queries");
            return;
        }
        match GpuProfiler::new(device, GpuProfilerSettings::default()) {
            Ok(profiler) => {
                let period = queue.get_timestamp_period();
                *STATE.lock().unwrap_or_else(|e| e.into_inner()) =
                    Some(State { profiler, period, averages: Averages::default(), latest_nested: Vec::new() });
            }
            Err(e) => log::warn!("GPU timing off: {e}"),
        }
    }

    pub fn begin(encoder: &mut wgpu::CommandEncoder, label: &str) -> Mark {
        let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        guard.as_ref().map(|s| s.profiler.begin_query(label, encoder))
    }

    pub fn end(encoder: &mut wgpu::CommandEncoder, mark: Mark) {
        if let Some(q) = mark {
            let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(s) = guard.as_ref() {
                s.profiler.end_query(encoder, q);
            }
        }
    }

    pub fn resolve(encoder: &mut wgpu::CommandEncoder) {
        if let Some(s) = STATE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            s.profiler.resolve_queries(encoder);
        }
    }

    /// Call after the frame's encoder is submitted; then collects any finished frames.
    pub fn end_frame() {
        let mut guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        let Some(s) = guard.as_mut() else { return };
        let _ = s.profiler.end_frame();
        let period = s.period;
        if let Some(results) = s.profiler.process_finished_frame(period) {
            let mut flat = Vec::new();
            for r in &results {
                push_tree(r, &mut flat);
            }
            s.averages.add_frame(&flat);
            s.latest_nested = flat;
        }
    }

    fn push_tree(r: &wgpu_profiler::GpuTimerQueryResult, out: &mut Vec<PassTime>) {
        if let Some(t) = &r.time {
            out.push(PassTime { label: r.label.clone(), ms: (t.end - t.start) * 1000.0 });
        }
        for c in &r.nested_queries {
            push_tree(c, out);
        }
    }

    pub fn snapshot() -> (Vec<PassTime>, Vec<PassTime>) {
        let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(s) => (s.latest_nested.clone(), s.averages.averages()),
            None => (Vec::new(), Vec::new()),
        }
    }
}

#[cfg(feature = "gpu-profiler")]
pub use imp::Mark;
#[cfg(not(feature = "gpu-profiler"))]
pub type Mark = ();

/// Starts timing one pass or step. Does nothing without the feature.
#[cfg(feature = "gpu-profiler")]
pub fn begin(encoder: &mut wgpu::CommandEncoder, label: &str) -> Mark {
    imp::begin(encoder, label)
}
#[cfg(not(feature = "gpu-profiler"))]
pub fn begin(encoder: &mut wgpu::CommandEncoder, label: &str) -> Mark {
    let _ = (encoder, label);
}

/// Stops the timing started by `begin`.
#[cfg(feature = "gpu-profiler")]
pub fn end(encoder: &mut wgpu::CommandEncoder, mark: Mark) {
    imp::end(encoder, mark);
}
#[cfg(not(feature = "gpu-profiler"))]
pub fn end(encoder: &mut wgpu::CommandEncoder, mark: Mark) {
    let _ = (encoder, mark);
}

/// Creates the profiler if the device allows timestamps. Call once after the device exists.
#[cfg(feature = "gpu-profiler")]
pub fn init(device: &wgpu::Device, queue: &wgpu::Queue) {
    imp::init(device, queue);
}
#[cfg(not(feature = "gpu-profiler"))]
pub fn init(device: &wgpu::Device, queue: &wgpu::Queue) {
    let _ = (device, queue);
}

/// The frame's encoder, before it is finished: writes the timestamps out.
#[cfg(feature = "gpu-profiler")]
pub fn resolve(encoder: &mut wgpu::CommandEncoder) {
    imp::resolve(encoder);
}
#[cfg(not(feature = "gpu-profiler"))]
pub fn resolve(encoder: &mut wgpu::CommandEncoder) {
    let _ = encoder;
}

/// After the frame is submitted: collects finished frames.
#[cfg(feature = "gpu-profiler")]
pub fn end_frame() {
    imp::end_frame();
}
#[cfg(not(feature = "gpu-profiler"))]
pub fn end_frame() {}

/// (latest frame, averages since start). Both empty without the feature or timestamp support.
#[cfg(feature = "gpu-profiler")]
pub fn snapshot() -> (Vec<PassTime>, Vec<PassTime>) {
    imp::snapshot()
}
#[cfg(not(feature = "gpu-profiler"))]
pub fn snapshot() -> (Vec<PassTime>, Vec<PassTime>) {
    (Vec::new(), Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(label: &str, ms: f64) -> PassTime {
        PassTime { label: label.to_string(), ms }
    }

    #[test]
    fn averages_are_means_per_label() {
        let mut a = Averages::default();
        a.add_frame(&[pt("world", 2.0), pt("sky", 1.0)]);
        a.add_frame(&[pt("world", 4.0)]);
        let avg = a.averages();
        assert_eq!(avg, vec![pt("sky", 1.0), pt("world", 3.0)], "sky was seen once, world twice");
        assert_eq!(a.frames(), 2);
    }

    #[test]
    fn latest_is_only_the_last_frame() {
        let mut a = Averages::default();
        a.add_frame(&[pt("world", 2.0)]);
        a.add_frame(&[pt("post", 0.5)]);
        assert_eq!(a.latest(), &[pt("post", 0.5)]);
    }

    #[test]
    fn empty_averages_are_empty() {
        let a = Averages::default();
        assert!(a.averages().is_empty());
        assert_eq!(a.frames(), 0);
    }

}
