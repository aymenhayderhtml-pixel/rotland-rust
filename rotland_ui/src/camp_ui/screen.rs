//! Camp screen identifier enum.

/// The active camp screen: Shop (trader), Bank, Crafting, Bounties, Upgrades (camp board), or Guild.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CampScreen {
    #[default]
    Shop,
    Bank,
    Crafting,
    Bounties,
    Upgrades,
    /// Camp members' jobs (V10 B6).
    Workers,
    Guild,
}

impl CampScreen {
    /// Human-readable title for the screen header.
    pub fn title(&self) -> &'static str {
        match self {
            Self::Shop => "Trader",
            Self::Bank => "Bank",
            Self::Crafting => "Crafting",
            Self::Bounties => "Job board",
            Self::Upgrades => "Camp Board",
            Self::Workers => "Camp Workers",
            Self::Guild => "Guild",
        }
    }

    /// Tab name for tab switching buttons.
    pub fn tab_name(&self) -> &'static str {
        match self {
            Self::Shop => "Trader",
            Self::Bank => "Bank",
            Self::Crafting => "Crafting",
            Self::Bounties => "Jobs",
            Self::Upgrades => "Upgrades",
            Self::Workers => "Workers",
            Self::Guild => "Guild",
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Shop => "shop",
            Self::Bank => "bank",
            Self::Crafting => "crafting",
            Self::Bounties => "bounties",
            Self::Upgrades => "upgrades",
            Self::Workers => "workers",
            Self::Guild => "guild",
        }
    }
}
