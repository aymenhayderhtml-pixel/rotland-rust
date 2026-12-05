//! Logger that also keeps the last log lines for the crash folder (R70-06).
//! Lines are printed exactly as env_logger prints them, and copied into a ring.
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crash_report::SharedLogRing;

/// The filter text the game has always used (was in `main`).
const DEFAULT_FILTER: &str = "info,wgpu_core=warn,wgpu_hal=warn";
/// Used when `data/crash.json` cannot be read: no log tail in the crash folder.
const FALLBACK_LOG_LINES: usize = 0;

/// Wraps env_logger: filters and prints as before, and copies each printed line to the ring.
pub struct RingLogger {
    inner: env_logger::Logger,
    ring: Arc<SharedLogRing>,
}

impl log::Log for RingLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        self.inner.enabled(metadata)
    }

    fn log(&self, record: &log::Record) {
        if !self.inner.matches(record) {
            return;
        }
        let line = format_line(record);
        crate::bug_snapshot::events::push(line.clone());
        self.ring.push(line);
        self.inner.log(record);
    }

    fn flush(&self) {
        self.inner.flush();
    }
}

// new: DECISIONS 2026-12-05 (clock of the day, UTC: seconds per day)
const SECS_PER_DAY: u64 = 86_400;
// new: DECISIONS 2026-12-05 (clock of the day, UTC: seconds per hour)
const SECS_PER_HOUR: u64 = 3_600;
// new: DECISIONS 2026-12-05 (clock of the day, UTC: seconds per minute)
const SECS_PER_MINUTE: u64 = 60;

/// `HH:MM:SS LEVEL target: message`. The time is UTC (the clock of the day, not local time).
fn format_line(record: &log::Record) -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() % SECS_PER_DAY);
    format!(
        "{:02}:{:02}:{:02} {:<5} {}: {}",
        secs / SECS_PER_HOUR,
        secs / SECS_PER_MINUTE % SECS_PER_MINUTE,
        secs % SECS_PER_MINUTE,
        record.level(),
        record.target(),
        record.args()
    )
}

/// Ring size from `data/crash.json` (`logLines`). Logs a warning and returns 0 when it cannot be read.
pub fn log_lines_from_data() -> usize {
    let path = paths::repo_path("data/crash.json");
    let parsed = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|text| {
            crash_report::CrashConfig::from_json(&text).map_err(|e| e.to_string())
        });
    match parsed {
        Ok(config) => config.log_lines,
        Err(e) => {
            log::warn!("crash log tail off: cannot read {}: {e}", path.display());
            FALLBACK_LOG_LINES
        }
    }
}

/// Installs the logger. Call once, first thing in `main`.
pub fn install(ring: Arc<SharedLogRing>) -> Result<(), log::SetLoggerError> {
    let inner = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(DEFAULT_FILTER))
        .build();
    log::set_max_level(inner.filter());
    log::set_boxed_logger(Box::new(RingLogger { inner, ring }))
}
