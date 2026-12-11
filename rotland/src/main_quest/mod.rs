//! V10 N5: wires the main story "What happened at Sector 4" into play. A found story item
//! reads its note (a journal page and the HUD text), finishing an act gives its reward, and the
//! final act shows the ending. Rules live in `game::main_quest`; numbers in data/main_quest.json.

use game::items::Inventory;
use game::journal::{Journal, JournalCategory};
use game::main_quest::{MainQuestConfig, MainQuestState, QuestEvent, QuestItem};

/// The story config (None if data/main_quest.json is broken) and the player's progress.
pub struct MainQuest {
    config: Option<MainQuestConfig>,
    state: MainQuestState,
}

impl MainQuest {
    pub fn load() -> Self {
        let config = MainQuestConfig::from_repo()
            .map_err(|e| log::warn!("main quest: {e}"))
            .ok();
        Self { config, state: MainQuestState::new() }
    }

    pub fn state(&self) -> &MainQuestState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut MainQuestState {
        &mut self.state
    }

    /// The inside world the map should pin next (the current act's world).
    pub fn pin_world(&self) -> Option<&str> {
        self.config.as_ref().and_then(|c| self.state.pin_world(c))
    }

    /// Handles one picked-up item. Returns the lines to show on the HUD (empty for other items).
    pub fn on_pickup(&mut self, item_id: &str, inventory: &mut Inventory, journal: &mut Journal) -> Vec<String> {
        let Some(config) = self.config.as_ref() else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        for event in self.state.record_item(config, item_id) {
            match event {
                QuestEvent::NoteRead { note_id, title, text } => {
                    let _ = journal.unlock(JournalCategory::Notes, &note_id);
                    lines.push(format!("{title}: {text}"));
                }
                QuestEvent::ActDone { title, reward, .. } => {
                    give(&reward, inventory);
                    lines.push(format!("{title} complete. The next place is marked on your map."));
                }
                QuestEvent::Finished { title, text, choices, reward } => {
                    give(&reward, inventory);
                    lines.push(format!("{title}: {text}"));
                    lines.extend(choices.iter().map(|c| format!("- {}", c.text)));
                }
            }
        }
        lines
    }

    /// The player's answer on the final radio. Returns the text to show, if the choice was taken.
    pub fn choose(&mut self, choice_id: &str) -> Option<String> {
        let config = self.config.as_ref()?;
        self.state.choose(config, choice_id)
    }
}

fn give(items: &[QuestItem], inventory: &mut Inventory) {
    for item in items {
        inventory.add(&item.item, item.count);
    }
}
