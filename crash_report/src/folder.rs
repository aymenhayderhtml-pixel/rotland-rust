use std::path::{Path, PathBuf};
use std::time::SystemTime;

// new: DECISIONS 2026-12-05 (UTC calendar maths, same as save/src/file.rs)
const SECS_PER_DAY: u64 = 86400;
const SECS_PER_HOUR: u64 = 3600;
const SECS_PER_MINUTE: u64 = 60;
// new: DECISIONS 2026-12-05 (slot files are slot1..slot3, save::Slots::COUNT)
const SLOT_COUNT: usize = 3;

/// Everything the crash folder needs. Plain data, no game types.
pub struct CrashInfo {
    pub message: String,
    pub location: String,
    pub backtrace: String,
    pub git_hash: String,
    pub unix_secs: u64,
    pub log_lines: Vec<String>,
}

/// Folder name for a Unix time, in UTC, like `2026-12-05_16-04-33`.
pub fn crash_folder_name(unix_secs: u64) -> String {
    let days = (unix_secs / SECS_PER_DAY) as i64;
    let rest = unix_secs % SECS_PER_DAY;
    let hour = rest / SECS_PER_HOUR;
    let minute = (rest % SECS_PER_HOUR) / SECS_PER_MINUTE;
    let second = rest % SECS_PER_MINUTE;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}_{hour:02}-{minute:02}-{second:02}")
}

/// Howard Hinnant's civil date algorithm: days since 1970-01-01 to (year, month, day).
pub fn civil_from_days(days: i64) -> (i64, u64, u64) {
    let z = days + 719468; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let era = if z >= 0 { z } else { z - 146096 } / 146097; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let doe = (z - era * 146097) as u64; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let mp = (5 * doy + 2) / 153; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let day = doy - (153 * mp + 2) / 5 + 1; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let month = if mp < 10 { mp + 3 } else { mp - 9 }; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let year = yoe as i64 + era * 400; // new: DECISIONS 2026-12-05 (UTC calendar maths)
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

/// Writes `<save_dir>/crashes/<stamp>/` with crash.txt, backtrace.txt, log_tail.txt and a save copy.
/// Never overwrites an existing folder (adds `_2`, `_3`, ...). Errors are returned, never panicked.
pub fn write_crash_folder(save_dir: &Path, info: &CrashInfo) -> std::io::Result<PathBuf> {
    let base = save_dir.join("crashes");
    std::fs::create_dir_all(&base)?;
    let folder = create_unique_folder(&base, &crash_folder_name(info.unix_secs))?;

    let save_line = copy_latest_save(save_dir, &folder);
    std::fs::write(folder.join("crash.txt"), crash_text(info, &save_line))?;
    std::fs::write(folder.join("backtrace.txt"), &info.backtrace)?;
    let mut tail = info.log_lines.join("\n");
    tail.push('\n');
    std::fs::write(folder.join("log_tail.txt"), tail)?;
    Ok(folder)
}

fn create_unique_folder(base: &Path, stamp: &str) -> std::io::Result<PathBuf> {
    let mut n = 1;
    loop {
        let name = if n == 1 {
            stamp.to_string()
        } else {
            format!("{stamp}_{n}")
        };
        let path = base.join(name);
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Copies the most recently changed slot file into the folder. Returns one status line.
/// A copy error is reported in that line, never as a failure of the whole write.
fn copy_latest_save(save_dir: &Path, folder: &Path) -> String {
    let Some(source) = latest_slot_file(save_dir) else {
        let note = format!("No save file found in {}.\n", save_dir.display());
        return match std::fs::write(folder.join("save_copy.txt"), note) {
            Ok(()) => "save_copy: none (see save_copy.txt)".to_string(),
            Err(e) => format!("save_copy: failed to write note: {e}"),
        };
    };
    let name = source.file_name().unwrap_or_default().to_os_string();
    let dest_dir = folder.join("save_copy");
    let result = std::fs::create_dir_all(&dest_dir)
        .and_then(|()| std::fs::copy(&source, dest_dir.join(&name)));
    match result {
        Ok(_) => format!("save_copy: {} copied", name.to_string_lossy()),
        Err(e) => format!("save_copy: failed for {}: {e}", name.to_string_lossy()),
    }
}

fn latest_slot_file(save_dir: &Path) -> Option<PathBuf> {
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for n in 1..=SLOT_COUNT {
        let path = save_dir.join(format!("slot{n}.json"));
        let Ok(modified) = std::fs::metadata(&path).and_then(|m| m.modified()) else {
            continue;
        };
        if best.as_ref().is_none_or(|(time, _)| modified > *time) {
            best = Some((modified, path));
        }
    }
    best.map(|(_, path)| path)
}

fn crash_text(info: &CrashInfo, save_line: &str) -> String {
    format!(
        "message: {}\nlocation: {}\ngit: {}\ntime_unix: {}\ntime_utc: {}\n{}\n",
        info.message,
        info.location,
        info.git_hash,
        info.unix_secs,
        crash_folder_name(info.unix_secs),
        save_line,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("crash_{}_{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn info(unix_secs: u64) -> CrashInfo {
        CrashInfo {
            message: "boom".to_string(),
            location: "src/x.rs:1".to_string(),
            backtrace: "frame 0".to_string(),
            git_hash: "abc123".to_string(),
            unix_secs,
            log_lines: vec!["one".to_string(), "two".to_string()],
        }
    }

    #[test]
    fn crash_folder_name_is_utc_stamp() {
        assert_eq!(crash_folder_name(0), "1970-01-01_00-00-00");
        assert_eq!(crash_folder_name(1_800_000_000), "2027-01-15_08-00-00");
    }

    #[test]
    fn civil_from_days_matches_known_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(20_794), (2026, 12, 7));
        assert_eq!(civil_from_days(47_541), (2100, 3, 1));
    }

    #[test]
    fn crash_writes_three_files_and_save_copy() {
        let save_dir = scratch("three");
        std::fs::write(save_dir.join("slot1.json"), "{}").unwrap();
        let folder = write_crash_folder(&save_dir, &info(0)).unwrap();
        let crash = std::fs::read_to_string(folder.join("crash.txt")).unwrap();
        assert!(crash.contains("boom"));
        assert!(crash.contains("abc123"));
        assert!(folder.join("backtrace.txt").is_file());
        assert_eq!(
            std::fs::read_to_string(folder.join("log_tail.txt")).unwrap(),
            "one\ntwo\n"
        );
        assert!(folder.join("save_copy").join("slot1.json").is_file());
        let _ = std::fs::remove_dir_all(&save_dir);
    }

    #[test]
    fn crash_no_save_writes_note_not_error() {
        let save_dir = scratch("nosave");
        let folder = write_crash_folder(&save_dir, &info(0)).unwrap();
        assert!(folder.join("save_copy.txt").is_file());
        let _ = std::fs::remove_dir_all(&save_dir);
    }

    #[test]
    fn crash_never_overwrites_existing_folder() {
        let save_dir = scratch("twice");
        let first = write_crash_folder(&save_dir, &info(0)).unwrap();
        let second = write_crash_folder(&save_dir, &info(0)).unwrap();
        assert_ne!(first, second);
        assert!(second.ends_with("1970-01-01_00-00-00_2"));
        let _ = std::fs::remove_dir_all(&save_dir);
    }

    #[test]
    fn crash_unwritable_dir_returns_error() {
        let save_dir = scratch("blocked");
        let file = save_dir.join("not_a_folder");
        std::fs::write(&file, "x").unwrap();
        assert!(write_crash_folder(&file, &info(0)).is_err());
        let _ = std::fs::remove_dir_all(&save_dir);
    }
}
