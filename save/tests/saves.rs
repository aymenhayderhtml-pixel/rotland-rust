#![allow(clippy::field_reassign_with_default)]
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "saves/compat.rs"]
mod compat;
#[path = "saves/roundtrip.rs"]
mod roundtrip;
#[path = "saves/slots.rs"]
mod slots;

static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(1);

const PRE_R46A_SAVE: &str = include_str!("fixtures/pre_r46a_save.json");

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(name: &str) -> Self {
        let count = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("rotland_save_test_{name}_{stamp}_{count}"));
        std::fs::create_dir_all(&path).expect("failed to create temp test directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
