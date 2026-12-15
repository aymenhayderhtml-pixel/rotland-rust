//! Endgame tracker for the running game: checks progress, queues ending screens and keeps
//! the legacy file. Rules live in `game_camp::endgame`; the screen is drawn by `rotland_ui`.

use std::collections::VecDeque;
use std::path::PathBuf;

use game::endgame::{
    ending_screen, BoonDef, EndgameConfig, EndgameProgress, EndgameState, EndgameStats, EndingScreen, Legacy,
};
use serde_json::Value;

pub mod wire;

pub struct EndgameTracker {
    cfg: Option<EndgameConfig>,
    state: EndgameState,
    legacy: Legacy,
    legacy_path: PathBuf,
    queue: VecDeque<EndingScreen>,
    /// The game hour (day * 24 + hour) of the last check.
    last_hour: Option<i64>,
    /// The legacy boon picked on the New Game screen (V10 P3 RH), waiting for the world start.
    next_boon: Option<String>,
}

impl EndgameTracker {
    /// `legacy_path` is the legacy file in the save folder (the caller picks it).
    pub fn new(legacy_path: PathBuf) -> Self {
        let cfg = match EndgameConfig::from_repo() {
            Ok(c) => Some(c),
            Err(e) => {
                eprintln!("endgame disabled: {e}");
                None
            }
        };
        let legacy = Legacy::load(&legacy_path);
        Self {
            cfg,
            state: EndgameState::new(),
            legacy,
            legacy_path,
            queue: VecDeque::new(),
            last_hour: None,
            next_boon: None,
        }
    }

    /// Points the legacy file at the save folder and reads it (called when a world starts).
    pub fn use_save_dir(&mut self, dir: &std::path::Path) {
        self.legacy_path = dir.join(game::endgame::LEGACY_FILE);
        self.legacy = Legacy::load(&self.legacy_path);
    }

    /// True once per game hour: the first call with a new hour value returns true.
    pub fn new_hour(&mut self, hour: i64) -> bool {
        if self.last_hour == Some(hour) {
            return false;
        }
        self.last_hour = Some(hour);
        true
    }

    /// Restores the endings from the `endgame` save entry (None for old saves).
    pub fn load(&mut self, value: Option<&Value>) {
        if let Some(v) = value
            && let Err(e) = self.state.from_save(v)
        {
            eprintln!("{e}");
        }
    }

    pub fn save_value(&self) -> Value {
        self.state.to_save()
    }

    /// Checks the progress. Each new ending queues its screen and unlocks its boon.
    pub fn check(&mut self, progress: &EndgameProgress, stats: &EndgameStats) {
        let Some(cfg) = &self.cfg else {
            return;
        };
        let new_ids = self.state.update(cfg, progress);
        let mut legacy_changed = false;
        for id in &new_ids {
            legacy_changed |= self.legacy.unlock_for_ending(cfg, id);
            if let Some(def) = cfg.ending(id) {
                self.queue.push_back(ending_screen(def, stats));
            }
        }
        if legacy_changed
            && let Err(e) = self.legacy.save(&self.legacy_path)
        {
            eprintln!("could not save legacy file: {e}");
        }
    }

    /// The ending screen to show now, if one is waiting.
    pub fn current(&self) -> Option<&EndingScreen> {
        self.queue.front()
    }

    /// Closes the shown ending screen ("Keep playing").
    pub fn dismiss(&mut self) {
        self.queue.pop_front();
    }

    /// Boons the player can pick on the next New Game.
    pub fn boon_offers(&self) -> Vec<BoonDef> {
        match &self.cfg {
            Some(cfg) => self.legacy.offers(cfg).into_iter().cloned().collect(),
            None => Vec::new(),
        }
    }

    /// Remembers the boon picked on the New Game screen until the world starts.
    pub fn set_next_boon(&mut self, id: Option<String>) {
        self.next_boon = id;
    }

    /// The picked boon, once (world start applies it).
    pub fn take_next_boon(&mut self) -> Option<String> {
        self.next_boon.take()
    }
}

/// The unlocked legacy boons in `save_dir`, for the New Game picker (no world needed yet).
pub fn boons_in_save_dir(save_dir: &std::path::Path) -> Vec<BoonDef> {
    let Ok(cfg) = EndgameConfig::from_repo() else {
        return Vec::new();
    };
    Legacy::load(&save_dir.join(game::endgame::LEGACY_FILE))
        .offers(&cfg)
        .into_iter()
        .cloned()
        .collect()
}
