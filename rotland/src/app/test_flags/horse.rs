//! `--horse=<spot>` test flag parsing and deterministic plains pose finder (R51-04).

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};
use world::{BiomeId, SettlementGround, WorldGenerator};

use crate::app::metro_flags::yaw_facing;

/// Every `--horse=` spot name, as the warning and docs list them.
pub const HORSE_FLAG_NAMES: &str =
    "herd|coats|clips|approach|feed|follow|stay|tame|home|scare|ride|mount|gaits|solid|care|danger|hurt|dead|fight";

const RING_MIN_M: f32 = 120.0;
const RING_MAX_M: f32 = 1200.0;
const RING_STEP_M: f32 = 32.0;
const CLEAR_RADIUS_M: f32 = 10.0;
const LAKE_SHORE_PAD_M: f32 = 12.0;
const ROAD_PAD_M: f32 = 16.0;
const MAX_RELIEF_M: f32 = 3.0;

const DIST_WIDE_M: f32 = 14.0;
/// The herd is watched from 25 m (R51-06a lead: about 25 m from the nearest real herd).
const DIST_HERD_M: f32 = 25.0;
const HERD_SEARCH_RADII_M: [f32; 4] = [400.0, 800.0, 1600.0, 2400.0];
const DIST_APPROACH_M: f32 = 10.0;
const DIST_CLOSE_M: f32 = 2.0;
/// The dead horse is shown 6 m off, so the body does not touch the player (R53-11 picture spot).
const DIST_BODY_M: f32 = 6.0; // new: DECISIONS 2026-12-03 (R53-11 body picture)

/// Picture and verification spots for `--horse=<spot>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseFlag {
    Herd,
    Coats,
    Clips,
    Approach,
    Feed,
    Follow,
    Stay,
    Tame,
    Home,
    Scare,
    /// R52: a saddled horse ridden at a gait (R52-07 places the rider).
    Ride,
    /// R52: beside a saddled horse, ready to mount.
    Mount,
    /// R52: a ridden horse at each gait, for the gait pictures.
    Gaits,
    /// R52: a ridden horse next to a tree, fence and car, for the solids check.
    Solid,
    /// R52: beside a horse with its care bar (fed, name, saddle) on show.
    Care,
    /// R53: zombies around a saddled-or-not horse (R53-06 places the zombies).
    Danger,
    /// R53: a badly hurt horse beside the player (R53-07).
    Hurt,
    /// R53: a dead horse beside the player (R53-07).
    Dead,
    /// R53: the player riding and fighting from the saddle (R53-08).
    Fight,
}

impl HorseFlag {
    /// Parses a `HORSE_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "herd" => Some(Self::Herd),
            "coats" => Some(Self::Coats),
            "clips" => Some(Self::Clips),
            "approach" => Some(Self::Approach),
            "feed" => Some(Self::Feed),
            "follow" => Some(Self::Follow),
            "stay" => Some(Self::Stay),
            "tame" => Some(Self::Tame),
            "home" => Some(Self::Home),
            "scare" => Some(Self::Scare),
            "ride" => Some(Self::Ride),
            "mount" => Some(Self::Mount),
            "gaits" => Some(Self::Gaits),
            "solid" => Some(Self::Solid),
            "care" => Some(Self::Care),
            "danger" => Some(Self::Danger),
            "hurt" => Some(Self::Hurt),
            "dead" => Some(Self::Dead),
            "fight" => Some(Self::Fight),
            _ => None,
        }
    }

    /// The flag name as typed on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Herd => "herd",
            Self::Coats => "coats",
            Self::Clips => "clips",
            Self::Approach => "approach",
            Self::Feed => "feed",
            Self::Follow => "follow",
            Self::Stay => "stay",
            Self::Tame => "tame",
            Self::Home => "home",
            Self::Scare => "scare",
            Self::Ride => "ride",
            Self::Mount => "mount",
            Self::Gaits => "gaits",
            Self::Solid => "solid",
            Self::Care => "care",
            Self::Danger => "danger",
            Self::Hurt => "hurt",
            Self::Dead => "dead",
            Self::Fight => "fight",
        }
    }

    /// Distance in metres the player stands back from `anchor_xz`.
    pub fn stand_distance(self) -> f32 {
        match self {
            Self::Herd | Self::Scare => DIST_HERD_M,
            Self::Coats | Self::Clips => DIST_WIDE_M,
            Self::Approach | Self::Tame => DIST_APPROACH_M,
            Self::Home => DIST_CLOSE_M,
            Self::Feed | Self::Follow | Self::Stay => DIST_CLOSE_M,
            Self::Ride | Self::Gaits | Self::Solid => DIST_WIDE_M,
            Self::Mount | Self::Care => DIST_CLOSE_M,
            Self::Danger | Self::Fight => DIST_WIDE_M,
            Self::Hurt => DIST_CLOSE_M,
            Self::Dead => DIST_BODY_M,
        }
    }
}

/// Gait for `--horse-gait=idle|walk|trot|gallop` (R52-01 parses only; R52-07 applies it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HorseGait {
    Idle,
    #[default]
    Walk,
    Trot,
    Gallop,
}

impl HorseGait {
    /// Parses a gait name (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "idle" => Some(Self::Idle),
            "walk" => Some(Self::Walk),
            "trot" => Some(Self::Trot),
            "gallop" => Some(Self::Gallop),
            _ => None,
        }
    }
}

/// Camera side for `--horse-cam=side|front|back` (R52-01 parses only; R52-07 applies it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HorseCam {
    #[default]
    Side,
    Front,
    Back,
}

impl HorseCam {
    /// Parses a camera side (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "side" => Some(Self::Side),
            "front" => Some(Self::Front),
            "back" => Some(Self::Back),
            _ => None,
        }
    }
}

/// The weapon the rider holds for `--horse-weapon=pistol|knife|bat|spear` (R53-01 parses only; R53-08 draws it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseWeapon {
    Pistol,
    Knife,
    Bat,
    Spear,
}

impl HorseWeapon {
    /// Parses a weapon name (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pistol" => Some(Self::Pistol),
            "knife" => Some(Self::Knife),
            "bat" => Some(Self::Bat),
            "spear" => Some(Self::Spear),
            _ => None,
        }
    }
}

/// Where the player stands for one horse flag, facing `anchor_xz`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseFlagPose {
    pub pos: Vec3,
    pub yaw: f32,
    pub anchor_xz: Vec2,
}

fn camp_xz(wgen: &WorldGenerator) -> Vec2 {
    wgen.settlements()
        .first()
        .map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z))
}

/// True when `p` is open `BiomeId::Plains`, dry, off roads/settlements/city/towns, and outdoors.
pub(crate) fn is_clear_plains_point(wgen: &WorldGenerator, p: Vec2) -> bool {
    if wgen.biome(p.x, p.y) != BiomeId::Plains {
        return false;
    }
    if let Some(lake) = wgen.lake()
        && lake.shore_distance(p) <= LAKE_SHORE_PAD_M
    {
        return false;
    }
    if wgen.rivers().water_at(p.x, p.y).is_some() {
        return false;
    }
    if let Some((dist, _)) = wgen.roads().distance_to_road(p)
        && dist <= ROAD_PAD_M
    {
        return false;
    }
    if SettlementGround::in_clear_zone(
        wgen.settlements(),
        p.x,
        p.y,
        0.0,
        wgen.config().clear_radius,
    ) {
        return false;
    }
    if let Some(city) = wgen.city()
        && city.contains(p)
    {
        return false;
    }
    if let Some(metro) = wgen.metro_world()
        && metro.layout.near(p)
    {
        return false;
    }
    if wgen.town_at(p.x, p.y).is_some() {
        return false;
    }
    !wgen.indoors(p.x, p.y)
}

fn is_valid_plains_anchor(wgen: &WorldGenerator, center: Vec2) -> bool {
    if !is_clear_plains_point(wgen, center) {
        return false;
    }
    let h0 = wgen.height(center.x, center.y);
    let mut min_h = h0;
    let mut max_h = h0;
    const RING_SAMPLES: usize = 8;
    for i in 0..RING_SAMPLES {
        let angle = i as f32 * (TAU / RING_SAMPLES as f32);
        let p = center + Vec2::new(angle.cos(), angle.sin()) * CLEAR_RADIUS_M;
        if !is_clear_plains_point(wgen, p) {
            return false;
        }
        let h = wgen.height(p.x, p.y);
        min_h = min_h.min(h);
        max_h = max_h.max(h);
    }
    (max_h - min_h) <= MAX_RELIEF_M
}

/// Scans outward in rings from camp (`120..1200 m`, step `32 m`) for an open flat `BiomeId::Plains`
/// anchor clear of lake water, rivers, roads, settlements, city, and interiors over a 10 m radius.
pub fn find_plains_anchor(wgen: &WorldGenerator) -> Option<Vec2> {
    let camp = camp_xz(wgen);
    let mut r = RING_MIN_M;
    while r <= RING_MAX_M {
        let steps = ((TAU * r / RING_STEP_M).round() as usize).max(12);
        for i in 0..steps {
            let angle = i as f32 * (TAU / steps as f32);
            let cand = camp + Vec2::new(angle.cos(), angle.sin()) * r;
            if is_valid_plains_anchor(wgen, cand) {
                return Some(cand);
            }
        }
        r += RING_STEP_M;
    }
    None
}

/// Anchor XZ used by both `--horse=herd` and the F1 "Wild herd" button: the centre of the real herd
/// nearest to `from`. Searches in growing rings (400 m up to the core edge) until a herd is found.
pub(crate) fn herd_anchor(wgen: &WorldGenerator, from: Vec2) -> Option<Vec2> {
    let place = world::HerdPlaceConfig::from_repo()
        .inspect_err(|e| log::warn!("herd placement config: {e}"))
        .ok()?;
    HERD_SEARCH_RADII_M.iter().find_map(|&radius| {
        world::herd_spots_near(wgen, from, radius, &place)
            .iter()
            .map(|s| Vec2::new(s.center.x, s.center.z))
            .min_by(|a, b| a.distance_squared(from).total_cmp(&b.distance_squared(from)))
    })
}

fn pick_clear_back_dir(wgen: &WorldGenerator, anchor: Vec2, dist: f32, preferred: Vec2) -> Vec2 {
    const DIRS: usize = 8;
    let mut candidates = Vec::with_capacity(DIRS + 1);
    candidates.push(preferred.normalize_or(Vec2::Y));
    for i in 0..DIRS {
        let angle = i as f32 * (TAU / DIRS as f32);
        candidates.push(Vec2::new(angle.cos(), angle.sin()));
    }
    if let Some(&dir) = candidates
        .iter()
        .find(|&&d| is_clear_plains_point(wgen, anchor + d * dist))
    {
        return dir;
    }
    if let Some(&dir) = candidates
        .iter()
        .find(|&&d| wgen.biome(anchor.x + d.x * dist, anchor.y + d.y * dist) == BiomeId::Plains)
    {
        return dir;
    }
    preferred.normalize_or(Vec2::Y)
}

/// The test pose a flag sets up once the herds exist (`None` for the picture-only spots).
pub fn test_pose(flag: HorseFlag) -> Option<crate::horse_tame_play::TestPose> {
    use crate::horse_tame_play::TestPose;
    match flag {
        HorseFlag::Approach => Some(TestPose::Approach),
        HorseFlag::Feed => Some(TestPose::Feed),
        HorseFlag::Follow => Some(TestPose::Follow),
        HorseFlag::Stay => Some(TestPose::Stay),
        HorseFlag::Tame => Some(TestPose::Tame),
        HorseFlag::Scare => Some(TestPose::Scare),
        HorseFlag::Home => None,
        HorseFlag::Herd | HorseFlag::Coats | HorseFlag::Clips => None,
        // R52: the riding code places these (R52-07/R52-08); until then they are plain spots
        HorseFlag::Ride | HorseFlag::Mount | HorseFlag::Gaits | HorseFlag::Solid | HorseFlag::Care => None,
        // R53: the danger, hurt, dead and fight pictures are placed by R53-06/R53-07/R53-08
        HorseFlag::Danger | HorseFlag::Hurt | HorseFlag::Dead | HorseFlag::Fight => None,
    }
}

/// Computes the player pose for one `--horse=<spot>` flag, facing `anchor_xz`.
/// Returns `None` if no suitable plains anchor exists.
pub fn horse_flag_pose(
    wgen: &WorldGenerator,
    flag: HorseFlag,
    ground_y: &dyn Fn(f32, f32) -> f32,
) -> Option<HorseFlagPose> {
    let anchor_xz = match flag {
        // Feed, approach and tame stand near a real herd (R51-06b); the pose then finds a real horse
        // The ride pictures need a real herd to tame a horse from (R52-07b)
        HorseFlag::Herd
        | HorseFlag::Approach
        | HorseFlag::Feed
        | HorseFlag::Tame
        | HorseFlag::Scare
        | HorseFlag::Ride
        | HorseFlag::Gaits
        | HorseFlag::Mount
        // The saddle fight (R53-08) mounts a real horse too, so it stands at a herd like the ride
        | HorseFlag::Fight
        | HorseFlag::Solid => herd_anchor(wgen, camp_xz(wgen))?,
        _ => find_plains_anchor(wgen)?,
    };
    let dist = flag.stand_distance();
    let preferred = (camp_xz(wgen) - anchor_xz).normalize_or(Vec2::Y);
    let back_dir = pick_clear_back_dir(wgen, anchor_xz, dist, preferred);
    let stand_xz = anchor_xz + back_dir * dist;
    let to_anchor = (anchor_xz - stand_xz).normalize_or_zero();
    let yaw = yaw_facing(to_anchor);
    let pos = Vec3::new(stand_xz.x, ground_y(stand_xz.x, stand_xz.y), stand_xz.y);
    Some(HorseFlagPose {
        pos,
        yaw,
        anchor_xz,
    })
}
