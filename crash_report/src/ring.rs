use std::collections::VecDeque;
use std::sync::{Mutex, TryLockError};

/// Text shown instead of the log when the lock is busy (the panicking thread may hold it).
const BUSY_LINE: &str = "<log unavailable: lock busy>";

/// The last `cap` log lines, shared between the logger and the panic hook.
pub struct SharedLogRing {
    cap: usize,
    lines: Mutex<VecDeque<String>>,
}

impl SharedLogRing {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            lines: Mutex::new(VecDeque::new()),
        }
    }

    /// Adds a line; the oldest lines are dropped beyond `cap`. A poisoned lock is still used.
    pub fn push(&self, line: String) {
        let mut guard = self.lines.lock().unwrap_or_else(|e| e.into_inner());
        guard.push_back(line);
        while guard.len() > self.cap {
            guard.pop_front();
        }
    }

    /// Copies the lines out. Never waits: a busy lock gives one "lock busy" line.
    pub fn snapshot(&self) -> Vec<String> {
        match self.lines.try_lock() {
            Ok(guard) => guard.iter().cloned().collect(),
            Err(TryLockError::Poisoned(e)) => e.into_inner().iter().cloned().collect(),
            Err(TryLockError::WouldBlock) => vec![BUSY_LINE.to_string()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn crash_ring_keeps_last_cap_lines() {
        let ring = SharedLogRing::new(100);
        for i in 1..=150 {
            ring.push(format!("line {i}"));
        }
        let lines = ring.snapshot();
        assert_eq!(lines.len(), 100);
        assert_eq!(lines.first().map(String::as_str), Some("line 51"));
        assert_eq!(lines.last().map(String::as_str), Some("line 150"));
    }

    #[test]
    fn crash_ring_busy_lock_does_not_block() {
        let ring = SharedLogRing::new(10);
        ring.push("a".to_string());
        let _held = ring.lines.lock().unwrap();
        assert_eq!(ring.snapshot(), vec![BUSY_LINE.to_string()]);
    }

    #[test]
    fn crash_ring_poisoned_lock_still_works() {
        let ring = Arc::new(SharedLogRing::new(10));
        let clone = Arc::clone(&ring);
        let result = std::thread::spawn(move || {
            let _guard = clone.lines.lock().unwrap();
            panic!("poison the lock");
        })
        .join();
        assert!(result.is_err());
        ring.push("after".to_string());
        assert_eq!(ring.snapshot(), vec!["after".to_string()]);
    }
}
