//! `--broken-loops=<name>` test poses for the five R56 loops: bounty, water, cars, ammo, pins.

use engine::Gpu;
use game::BountyDef;
use glam::{IVec2, Vec2};
use world::WorldGenerator;

use crate::app::metro_flags::yaw_facing;
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, WorldState};

use super::gear::equip_test_weapon;
use super::hit_feel::hit_feel_plains_pose;
use super::tp::{apply_biome_tp, teleport_player_and_stream};

/// Every `--broken-loops=` name, as the warning and docs list them.
pub const BROKEN_LOOP_FLAG_NAMES: &str = "bounty|water|cars|ammo|pins";

// new: DECISIONS 2026-12-04 (test pose values only, not gameplay numbers)
const CAR_POSE_OFFSET_M: f32 = 12.0;
// new: DECISIONS 2026-12-04 (test pose: death skull 40 m east, parked car pin 30 m west, clear of the arrow)
const PIN_OFFSET_M: f32 = 40.0;
const CAR_PIN_OFFSET_M: f32 = 30.0;
/// Map zoom index for the pins pose (the closest step, 1.0 px per m), so both pins read clearly.
// new: DECISIONS 2026-12-04 (test pose zoom, see game_camp SCALES)
pub const PINS_MAP_ZOOM: usize = 2;
const WATER_STEP_M: f32 = 0.25;
const WATER_INTO_M: f32 = 1.0;
const POSE_CHUNK_RADIUS: i32 = 4;
const TEST_BOUNTY_TARGET: i32 = 4;
const TEST_BOUNTY_DOLLARS: i32 = 10;
const TEST_AMMO_COUNT: u32 = 36;
const TEST_WOOD_COUNT: u32 = 2;

/// One R56 loop to show in a test pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrokenLoopFlag {
    Bounty,
    Water,
    Cars,
    Ammo,
    Pins,
}

impl BrokenLoopFlag {
    /// Parses a `BROKEN_LOOP_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "bounty" => Some(Self::Bounty),
            "water" => Some(Self::Water),
            "cars" => Some(Self::Cars),
            "ammo" => Some(Self::Ammo),
            "pins" => Some(Self::Pins),
            _ => None,
        }
    }

    /// The flag name as typed on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Bounty => "bounty",
            Self::Water => "water",
            Self::Cars => "cars",
            Self::Ammo => "ammo",
            Self::Pins => "pins",
        }
    }
}

/// Applies `--broken-loops=<name>`: teleports to that loop's pose and sets its state through public APIs.
pub(super) fn apply_broken_loop_flag(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &SessionState,
    flag: BrokenLoopFlag,
) {
    let pose = world
        .world_gen
        .clone()
        .and_then(|wgen| pose_for(&wgen, world, flag));
    match pose {
        Some((xz, yaw)) => teleport_player_and_stream(gpu, render, world, actors, session, xz, yaw),
        None => {
            log::warn!("broken-loops: no {} pose found, using plains", flag.key());
            apply_biome_tp(gpu, render, world, actors, session, world::BiomeId::Plains);
        }
    }
    if let Some(z) = actors.zombies.as_mut() {
        z.list.clear();
    }
    let Some(pos) = actors.player_ctrl.as_ref().map(|p| p.position) else {
        return;
    };
    log::info!("broken-loops: {} at {} {}", flag.key(), pos.x, pos.z);

    match flag {
        BrokenLoopFlag::Bounty => {
            if let Some(ps) = play.play.as_mut() {
                ps.camp.bounties.add_active_for_test(test_bounty());
                ps.inventory.add("wood", session.test_flags.broken_loop_wood.unwrap_or(TEST_WOOD_COUNT));
            }
        }
        BrokenLoopFlag::Ammo => {
            equip_test_weapon(render, world, actors, play, "pistol");
            if let Some(ps) = play.play.as_mut() {
                let have = ps.inventory.count("pistol_ammo");
                if have < TEST_AMMO_COUNT {
                    ps.inventory.add("pistol_ammo", TEST_AMMO_COUNT - have);
                }
            }
        }
        BrokenLoopFlag::Pins => {
            if let Some(ps) = play.play.as_mut() {
                ps.map.death_spot = Some(Vec2::new(pos.x + PIN_OFFSET_M, pos.z));
                ps.map.note_parked_car(Vec2::new(pos.x - CAR_PIN_OFFSET_M, pos.z));
            }
        }
        BrokenLoopFlag::Water | BrokenLoopFlag::Cars => {}
    }
}

/// The test bounty: deliver `wood` (R56-04 makes the turn-in take them from the bag).
fn test_bounty() -> BountyDef {
    BountyDef {
        id: "broken_loop_deliver_wood".to_string(),
        bounty_type: "deliver_items".to_string(),
        text: format!("Deliver {TEST_BOUNTY_TARGET} wood"),
        target: TEST_BOUNTY_TARGET,
        dollars: TEST_BOUNTY_DOLLARS,
        xp: 0,
        item: Some("wood".to_string()),
        // Far future: the bounty refresh drops active bounties whose expiry day has passed
        expires_on: i32::MAX,
        ..BountyDef::default()
    }
}

/// Pose `(xz, yaw)` for one loop, or `None` when the world has no spot for it.
fn pose_for(wgen: &WorldGenerator, world: &WorldState, flag: BrokenLoopFlag) -> Option<(Vec2, f32)> {
    match flag {
        BrokenLoopFlag::Bounty => camp_centre(wgen).map(|c| (c, 0.0)),
        BrokenLoopFlag::Water => water_pose(wgen, world),
        BrokenLoopFlag::Cars => gas_station_pose(wgen),
        BrokenLoopFlag::Ammo | BrokenLoopFlag::Pins => hit_feel_plains_pose(wgen),
    }
}

fn camp_centre(wgen: &WorldGenerator) -> Option<Vec2> {
    wgen.settlements().first().map(|s| Vec2::new(s.center.x, s.center.z))
}

/// Walks in from the first river bank to the water, then 1 m further in, facing along the river.
fn water_pose(wgen: &WorldGenerator, world: &WorldState) -> Option<(Vec2, f32)> {
    let network = wgen.rivers();
    let river = network.rivers().iter().find(|r| r.points.len() >= 2)?;
    let mid = river.points.len() / 2;
    let p_prev = river.points[mid.saturating_sub(1)];
    let p_next = river.points[(mid + 1).min(river.points.len() - 1)];
    let tangent = (p_next - p_prev).normalize_or(Vec2::X);
    let bank = Vec2::new(-tangent.y, tangent.x);
    let centre = river.points[mid];
    let half_w = river.widths.get(mid).copied().unwrap_or(4.0) * 0.5;
    let steps = (half_w / WATER_STEP_M).ceil() as i32;
    let wet = (0..=steps)
        .map(|i| centre + bank * (half_w - i as f32 * WATER_STEP_M))
        .find(|p| network.water_at(p.x, p.y).is_some())?;
    let spot = wet - bank * WATER_INTO_M;
    let depth = network.water_at(spot.x, spot.y).unwrap_or(0.0) - world.height(spot.x, spot.y);
    log::info!("broken-loops: water pose depth {depth:.2} m");
    Some((spot, yaw_facing(tangent)))
}

/// Twelve metres from the gas station nearest camp, facing it.
fn gas_station_pose(wgen: &WorldGenerator) -> Option<(Vec2, f32)> {
    let camp = camp_centre(wgen)?;
    let chunk = IVec2::new(
        (camp.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
        (camp.y / WorldGenerator::CHUNK_SIZE).floor() as i32,
    );
    let mut best: Option<(Vec2, f32)> = None;
    for dz in -POSE_CHUNK_RADIUS..=POSE_CHUNK_RADIUS {
        for dx in -POSE_CHUNK_RADIUS..=POSE_CHUNK_RADIUS {
            let (pois, _) = wgen.chunk_contents(chunk + IVec2::new(dx, dz));
            for poi in pois.iter().filter(|p| p.building_id == "gas_station") {
                let p = Vec2::new(poi.position.x, poi.position.z);
                let d2 = p.distance_squared(camp);
                if best.is_none_or(|(_, best_d2)| d2 < best_d2) {
                    best = Some((p, d2));
                }
            }
        }
    }
    let (station, _) = best?;
    Some((station + Vec2::new(CAR_POSE_OFFSET_M, 0.0), yaw_facing(Vec2::NEG_X)))
}
