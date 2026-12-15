use serde::{Deserialize, Serialize};

/// One item given out as a reward (an item id from data/items.json).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestItem {
    pub item: String,
    pub count: u32,
}

/// The small props drawn for a note or a tape on the ground (data/main_quest.json `props`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestProps {
    /// Model of a written note (a paper sheet).
    pub note: String,
    /// Model of a radio tape (an open tape case).
    pub tape: String,
    /// Size of both props (1 = the model's own size).
    pub scale: f32,
}

impl Default for QuestProps {
    fn default() -> Self {
        // data: main_quest.json props
        Self { note: "body_sheet".into(), tape: "suitcase_open".into(), scale: 0.25 }
    }
}

/// One note or tape. Its `id` is also its item id and its journal id.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestNote {
    pub id: String,
    pub title: String,
    pub text: String,
    /// Metres in the act world's own frame.
    pub pos: [f32; 3],
}

/// One act of the story, told in one inside world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QuestAct {
    pub id: String,
    pub title: String,
    pub world: String,
    pub notes: Vec<QuestNote>,
    #[serde(default)]
    pub reward: Vec<QuestItem>,
}

/// One answer on the final radio.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestChoice {
    pub id: String,
    pub text: String,
}

/// The ending after the last act.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestEnding {
    pub title: String,
    pub text: String,
    pub choices: Vec<QuestChoice>,
    #[serde(default)]
    pub reward: Vec<QuestItem>,
}

/// The whole story from data/main_quest.json.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MainQuestConfig {
    pub title: String,
    pub acts: Vec<QuestAct>,
    pub ending: QuestEnding,
    /// The props drawn for notes and tapes on the ground.
    #[serde(default)]
    pub props: QuestProps,
}

impl MainQuestConfig {
    /// Parses and checks the JSON text of data/main_quest.json.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let config: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        config.validate()?;
        Ok(config)
    }

    /// Reads the repo's data/main_quest.json.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/main_quest.json");
        let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Finds a note by id, with the act it belongs to.
    pub fn note(&self, id: &str) -> Option<(&QuestAct, &QuestNote)> {
        self.acts
            .iter()
            .find_map(|act| act.notes.iter().find(|n| n.id == id).map(|n| (act, n)))
    }

    /// Finds an ending choice by id.
    pub fn choice(&self, id: &str) -> Option<&QuestChoice> {
        self.ending.choices.iter().find(|c| c.id == id)
    }

    /// The prop model drawn for `note` on the ground: the tape model for tapes, the paper one
    /// otherwise (a note's title says what it is).
    pub fn note_prop<'a>(&'a self, note: &QuestNote) -> &'a str {
        if note.title.to_lowercase().contains("tape") { &self.props.tape } else { &self.props.note }
    }

    fn validate(&self) -> Result<(), String> {
        if self.acts.is_empty() {
            return Err("main_quest: no acts".into());
        }
        if self.ending.choices.is_empty() {
            return Err("main_quest: the ending has no choices".into());
        }
        if !self.props.scale.is_finite() || self.props.scale <= 0.0 {
            return Err("main_quest: the note prop scale must be above 0".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for act in &self.acts {
            if act.notes.is_empty() {
                return Err(format!("main_quest: act {} has no notes", act.id));
            }
            for note in &act.notes {
                if !seen.insert(note.id.as_str()) {
                    return Err(format!("main_quest: note id {} is used twice", note.id));
                }
            }
        }
        Ok(())
    }
}
