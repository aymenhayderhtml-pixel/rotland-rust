use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::config::{MainQuestConfig, QuestChoice, QuestItem};

/// What happened when the player found a story item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuestEvent {
    /// A note or tape was read: show its text and add a journal page.
    NoteRead { note_id: String, title: String, text: String },
    /// Every note of an act is found: give the reward, pin the next place.
    ActDone { act_id: String, title: String, reward: Vec<QuestItem> },
    /// The last act is done: show the ending and its choices.
    Finished { title: String, text: String, choices: Vec<QuestChoice>, reward: Vec<QuestItem> },
}

/// The player's progress through the story. Only ids are kept; the text comes from the config.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MainQuestState {
    read: BTreeSet<String>,
    done_acts: BTreeSet<String>,
    choice: Option<String>,
}

impl MainQuestState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_read(&self, note_id: &str) -> bool {
        self.read.contains(note_id)
    }

    pub fn is_act_done(&self, act_id: &str) -> bool {
        self.done_acts.contains(act_id)
    }

    /// The first act not yet finished. None once the story is over.
    pub fn current_act<'a>(&self, config: &'a MainQuestConfig) -> Option<&'a super::config::QuestAct> {
        config.acts.iter().find(|act| !self.done_acts.contains(&act.id))
    }

    /// The inside world the map pins: the current act's world.
    pub fn pin_world<'a>(&self, config: &'a MainQuestConfig) -> Option<&'a str> {
        self.current_act(config).map(|act| act.world.as_str())
    }

    /// True when every act is finished.
    pub fn is_finished(&self, config: &MainQuestConfig) -> bool {
        config.acts.iter().all(|act| self.done_acts.contains(&act.id))
    }

    /// The choice the player made on the final radio, if any.
    pub fn chosen(&self) -> Option<&str> {
        self.choice.as_deref()
    }

    /// Records a found story item. Returns the events it caused (none for other items or repeats).
    pub fn record_item(&mut self, config: &MainQuestConfig, item_id: &str) -> Vec<QuestEvent> {
        let Some((act, note)) = config.note(item_id) else {
            return Vec::new();
        };
        if !self.read.insert(note.id.clone()) {
            return Vec::new();
        }
        let mut events = vec![QuestEvent::NoteRead {
            note_id: note.id.clone(),
            title: note.title.clone(),
            text: note.text.clone(),
        }];
        let act_complete = act.notes.iter().all(|n| self.read.contains(&n.id));
        if act_complete && self.done_acts.insert(act.id.clone()) {
            events.push(QuestEvent::ActDone {
                act_id: act.id.clone(),
                title: act.title.clone(),
                reward: act.reward.clone(),
            });
            if self.is_finished(config) {
                events.push(QuestEvent::Finished {
                    title: config.ending.title.clone(),
                    text: config.ending.text.clone(),
                    choices: config.ending.choices.clone(),
                    reward: config.ending.reward.clone(),
                });
            }
        }
        events
    }

    /// Records the final radio choice. Returns the choice's text, or None if the story is not over,
    /// the choice is unknown, or a choice was already made.
    pub fn choose(&mut self, config: &MainQuestConfig, choice_id: &str) -> Option<String> {
        if self.choice.is_some() || !self.is_finished(config) {
            return None;
        }
        let choice = config.choice(choice_id)?;
        self.choice = Some(choice.id.clone());
        Some(choice.text.clone())
    }
}
