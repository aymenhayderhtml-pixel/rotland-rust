//! The five camp jobs and what each one does.

use serde::{Deserialize, Serialize};

/// A job a camp member can be given at the camp board (V10 B6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    Guard,
    Farm,
    Smelt,
    Repair,
    Haul,
}

impl JobKind {
    /// Every job in panel order.
    pub const ALL: [JobKind; 5] = [Self::Guard, Self::Farm, Self::Smelt, Self::Repair, Self::Haul];

    /// Config id, also used by the panel and (later) saves.
    pub fn id(self) -> &'static str {
        match self {
            Self::Guard => "guard",
            Self::Farm => "farm",
            Self::Smelt => "smelt",
            Self::Repair => "repair",
            Self::Haul => "haul",
        }
    }

    /// The job for a config id, or `None` for an unknown id.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|job| job.id() == id)
    }

    /// Name shown in the Workers panel.
    pub fn name(self) -> &'static str {
        match self {
            Self::Guard => "Guard",
            Self::Farm => "Farm",
            Self::Smelt => "Smelt",
            Self::Repair => "Repair",
            Self::Haul => "Haul",
        }
    }

    /// Animation the worker holds at the job spot (unknown clips fall back to idle).
    pub fn pose(self) -> &'static str {
        match self {
            Self::Guard => "idle",
            Self::Farm | Self::Smelt | Self::Repair => "chop",
            Self::Haul => "carry",
        }
    }

    /// Where the worker stands when `data/camp_jobs.json` does not name the job,
    /// in camp-local metres.
    pub fn fallback_spot(self) -> [f32; 2] {
        match self {
            Self::Guard => [0.0, -13.0],
            Self::Farm => [-11.5, 6.0],
            Self::Smelt => [12.0, 1.5],
            Self::Repair => [-14.0, 0.0],
            Self::Haul => [8.0, 0.0],
        }
    }
}
