//! Save backups: keeps the last few good copies of each slot file (`slot1.json.bak1` is the newest).
//! Pure file logic. A broken or missing main file is never copied into the backups.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::SaveError;
use crate::file::SaveFile;
use crate::slots::Slots;

/// Backup settings, read from `data/save_backup.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupConfig {
    pub keep_count: usize,
}

impl BackupConfig {
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}

/// Path of backup number `n` for the main file: `<main>.bak<n>`.
pub fn backup_path(main: &Path, n: usize) -> PathBuf {
    PathBuf::from(format!("{}.bak{n}", main.display()))
}

/// Shifts the backups up by one (dropping the oldest) and copies `main` to `bak1`.
/// Does nothing if `keep` is 0 or `main` does not exist. Never renames or deletes `main`.
pub fn rotate(main: &Path, keep: usize) -> std::io::Result<()> {
    if keep == 0 || !main.exists() {
        return Ok(());
    }
    let oldest = backup_path(main, keep);
    if oldest.exists() {
        std::fs::remove_file(&oldest)?;
    }
    for i in (1..keep).rev() {
        let from = backup_path(main, i);
        if from.exists() {
            std::fs::rename(&from, backup_path(main, i + 1))?;
        }
    }
    std::fs::copy(main, backup_path(main, 1))?;
    Ok(())
}

/// Rotates the backups only when the current main file is a good save.
/// Errors are ignored: a failed backup must never stop the real save.
pub fn rotate_if_good(main: &Path, keep: usize) {
    let Ok(text) = std::fs::read_to_string(main) else {
        return;
    };
    if SaveFile::from_json_str(&text).is_ok() {
        let _ = rotate(main, keep);
    }
}

/// The first of `bak1..bakN` whose text passes `parses` (`bak1` is the newest), with its number.
pub fn newest_good(
    main: &Path,
    keep: usize,
    parses: impl Fn(&str) -> bool,
) -> Option<(usize, String)> {
    (1..=keep).find_map(|n| {
        let text = std::fs::read_to_string(backup_path(main, n)).ok()?;
        parses(&text).then_some((n, text))
    })
}

/// Removes `bak1..bakN` (missing files are ignored).
pub fn remove_all(main: &Path, keep: usize) {
    for n in 1..=keep {
        let _ = std::fs::remove_file(backup_path(main, n));
    }
}

impl Slots {
    /// Keeps `keep` backup copies of each slot file (0 = no backups, the default).
    pub fn with_backups(mut self, keep: usize) -> Self {
        self.keep = keep;
        self
    }

    /// Reads the main file if it is good, else the newest good backup, else returns the main file's error.
    pub fn read_with_source(&self, slot: usize) -> Result<LoadedSave, SaveError> {
        let path = self.path_for(slot)?;
        let main_err = match read_main(&path, slot) {
            Ok(file) => return Ok(LoadedSave { file, from_backup: None }),
            Err(e) => e,
        };
        let parses = |t: &str| SaveFile::from_json_str(t).is_ok();
        if let Some((n, text)) = newest_good(&path, self.keep, parses) {
            let file = SaveFile::from_json_str(&text)?;
            return Ok(LoadedSave { file, from_backup: Some(n) });
        }
        Err(main_err)
    }
}

/// A loaded save and where it came from.
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedSave {
    pub file: SaveFile,
    /// `None` = the main file, `Some(n)` = `bak<n>`.
    pub from_backup: Option<usize>,
}

fn read_main(path: &Path, slot: usize) -> Result<SaveFile, SaveError> {
    if !path.is_file() {
        return Err(SaveError::SlotNotFound(slot));
    }
    let content = std::fs::read_to_string(path)?;
    SaveFile::from_json_str(&content)
}
