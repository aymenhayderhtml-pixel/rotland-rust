//! Where the fragments lie: each place from data/mystery.json turned into world metres by the caller.

use glam::{Vec2, Vec3};
use game::mystery::{FragmentKind, MysteryConfig};
use game::region::RegionConfig;

use crate::app::state::WorldState;
use crate::mine::MineWorld;

/// One fragment in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct FragmentSpot {
    pub id: String,
    pub kind: FragmentKind,
    pub position: Vec3,
    pub yaw: f32,
}

/// The prop drawn for a kind; a strange place draws nothing.
pub fn model_for(kind: FragmentKind) -> Option<&'static str> {
    match kind {
        FragmentKind::Note => Some("body_sheet"),
        FragmentKind::Symbol => Some("hollow_symbol_stone"),
        FragmentKind::Place => None,
    }
}

/// Every fragment whose place `to_world` knows (an unknown place is skipped, not a crash).
pub fn resolve_spots(config: &MysteryConfig, to_world: impl Fn(&str, Vec2) -> Option<Vec3>) -> Vec<FragmentSpot> {
    config
        .fragments
        .iter()
        .filter_map(|f| {
            let position = to_world(&f.location, Vec2::from_array(f.pos))?;
            // A sheet on the floor reads the same from every side.
            Some(FragmentSpot { id: f.id.clone(), kind: f.kind, position, yaw: 0.0 })
        })
        .collect()
}

/// World metres of a fragment's place: an inside world's own frame, or a territory centre plus the
/// offset. None for an unknown place (the fragment is skipped).
pub fn world_point(
    region: Option<&RegionConfig>,
    world: &WorldState,
    mine: Option<&MineWorld>,
    at: &str,
    pos: Vec2,
) -> Option<Vec3> {
    let local = Vec3::new(pos.x, 0.0, pos.y);
    match at {
        "hospital" => Some(world.hospital.as_ref()?.local_to_world(local)),
        "sewers" => Some(world.sewers.as_ref()?.local_to_world(local)),
        "bunker" => Some(world.bunker.as_ref()?.local_to_world(local)),
        "mall" => Some(world.mall.as_ref()?.local_to_world(local)),
        "mine" => Some(mine?.local_to_world(local)),
        _ => {
            let t = region?.territories.iter().find(|t| t.id == at)?;
            let (x, z) = (t.center[0] + pos.x, t.center[1] + pos.y);
            // Stand on the terrain (no terrain yet: the old flat height).
            let y = world.world_gen.as_ref().map_or(0.0, |g| g.height(x, z));
            Some(Vec3::new(x, y, z))
        }
    }
}
