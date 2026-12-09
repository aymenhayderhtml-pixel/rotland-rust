//! The auto journal (V10 P6): one page per topic, entries unlock the first time the player
//! sees or does the thing. All text lives in data/journal.json; the save keeps only the ids
//! of the unlocked entries.

mod category;
mod data;
mod entry;
mod state;

#[cfg(test)]
mod tests;

pub use category::JournalCategory;
pub use data::{JournalData, SeeDistances};
pub use entry::JournalEntry;
pub use state::{JOURNAL_SAVE_ID, Journal};
