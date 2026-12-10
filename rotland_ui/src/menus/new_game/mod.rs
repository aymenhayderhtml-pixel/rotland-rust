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
        }
    }
}

impl NewGameSetupState {
    /// Opens the screen for a slot, loading the data and starting on the first profession.
    pub fn open(&mut self, slot: u8) {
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

    /// True when the setup is complete enough to start a world.
    pub fn can_start(&self) -> bool {
        match (&self.professions, &self.traits) {
            (Some(data), Some(traits)) => self.setup.validate(data, traits).is_ok(),
            _ => false,
        }
    }
}
