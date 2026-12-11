//! The text of the ending screen. The UI draws it; this only builds the words.

use super::config::EndingDef;

/// Run numbers shown on the ending screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndgameStats {
    pub days: u32,
    pub kills: u32,
    pub towns: u32,
}

/// Everything the ending screen shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndingScreen {
    pub title: String,
    pub text: String,
    pub stats: Vec<String>,
    pub button: String,
}

/// Builds the screen for one ending.
pub fn ending_screen(def: &EndingDef, stats: &EndgameStats) -> EndingScreen {
    EndingScreen {
        title: def.title.clone(),
        text: def.text.clone(),
        stats: vec![
            format!("Days survived: {}", stats.days),
            format!("Zombies killed: {}", stats.kills),
            format!("Towns held: {}", stats.towns),
        ],
        button: "Keep playing".into(),
    }
}
