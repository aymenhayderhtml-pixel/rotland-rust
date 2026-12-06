//! R79: CPU milliseconds per phase summed over the whole run, so the benchmark can say where the time goes.
//! `timing.rs` adds to it from `record_phase`; `start_frame` counts frames. Reads are averages per frame.

use std::cell::RefCell;
use std::collections::BTreeMap;

#[derive(Default)]
struct Totals {
    frames: u64,
    phases: BTreeMap<String, f64>,
}

thread_local! {
    static TOTALS: RefCell<Totals> = RefCell::new(Totals::default());
}

/// One frame has started (the divisor of the averages).
pub fn frame_started() {
    TOTALS.with(|t| t.borrow_mut().frames += 1);
}

/// Adds `ms` to a named phase.
pub fn add_phase(phase: &str, ms: f64) {
    TOTALS.with(|t| {
        let mut t = t.borrow_mut();
        *t.phases.entry(phase.to_string()).or_insert(0.0) += ms;
    });
}

/// Average milliseconds per frame of every named phase. Nested phases (such as "zombie AI" inside
/// "zombies/actors") are listed too. Empty before the first frame.
pub fn cumulative_phase_averages_ms() -> BTreeMap<String, f64> {
    TOTALS.with(|t| {
        let t = t.borrow();
        if t.frames == 0 {
            return BTreeMap::new();
        }
        t.phases.iter().map(|(k, v)| (k.clone(), v / t.frames as f64)).collect()
    })
}
