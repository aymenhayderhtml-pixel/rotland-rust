//! `--camp-pose=<name>`: test camera poses around the camp, for the upgrade pictures (R57-01, R57-07).
//!
//! Outside, inside and overview spots sit at fixed distances from the camp centre. Close-up spots
//! (`stall`, `stall2`, `gunsmith`, `floodlight`, `tower`) stand `CAMP_CLOSEUP_M` from one part, on the
//! camp-centre side, facing it (a tower from outside the wall). The part's position comes from `data/camp_layout.json`.
//! Pure pose maths lives here; `apply_camp_pose` does the teleport and shows the level label.

use engine::Gpu;
use glam::{Vec2, Vec3};
use world::{CampLayoutConfigData, CampLevels};

use crate::app::metro_flags::yaw_facing;
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};

use super::camp_pen_pose;
use super::tp::teleport_player_and_stream;

/// Every `--camp-pose=` name, as the warning and docs list them.
pub const CAMP_POSE_FLAG_NAMES: &str =
    "north|east|south|west|inside|overview|stall|stall2|gunsmith|floodlight|tower|stable|kennel";

// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)
const CAMP_POSE_OUT_M: f32 = 26.0;
// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)
const CAMP_POSE_INSIDE_M: f32 = 8.0;
// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)
const CAMP_POSE_OVERVIEW_M: f32 = 40.0;
// new: DECISIONS 2026-12-04 (close-up distance from the part, brief says 5-9 m, not gameplay)
pub const CAMP_CLOSEUP_M: f32 = 7.0;
// new: DECISIONS 2026-12-04 (camera eye height used only to aim a close-up, not gameplay)
pub const CAMP_CLOSEUP_EYE_M: f32 = 1.6;
// new: DECISIONS 2026-12-04 (look-at height for a stall or the bench, test aim only)
const CAMP_CLOSEUP_CHEST_M: f32 = 1.2;
// new: DECISIONS 2026-12-04 (look-at height above a guard's platform: feet to head, test aim only)
const CAMP_CLOSEUP_GUARD_M: f32 = 0.9;

/// One camera spot around the camp for the upgrade pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampPose {
    North,
    East,
    South,
    West,
    Inside,
    Overview,
    Stall,
    Stall2,
    Gunsmith,
    Floodlight,
    Tower,
    /// R59-04: the stable pen (`stableOffset` in data/camp_layout.json).
    Stable,
    /// R59-04: the kennel pen (`kennelOffset` in data/camp_layout.json).
    Kennel,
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
            "stall" => Some(Self::Stall),
            "stall2" => Some(Self::Stall2),
            "gunsmith" => Some(Self::Gunsmith),
            "floodlight" => Some(Self::Floodlight),
            "tower" => Some(Self::Tower),
            "stable" => Some(Self::Stable),
            "kennel" => Some(Self::Kennel),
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
            Self::Stall => "stall",
            Self::Stall2 => "stall2",
            Self::Gunsmith => "gunsmith",
            Self::Floodlight => "floodlight",
            Self::Tower => "tower",
            Self::Stable => "stable",
            Self::Kennel => "kennel",
        }
    }

    /// True for the pen poses, aimed at the stable or kennel pen (see `camp_pen_pose`).
    pub fn is_pen(self) -> bool {
        matches!(self, Self::Stable | Self::Kennel)
    }

    /// True for the close-up spots that look at one camp part (see `camp_closeup_target`).
    pub fn is_closeup(self) -> bool {
        matches!(self, Self::Stall | Self::Stall2 | Self::Gunsmith | Self::Floodlight | Self::Tower)
    }

    /// Tower close-ups stand outside the wall: the buildings inside would hide them.
    pub fn closeup_from_outside(self) -> bool {
        matches!(self, Self::Tower)
    }
}

/// Rotates a camp-local offset into world XZ. Local north (0, -1) is the Godot forward for yaw 0.
pub(super) fn local_to_world(v: Vec2, yaw: f32) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    Vec2::new(c, -s) * v.x + Vec2::new(s, c) * v.y
}

/// Player spot `(xz, godot_yaw)` for an outside, inside or overview pose, facing the camp centre.
/// `None` for the close-up poses (they need the layout, see `camp_closeup_target`).
/// `wall_radius` keeps the outside poses past the perimeter wall if it is ever wider than 26 m.
pub fn camp_pose_xz(pose: CampPose, site_center: Vec2, site_yaw: f32, wall_radius: f32) -> Option<(Vec2, f32)> {
    let out = CAMP_POSE_OUT_M.max(wall_radius);
    let offset = match pose {
        CampPose::North => Vec2::new(0.0, -out),
        CampPose::East => Vec2::new(out, 0.0),
        CampPose::South => Vec2::new(0.0, out),
        CampPose::West => Vec2::new(-out, 0.0),
        CampPose::Inside => Vec2::new(0.0, CAMP_POSE_INSIDE_M),
        CampPose::Overview => Vec2::new(0.0, -CAMP_POSE_OVERVIEW_M),
        _ => return None,
    };
    let spot = site_center + local_to_world(offset, site_yaw);
    Some((spot, yaw_facing(site_center - spot)))
}

/// The part a close-up pose looks at: world XZ and the height to aim at (metres above the camp ground).
/// `None` when that part is not built at these levels (e.g. `tower` at guards level 0).
pub fn camp_closeup_target(
    pose: CampPose,
    site_center: Vec2,
    site_yaw: f32,
    cfg: &CampLayoutConfigData,
    levels: CampLevels,
) -> Option<(Vec2, f32)> {
    let at = |x: f32, z: f32| site_center + local_to_world(Vec2::new(x, z), site_yaw);
    match pose {
        CampPose::Stall => Some((at(cfg.trader_stall_offset[0], cfg.trader_stall_offset[1]), CAMP_CLOSEUP_CHEST_M)),
        CampPose::Stall2 => Some((at(cfg.second_stall_offset[0], cfg.second_stall_offset[1]), CAMP_CLOSEUP_CHEST_M)),
        CampPose::Gunsmith => Some((at(cfg.gunsmith_offset[0], cfg.gunsmith_offset[1]), CAMP_CLOSEUP_CHEST_M)),
        CampPose::Floodlight => {
            // The last floodlight corner (17.5, 17.5): its inside spot is clear of the buildings, and its lamp
            // glass faces the camp centre, so the glow shows from the spot.
            let corner = cfg.tower_corners.get(*cfg.floodlight_corners.last()?)?;
            Some((at(corner.x, corner.z), cfg.floodlight_lens[1]))
        }
        CampPose::Tower => {
            let idx = *cfg.guard_tower_corners.get(&levels.guards.to_string())?.first()?;
            let corner = cfg.tower_corners.get(idx)?;
            let platform = if levels.guards >= 3 { cfg.tower_metal_platform_y } else { cfg.tower_wood_platform_y };
            Some((at(corner.x, corner.z), platform + CAMP_CLOSEUP_GUARD_M))
        }
        _ => None,
    }
}

/// Close-up spot `(xz, godot_yaw)`: `CAMP_CLOSEUP_M` from the target, facing it. On the camp-centre side
/// (inside the wall), or on the far side when `from_outside` (a guard tower).
pub fn camp_closeup_xz(target: Vec2, site_center: Vec2, from_outside: bool) -> (Vec2, f32) {
    let toward_centre = site_center - target;
    let dir = if from_outside { -toward_centre } else { toward_centre };
    let unit = if dir.length_squared() > 1e-6 { dir.normalize() } else { Vec2::X };
    let spot = target + unit * CAMP_CLOSEUP_M;
    (spot, yaw_facing(target - spot))
}

/// Camera pitch (radians, up is positive) that looks from `eye_y` at `aim_y`, `dist` metres away.
pub fn closeup_pitch(eye_y: f32, aim_y: f32, dist: f32) -> f32 {
    (aim_y - eye_y).atan2(dist)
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

/// Applies `--camp-pose=<name>`: teleports to the pose spot facing the camp and shows the label.
/// Close-ups also tilt the camera up or down to the part.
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
    let layout = CampLayoutConfigData::load_default();
    let centre = Vec2::new(site.center.x, site.center.z);
    let levels = play.play.as_ref().map(|p| p.camp.levels()).unwrap_or_default();
    // (spot, godot yaw, aim point (xz, absolute height) for close-ups)
    let (xz, yaw, aim) = if pose.is_pen() {
        let Some((target, xz, yaw)) = camp_pen_pose::pen_pose(pose, centre, site.yaw) else {
            log::warn!("--camp-pose={}: no pen position in data/camp_layout.json", pose.key());
            return;
        };
        (xz, yaw, Some((target, site.center.y + camp_pen_pose::PEN_AIM_M)))
    } else if pose.is_closeup() {
        let Some((target, aim_local)) = camp_closeup_target(pose, centre, site.yaw, &layout, levels) else {
            log::warn!("--camp-pose={}: that part is not built at these camp levels", pose.key());
            return;
        };
        let (xz, yaw) = camp_closeup_xz(target, centre, pose.closeup_from_outside());
        (xz, yaw, Some((target, site.center.y + aim_local)))
    } else {
        let Some((xz, yaw)) = camp_pose_xz(pose, centre, site.yaw, layout.wall_radius) else {
            return;
        };
        (xz, yaw, None)
    };
    log::info!("--camp-pose={}: player at {:?}, yaw {yaw:.2}", pose.key(), Vec3::new(xz.x, 0.0, xz.y));
    teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw);
    if let Some((target, aim_y)) = aim {
        let eye_y = world.height(xz.x, xz.y) + CAMP_CLOSEUP_EYE_M;
        let pitch = closeup_pitch(eye_y, aim_y, xz.distance(target));
        if let Some(rig) = actors.camera_rig.as_mut() {
            rig.pitch = pitch;
            // Pens: first-person eye, so the player's own body is not in the picture (R59-06).
            rig.is_first_person = pose.is_pen();
            if session.scene == "play" && !session.free_cam {
                render.camera = rig.camera(&actors.player, &world.physics);
            }
        }
    }
    ui.hud.notify(camp_pose_label(pose, levels), crate::hud::NotificationKind::Info);
}
