//! `--camp-pose=<side>`: test camera poses around the camp, for the upgrade pictures (R57-01).
//!
//! Pure pose maths lives here; `apply_camp_pose` does the teleport and shows the level label.

use engine::Gpu;
use glam::{Vec2, Vec3};
use world::CampLevels;

use crate::app::metro_flags::yaw_facing;
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};

use super::tp::teleport_player_and_stream;

/// Every `--camp-pose=` name, as the warning and docs list them.
pub const CAMP_POSE_FLAG_NAMES: &str = "north|east|south|west|inside|overview";

// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)
const CAMP_POSE_OUT_M: f32 = 26.0;
// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)
const CAMP_POSE_INSIDE_M: f32 = 8.0;
// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)
const CAMP_POSE_OVERVIEW_M: f32 = 40.0;

/// One camera spot around the camp for the upgrade pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampPose {
    North,
    East,
    South,
    West,
    Inside,
    Overview,
}

impl CampPose {
    /// Parses a `CAMP_POSE_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "north" => Some(Self::North),
            "east" => Some(Self::East),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            "inside" => Some(Self::Inside),
            "overview" => Some(Self::Overview),
            _ => None,
        }
    }

    /// The flag name as typed on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
            Self::Inside => "inside",
            Self::Overview => "overview",
        }
    }
}

/// Rotates a camp-local offset into world XZ. Local north (0, -1) is the Godot forward for yaw 0.
fn local_to_world(v: Vec2, yaw: f32) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    Vec2::new(c, -s) * v.x + Vec2::new(s, c) * v.y
}

/// Player spot `(xz, godot_yaw)` for a pose, facing the camp centre.
/// `wall_radius` keeps the outside poses past the perimeter wall if it is ever wider than 26 m.
pub fn camp_pose_xz(pose: CampPose, site_center: Vec2, site_yaw: f32, wall_radius: f32) -> (Vec2, f32) {
    let out = CAMP_POSE_OUT_M.max(wall_radius);
    let offset = match pose {
        CampPose::North => Vec2::new(0.0, -out),
        CampPose::East => Vec2::new(out, 0.0),
        CampPose::South => Vec2::new(0.0, out),
        CampPose::West => Vec2::new(-out, 0.0),
        CampPose::Inside => Vec2::new(0.0, CAMP_POSE_INSIDE_M),
        CampPose::Overview => Vec2::new(0.0, -CAMP_POSE_OVERVIEW_M),
    };
    let spot = site_center + local_to_world(offset, site_yaw);
    (spot, yaw_facing(site_center - spot))
}

/// Notification text: the pose and the five camp levels (W walls, G guards, K workshop, T traders, S gunsmith).
pub fn camp_pose_label(pose: CampPose, levels: CampLevels) -> String {
    format!(
        "Camp pose {}, levels W{} G{} K{} T{} S{}",
        pose.key(),
        levels.walls,
        levels.guards,
        levels.workshop,
        levels.traders,
        levels.gunsmith
    )
}

/// Applies `--camp-pose=<side>`: teleports to the pose spot facing the camp and shows the label.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_camp_pose(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    pose: CampPose,
) {
    let Some(wgen) = world.world_gen.clone() else {
        log::warn!("--camp-pose: this world has no camp");
        return;
    };
    let Some(site) = wgen.settlements().first().cloned() else {
        log::warn!("--camp-pose: no camp found");
        return;
    };
    let wall_radius = world::CampLayoutConfigData::load_default().wall_radius;
    let centre = Vec2::new(site.center.x, site.center.z);
    let (xz, yaw) = camp_pose_xz(pose, centre, site.yaw, wall_radius);
    log::info!("--camp-pose={}: player at {:?}, yaw {yaw:.2}", pose.key(), Vec3::new(xz.x, 0.0, xz.y));
    teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw);
    let levels = play.play.as_ref().map(|p| p.camp.levels()).unwrap_or_default();
    ui.hud.notify(camp_pose_label(pose, levels), crate::hud::NotificationKind::Info);
}
