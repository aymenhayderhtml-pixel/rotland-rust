//! New game setup screen (V10 P2): profession, traits and sandbox options.

pub mod draw;
#[cfg(test)]
mod tests;

use game::professions::{NewGameSetup, ProfessionsData, TraitsData};

/// State of the setup screen, kept in `Menus` between frames.
pub struct NewGameSetupState {
    pub slot: u8,
    pub setup: NewGameSetup,
    pub professions: Option<ProfessionsData>,
    pub traits: Option<TraitsData>,
    pub difficulty: Option<game::DifficultyConfigData>,
    pub error: Option<String>,
    /// Legacy boons unlocked by past endings, shown as one-of radio buttons (V10 P3 RH).
    pub boons: Vec<game::endgame::BoonDef>,
    /// The boon picked for this run (the first offer until the player picks another).
    pub picked_boon: Option<String>,
    /// True once the caller has filled `boons` for this opening of the screen.
    pub boons_loaded: bool,
}

impl Default for NewGameSetupState {
    fn default() -> Self {
        Self {
            slot: 1,
            setup: NewGameSetup::default(),
            professions: None,
            traits: None,
            difficulty: None,
            error: None,
            boons: Vec::new(),
            picked_boon: None,
            boons_loaded: false,
        }
    }
}

impl NewGameSetupState {
    /// Opens the screen for a slot, loading the data and starting on the first profession.
    pub fn open(&mut self, slot: u8) {
        if self.slot != slot {
            // A different slot: the legacy boon picker is filled again by the caller.
            self.boons_loaded = false;
            self.boons.clear();
            self.picked_boon = None;
        }
        self.slot = slot;
        self.ensure_data();
        if self.setup.profession.is_empty()
            && let Some(data) = &self.professions
        {
            self.setup = NewGameSetup::fresh(data);
        }
    }

    /// Loads the data files once (a missing file is shown on the screen, not a crash).
    pub fn ensure_data(&mut self) {
        if self.professions.is_none() {
            match ProfessionsData::from_repo() {
                Ok(data) => self.professions = Some(data),
                Err(e) => self.error = Some(e),
            }
        }
        if self.traits.is_none() {
            match TraitsData::from_repo() {
                Ok(data) => self.traits = Some(data),
                Err(e) => self.error = Some(e),
            }
        }
        if self.difficulty.is_none() {
            self.difficulty = game::DifficultyConfigData::from_repo().ok();
        }
    }

    /// Points left for traits (0 until the data is loaded).
    pub fn points_left(&self) -> i32 {
        match (&self.professions, &self.traits) {
            (Some(data), Some(traits)) => self.setup.points_left(data, traits),
            _ => 0,
        }
    }

    /// How many traits may be picked (3 until the data is loaded).
    pub fn max_traits(&self) -> usize {
        self.professions.as_ref().map_or(3, |d| d.max_traits) // data: professions.json maxTraits
    }

    /// True when the trait may be picked or dropped now.
    pub fn can_toggle(&self, id: &str) -> bool {
        match (&self.professions, &self.traits) {
            (Some(data), Some(traits)) => self.setup.can_toggle(id, data, traits),
            _ => false,
        }
    }

    /// Picks or drops a trait.
    pub fn toggle_trait(&mut self, id: &str) -> bool {
        match (&self.professions, &self.traits) {
            (Some(data), Some(traits)) => self.setup.toggle_trait(id, data, traits),
            _ => false,
        }
    }

    /// Fills the legacy boon picker once per opening; the first offer is picked by default.
    /// The caller reads the unlocked boons from the save folder.
    pub fn set_boons(&mut self, boons: Vec<game::endgame::BoonDef>) {
        if self.boons_loaded {
            return;
        }
        self.boons_loaded = true;
        self.picked_boon = boons.first().map(|b| b.id.clone());
        self.boons = boons;
    }

    /// True when the setup is complete enough to start a world.
    pub fn can_start(&self) -> bool {
        match (&self.professions, &self.traits) {
            (Some(data), Some(traits)) => self.setup.validate(data, traits).is_ok(),
            _ => false,
        }
    }
}
