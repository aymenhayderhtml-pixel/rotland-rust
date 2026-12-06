//! R84 breaching runtime for the player: the loaded settings, the boarding job in progress, and a
//! small log of breaks for the stats line.

use game::building::breach::{BoardingJob, BreachConfig};

/// Breaching state kept in the play side.
#[derive(Default)]
pub struct BreachPlay {
    /// `data/breaching.json`; `None` when the file fails to load (breaching then stays off).
    pub cfg: Option<BreachConfig>,
    /// The boarding job in progress, if any.
    pub job: Option<BoardingJob>,
    /// Simulated seconds in this run (for the break log).
    pub sim_seconds: f32,
    /// Breaks in this run: `(part id, seconds into the run)`.
    pub broken: Vec<(String, f32)>,
    /// Crowd size set by the scene (`setup.breach.pushers`), written to the stats.
    pub scene_pushers: Option<usize>,
}

impl BreachPlay {
    /// Loads `data/breaching.json`. A broken file logs a warning and turns breaching off.
    pub fn load() -> Self {
        match BreachConfig::from_repo() {
            Ok(cfg) => Self { cfg: Some(cfg), ..Default::default() },
            Err(e) => {
                log::warn!("breaching disabled: could not load data/breaching.json: {e}");
                Self::default()
            }
        }
    }

    /// Forgets the boarding job (player died, changed scene, or loaded a save).
    pub fn clear_job(&mut self) {
        self.job = None;
    }
}
