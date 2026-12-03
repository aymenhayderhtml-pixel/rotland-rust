//! Short notices for horse health events (R53-09). Each event gives at most one toast; the texts come
//! from `data/horse_danger.json` `notices`. Pure apart from reading the data once.

use std::sync::OnceLock;

use game::horses::danger::HorseEvent;
use serde::Deserialize;

/// The toast texts, one per event. An empty text means no toast.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NoticeText {
    pub hit: String,
    pub badly_hurt: String,
    pub thrown: String,
    pub flee_start: String,
    pub flee_end: String,
    pub died: String,
    pub body_gone: String,
    pub fed_heal: String,
    pub bandage_heal: String,
}

impl Default for NoticeText {
    /// The same texts as `data/horse_danger.json` `notices` (used only if that file cannot be read).
    fn default() -> Self {
        Self {
            hit: String::new(),
            badly_hurt: "The horse is badly hurt!".to_string(),
            thrown: "You were thrown!".to_string(),
            flee_start: "The horse runs away!".to_string(),
            flee_end: "The horse is calm again.".to_string(),
            died: "Your horse died.".to_string(),
            body_gone: "Your horse is gone.".to_string(),
            fed_heal: "The horse eats and feels better.".to_string(),
            bandage_heal: "You bandaged the horse.".to_string(),
        }
    }
}

impl NoticeText {
    /// Reads the `notices` block of `data/horse_danger.json`. A missing block gives the defaults.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/horse_danger.json")
            .map_err(|e| format!("data/horse_danger.json: {e}"))?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        let value: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        match value.get("notices") {
            Some(block) => serde_json::from_value(block.clone()).map_err(|e| e.to_string()),
            None => Ok(Self::default()),
        }
    }
}

/// The notice texts, read once. A file that cannot be read falls back to the built-in texts.
pub fn notices() -> &'static NoticeText {
    static TEXT: OnceLock<NoticeText> = OnceLock::new();
    TEXT.get_or_init(|| {
        NoticeText::from_repo().unwrap_or_else(|e| {
            log::warn!("horse notices: {e}; using the built-in texts");
            NoticeText::default()
        })
    })
}

/// The toast text for one event, or None when the event has no toast (a hit is too noisy).
pub fn notice_for(event: HorseEvent, cfg: &NoticeText) -> Option<&str> {
    let text = match event {
        HorseEvent::Hit => &cfg.hit,
        HorseEvent::BadlyHurt => &cfg.badly_hurt,
        HorseEvent::Thrown => &cfg.thrown,
        HorseEvent::FleeStart => &cfg.flee_start,
        HorseEvent::FleeEnd => &cfg.flee_end,
        HorseEvent::Died => &cfg.died,
        HorseEvent::BodyGone => &cfg.body_gone,
        HorseEvent::FedHeal => &cfg.fed_heal,
        HorseEvent::BandageHeal => &cfg.bandage_heal,
    };
    (!text.is_empty()).then_some(text.as_str())
}

/// Empties the event list and returns the toast texts for it, in order.
pub fn take_notices(events: &mut Vec<HorseEvent>) -> Vec<String> {
    let cfg = notices();
    events.drain(..).filter_map(|e| notice_for(e, cfg).map(str::to_string)).collect()
}

#[cfg(test)]
#[path = "notice_tests.rs"]
mod tests;
