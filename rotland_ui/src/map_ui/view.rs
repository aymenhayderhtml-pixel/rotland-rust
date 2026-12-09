//! Read-only view snapshot passed from the gameplay layer to the map UI renderer.

use glam::Vec2;

/// Read-only snapshot of the world and player state used by the map renderer.
pub struct MapView<'a> {
    pub player_pos: Option<Vec2>,
    pub player_yaw: f32,
    pub map_state: &'a game::MapState,
    pub map_pins: &'a game::MapPinsState,
    pub generator: Option<&'a world::WorldGenerator>,
    pub camps: &'a [Vec2],
    /// R59-08: the stable and kennel names at their pen centres (world x, z); empty when no camp.
    pub pen_marks: &'a [(Vec2, &'static str)],
    /// Rowing boats: (x, z) position and yaw for each boat on the lake (R49-06a).
    pub boats: &'a [(Vec2, f32)],
    /// The motor boat's (x, z) once the player has found it (R50-06a); None before.
    pub motor_marker: Option<Vec2>,
    /// The owned horse: (x, z) position and yaw (R52-08). Shown even out of the loaded chunks.
    pub horse: Option<(Vec2, f32)>,
    pub bounties: &'a [game::BountyDef],
    /// R58: red camp warning text, e.g. 'Siege in 8 h'; None = no warning.
    pub camp_warning: Option<&'a str>,
    /// R60-10: map pins for accepted jobs (guild Explore and Clear, distress calls).
    pub job_pins: &'a [game::MapMarker],
    /// R60-10: notices for jobs that have no pin yet, drawn top-left on the map.
    pub job_notes: &'a [String],
    /// R80: nearby wandering mega-herds `(world_xz, label)`.
    pub mega_herds: &'a [(Vec2, String)],
    /// MINE-6: ore shop at the mine entrance `(world_xz, label)`.
    pub mine_shop: Option<(Vec2, &'a str)>,
}

