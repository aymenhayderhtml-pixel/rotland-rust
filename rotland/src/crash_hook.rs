//! Panic hook: writes a `crashes/<stamp>/` folder in the save folder (R70-06).
//! The old hook still runs first, so the panic message still prints.
//! Never unwraps, never panics, never waits for a lock.
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crash_report::{CrashInfo, SharedLogRing};

/// Installs the hook. `save_dir` is the same folder the saves use (`--save-dir` or the default).
pub fn install(save_dir: PathBuf, ring: Arc<SharedLogRing>) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        previous(info);
        let location = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let crash = CrashInfo {
            message: crash_report::panic_message(info.payload()),
            location,
            backtrace: std::backtrace::Backtrace::force_capture().to_string(),
            git_hash: env!("ROTLAND_GIT_HASH").to_string(),
            unix_secs: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_secs()),
            log_lines: ring.snapshot(),
        };
        match crash_report::write_crash_folder(&save_dir, &crash) {
            Ok(folder) => eprintln!("crash report written to {}", folder.display()),
            Err(e) => eprintln!("crash report could not be written: {e}"),
        }
    }));
}
