//! The bug note (v3.1 T1): after F10 a box waits for one line of text. Enter writes `note.txt`
//! into the snapshot folder, Esc closes without one. While the box is open the game takes no input.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use engine::egui;
use rotland_ui::bug_note::{self, NoteAction};

/// The snapshot folder waiting for a note, and the text typed so far.
struct Pending {
    dir: PathBuf,
    text: String,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn lock() -> MutexGuard<'static, Option<Pending>> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner())
}

/// Opens the box for the snapshot folder `dir`.
pub fn open(dir: PathBuf) {
    *lock() = Some(Pending { dir, text: String::new() });
}

/// True while the box is open (the game ignores its input then).
pub fn is_open() -> bool {
    lock().is_some()
}

/// Draws the box and saves or closes it. Returns the toast text when the box closed with a save.
pub fn draw(ctx: &egui::Context) -> Option<String> {
    let mut guard = lock();
    let pending = guard.as_mut()?;
    match bug_note::draw(ctx, &mut pending.text) {
        NoteAction::None => None,
        NoteAction::Cancel => {
            *guard = None;
            None
        }
        NoteAction::Save => {
            let result = std::fs::write(pending.dir.join("note.txt"), format!("{}\n", pending.text.trim()));
            *guard = None;
            match result {
                Ok(()) => Some("Saved bug note".to_string()),
                Err(e) => {
                    log::warn!("bug note not saved: {e}");
                    Some("Bug note not saved".to_string())
                }
            }
        }
    }
}
