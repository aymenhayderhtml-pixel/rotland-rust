pub use game::fishing::{
    can_fish_at, FishingConfig, FishingEvent, FishingInput, FishingMachine, FishingPhase,
    FishingSession,
};

pub use game::items::ItemRegistry;

pub use glam::Vec3;

pub use paths::repo_path;

pub fn idle_input() -> FishingInput {
    FishingInput {
        has_rod: true,
        can_fish_here: true,
        click: false,
        hurt: false,
        // new: DECISIONS 2026-11-23
        random_01: 0.0,
    }
}
