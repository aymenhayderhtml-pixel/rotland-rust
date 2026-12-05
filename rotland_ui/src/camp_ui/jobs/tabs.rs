//! Job Board tabs and the plain rows the Radio tab shows.
//! No game types here: the frame fills these from the game state.

/// The three tabs of the Job Board screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JobTab {
    /// Quick Bounties: the bounty list (offered and taken bounties).
    #[default]
    Quick,
    /// Field Contracts: the guild task column.
    Field,
    /// Radio Distress: rescue calls that can be accepted.
    Radio,
}

impl JobTab {
    /// All tabs, in tab-row order.
    pub const ALL: [JobTab; 3] = [JobTab::Quick, JobTab::Field, JobTab::Radio];

    /// Button label for the tab.
    pub fn label(self) -> &'static str {
        match self {
            Self::Quick => "Quick Bounties",
            Self::Field => "Field Contracts",
            Self::Radio => "Radio Distress",
        }
    }
}

/// One radio distress call shown in the Radio tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DistressRow {
    pub id: String,
    pub name: String,
    pub accepted: bool,
}

/// Snapshot of the Radio tab, filled by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DistressTabInfo {
    pub rows: Vec<DistressRow>,
    pub accepted: usize,
    pub max_accepted: usize,
}
