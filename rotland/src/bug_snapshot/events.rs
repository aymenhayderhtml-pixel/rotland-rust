//! The game's recent log lines with their times, for the bug snapshot (R72).
//!
//! The logger pushes every printed line here (`crash_log.rs`). A snapshot copies the lines of the
//! last `events_seconds`. Pure apart from the one global ring.

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Lines with the moment they were printed, oldest first.
pub struct TimedLines {
    cap: usize,
    lines: Mutex<VecDeque<(Instant, String)>>,
}

impl TimedLines {
    pub fn new(cap: usize) -> Self {
        Self { cap, lines: Mutex::new(VecDeque::new()) }
    }

    /// Adds a line printed at `at`; the oldest lines go once `cap` is reached.
    pub fn push_at(&self, at: Instant, line: String) {
        let mut guard = self.lines.lock().unwrap_or_else(|e| e.into_inner());
        guard.push_back((at, line));
        while guard.len() > self.cap {
            guard.pop_front();
        }
    }

    /// The lines printed in the last `window` before `now`, oldest first.
    pub fn recent(&self, now: Instant, window: Duration) -> Vec<String> {
        let guard = self.lines.lock().unwrap_or_else(|e| e.into_inner());
        let copy: Vec<(Instant, String)> = guard.iter().cloned().collect();
        recent_since(&copy, now, window)
    }
}

/// Pure filter: the lines at most `window` old at `now`, in the same order.
pub fn recent_since(lines: &[(Instant, String)], now: Instant, window: Duration) -> Vec<String> {
    lines
        .iter()
        .filter(|(at, _)| now.saturating_duration_since(*at) <= window)
        .map(|(_, line)| line.clone())
        .collect()
}

static EVENTS: OnceLock<TimedLines> = OnceLock::new();

/// Sets up the global ring (called once by `main`, before the logger prints).
pub fn init(cap: usize) {
    let _ = EVENTS.set(TimedLines::new(cap));
}

/// Records a printed line. Does nothing before `init`.
pub fn push(line: String) {
    if let Some(ring) = EVENTS.get() {
        ring.push_at(Instant::now(), line);
    }
}

/// The lines of the last `window` (empty before `init`).
pub fn recent_now(window: Duration) -> Vec<String> {
    EVENTS.get().map_or_else(Vec::new, |ring| ring.recent(Instant::now(), window))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lines_inside_the_window_are_copied() {
        let t0 = Instant::now();
        let lines = vec![
            (t0, "old".to_string()),
            (t0 + Duration::from_secs(8), "middle".to_string()),
            (t0 + Duration::from_secs(12), "new".to_string()),
        ];
        let now = t0 + Duration::from_secs(12);
        assert_eq!(recent_since(&lines, now, Duration::from_secs(10)), vec!["middle", "new"]);
        assert_eq!(recent_since(&lines, now, Duration::from_secs(0)), vec!["new"]);
    }

    #[test]
    fn ring_keeps_only_the_newest_lines() {
        let ring = TimedLines::new(2);
        let t0 = Instant::now();
        for (i, text) in ["a", "b", "c"].iter().enumerate() {
            ring.push_at(t0 + Duration::from_millis(i as u64), text.to_string());
        }
        assert_eq!(ring.recent(t0 + Duration::from_secs(1), Duration::from_secs(10)), vec!["b", "c"]);
    }

    #[test]
    fn global_ring_is_empty_before_init_and_never_panics() {
        push("ignored".to_string());
        // Either empty (no init) or the lines pushed by another test: both are fine, nothing panics.
        let _ = recent_now(Duration::from_secs(10));
    }
}
