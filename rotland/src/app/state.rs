//! State groupings and core data structures for Rotland.

mod camp;
mod player;
mod ui;
mod world;

pub use camp::*;
pub use player::*;
pub use ui::*;
pub use world::*;

/// The top-level Rotland game instance grouping all subsystem states.
#[derive(Default)]
pub struct R0 {
    pub render: RenderState,
    pub world: WorldState,
    pub actors: ActorsState,
    pub play: PlaySide,
    pub ui: UiState,
    pub session: SessionState,
    pub audio: AudioState,
}

impl R0 {
    /// Visual hook exposing player state for character models and animations.
    pub fn player_pose(&self) -> Option<PlayerPose> {
        self.actors.player_pose()
    }
}
