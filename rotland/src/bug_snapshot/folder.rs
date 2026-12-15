//! The snapshot folder (R72): `<save folder>/snapshots/<time>/` with a state file, the last log lines,
//! a copy of the save and (later) the picture. Pure naming and reading helpers plus the writer.

use std::path::{Path, PathBuf};

use serde::Serialize;

/// The game state written to `state.json`.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct SnapshotState {
    pub taken_at_unix: u64,
    pub scene: String,
    pub fps: f32,
    pub position: [f32; 3],
    pub yaw_deg: f32,
    pub hour: f32,
    pub sim_seconds: f32,
    pub active_slot: u8,
    pub event_seconds: f32,
    pub note: String,
}

/// The name of a snapshot folder for a Unix time (UTC), the same form as the crash folders.
pub fn snapshot_folder_name(unix_secs: u64) -> String {
    crash_report::crash_folder_name(unix_secs)
}

/// Creates `<save_dir>/snapshots/<name>` (adding `-2`, `-3`... when the name is taken).
pub fn create_snapshot_folder(save_dir: &Path, folder: &str) -> std::io::Result<PathBuf> {
    create_snapshot_folder_in(&save_dir.join("snapshots"), folder)
}

/// Creates `<base>/<name>` (adding `-2`, `-3`... when the name is taken).
pub fn create_snapshot_folder_in(base: &Path, folder: &str) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(base)?;
    let mut n = 1;
    loop {
        let name = if n == 1 { folder.to_string() } else { format!("{folder}-{n}") };
        let dir = base.join(name);
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// The newest snapshot folder in `<save_dir>/snapshots` (names sort by time), if any.
/// The `report-issue` skill finds it the same way (newest name in the folder).
#[cfg(test)]
pub fn newest_snapshot(save_dir: &Path) -> Option<PathBuf> {
    let base = save_dir.join("snapshots");
    let mut names: Vec<String> = std::fs::read_dir(&base)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names.last().map(|n| base.join(n))
}

/// One line for `summary.txt` (v3.1 T1): where the player stood and how the game was doing.
/// An empty territory or inside name prints as `-`.
pub fn summary_line(
    position: [f32; 3],
    territory: &str,
    inside: &str,
    hour: f32,
    fps: f32,
    errors: usize,
) -> String {
    let or_dash = |s: &str| if s.is_empty() { "-".to_string() } else { s.to_string() };
    format!(
        "pos={:.1},{:.1} territory={} inside={} hour={:.1} fps={:.0} errors={errors}",
        position[0],
        position[2],
        or_dash(territory),
        or_dash(inside),
        hour,
        fps
    )
}

/// How many of the log lines are errors (the logger prints `HH:MM:SS ERROR target: msg`).
pub fn count_errors(events: &[String]) -> usize {
    events.iter().filter(|l| l.contains(" ERROR")).count()
}

/// Writes `summary.txt` (one line) into `dir`.
pub fn write_summary(dir: &Path, line: &str) -> std::io::Result<()> {
    std::fs::write(dir.join("summary.txt"), format!("{line}\n"))
}

/// Writes `state.json` and `events.txt` into `dir`.
pub fn write_text_files(dir: &Path, state: &SnapshotState, events: &[String]) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(state).map_err(std::io::Error::other)?;
    std::fs::write(dir.join("state.json"), json)?;
    std::fs::write(dir.join("events.txt"), events.join("\n") + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_name_is_utc_and_sorts_by_time() {
        assert_eq!(snapshot_folder_name(0), "1970-01-01_00-00-00");
        let earlier = snapshot_folder_name(951_782_400);
        let later = snapshot_folder_name(951_782_401);
        assert!(earlier < later, "{earlier} {later}");
    }

    #[test]
    fn a_taken_name_gets_a_number() {
        let dir = std::env::temp_dir().join(format!("rotland-snap-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let a = create_snapshot_folder(&dir, "x").expect("first");
        let b = create_snapshot_folder(&dir, "x").expect("second");
        assert!(a.ends_with("x") && b.ends_with("x-2"), "{a:?} {b:?}");
        assert_eq!(newest_snapshot(&dir), Some(dir.join("snapshots").join("x-2")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn summary_line_has_fields_and_dashes() {
        let line = summary_line([1.25, 9.0, -4.5], "", "", 13.0, 61.4, 2);
        assert_eq!(line, "pos=1.2,-4.5 territory=- inside=- hour=13.0 fps=61 errors=2");
        assert_eq!(count_errors(&["1 INFO a".into(), "2 ERROR b: x".into()]), 1);
    }

    #[test]
    fn state_file_holds_the_fields() {
        let dir = std::env::temp_dir().join(format!("rotland-snap-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("dir");
        let state = SnapshotState {
            taken_at_unix: 5,
            scene: "camp".into(),
            fps: 61.5,
            position: [1.0, 2.0, 3.0],
            yaw_deg: 90.0,
            hour: 12.0,
            sim_seconds: 2.0,
            active_slot: 1,
            event_seconds: 10.0,
            note: "test".into(),
        };
        write_text_files(&dir, &state, &["12:00:00 INFO x".to_string()]).expect("write");
        let text = std::fs::read_to_string(dir.join("state.json")).expect("state");
        assert!(text.contains("\"fps\": 61.5") && text.contains("\"scene\": \"camp\""), "{text}");
        assert_eq!(std::fs::read_to_string(dir.join("events.txt")).expect("events"), "12:00:00 INFO x\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
