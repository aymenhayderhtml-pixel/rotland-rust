crash_report/src/config.rs
pub struct CrashConfig { log_lines: usize } // Settings read from `data/crash.json`.
CrashConfig::from_json(text: &str) -> Result<Self, serde_json::Error>

crash_report/src/folder.rs
pub struct CrashInfo { message: String, location: String, backtrace: String, git_hash: String, unix_secs: u64, log_lines: Vec<String> } // Everything the crash folder needs. Plain data, no game types.
pub fn crash_folder_name(unix_secs: u64) -> String // Folder name for a Unix time, in UTC, like `2026-12-05_16-04-33`.
pub fn civil_from_days(days: i64) -> (i64, u64, u64) // Howard Hinnant's civil date algorithm: days since 1970-01-01 to (year, month, day).
pub fn write_crash_folder(save_dir: &Path, info: &CrashInfo) -> std::io::Result<PathBuf> // Writes `<save_dir>/crashes/<stamp>/` with crash.txt, backtrace.txt, log_tail.txt and a save copy.

crash_report/src/lib.rs
pub mod config
pub mod folder
pub mod panic
pub mod ring

crash_report/src/panic.rs
pub fn panic_message(payload: &(dyn Any + Send)) -> String // Turns a panic payload into text. Covers `&str`, `String`, and anything else.

crash_report/src/ring.rs
pub struct SharedLogRing { cap: usize, lines: Mutex<VecDeque<String>> } // The last `cap` log lines, shared between the logger and the panic hook.
SharedLogRing::new(cap: usize) -> Self
SharedLogRing::push(&self, line: String) // Adds a line; the oldest lines are dropped beyond `cap`. A poisoned lock is still used.
SharedLogRing::snapshot(&self) -> Vec<String> // Copies the lines out. Never waits: a busy lock gives one "lock busy" line.
