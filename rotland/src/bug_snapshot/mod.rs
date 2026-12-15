//! Bug snapshot (R72): one key (F10) saves a folder with a picture, the game state, a copy of the
//! save, the last 10 seconds of log lines, the FPS and the position. The `report-issue` skill reads
//! the newest folder. Scenes can ask for one with `setup.bug_snapshot_after_s`.

pub mod events;
pub mod folder;
pub mod note; // new: v3.1 T1 bug note box after F10

use std::path::PathBuf;

use serde::Deserialize;

pub use folder::SnapshotState;

/// The key that takes a snapshot (shown in the F1 panel).
pub const KEY_LABEL: &str = "F10";

/// Numbers from `data/bug_snapshot.json`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotConfig {
    /// How many seconds of log lines go into `events.txt`.
    pub events_seconds: f32,
    /// Cap on the lines kept in memory for those seconds.
    pub max_event_lines: usize,
}

impl SnapshotConfig {
    /// Reads `data/bug_snapshot.json`. A broken file falls back to the built-in values and logs why.
    pub fn load() -> Self {
        let path = paths::repo_path("data/bug_snapshot.json");
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| {
            serde_json::from_str::<SnapshotConfig>(&t).map_err(|e| e.to_string())
        }) {
            Ok(cfg) => cfg,
            Err(e) => {
                log::warn!("bug snapshot: {} not used ({e})", path.display());
                Self { events_seconds: 10.0, max_event_lines: 3000 }
            }
        }
    }
}

/// Writes one snapshot folder under `save_dir` and returns it. `save_copy` is copied in as `save.json`.
pub fn write_snapshot(
    save_dir: &std::path::Path,
    state: &SnapshotState,
    events: &[String],
    save_copy: Option<PathBuf>,
) -> std::io::Result<PathBuf> {
    let name = folder::snapshot_folder_name(state.taken_at_unix);
    let dir = folder::create_snapshot_folder(save_dir, &name)?;
    folder::write_text_files(&dir, state, events)?;
    if let Some(src) = save_copy {
        std::fs::copy(src, dir.join("save.json"))?;
    }
    Ok(dir)
}
