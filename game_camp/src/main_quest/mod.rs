//! V10 N5: the main story "What happened at Sector 4". Pure rules: which notes are read,
//! which acts are done, the pinned place and the final choice. Text and places live in
//! data/main_quest.json; the rotland side shows the events and gives the rewards.

mod config;
mod save;
mod state;

#[cfg(test)]
mod tests;

pub use config::{MainQuestConfig, QuestAct, QuestChoice, QuestEnding, QuestItem, QuestNote, QuestProps};
pub use save::SAVE_ID;
pub use state::{MainQuestState, QuestEvent};
