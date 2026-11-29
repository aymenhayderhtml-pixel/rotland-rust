//! Loot crates for each New Halden subway station (R46a). Pure: built from `SubwayStation`.
//!
//! Per station: 2 crates in the ticket hall, 2 on the platform, 3 in the train (one per car).
//! Crate ids are `subway_<station>_<room>_<n>` (n from 1), and each crate uses the loot table
//! `metro_subway_<room>` from `data/loot_tables.json`.

use glam::{Vec2, Vec3};

use crate::biome::BiomeId;
use crate::loot::LootSpot;
use crate::metro::subway::SubwayStation;

/// Crates per room (Decision 8, R46a).
pub const HALL_CRATES: usize = 2; // new: DECISIONS 2026-11-28 (R46a Decision 8)
pub const PLATFORM_CRATES: usize = 2; // new: DECISIONS 2026-11-28 (R46a Decision 8)
pub const TRAIN_CRATES: usize = 3; // new: DECISIONS 2026-11-28 (R46a Decision 8, one per car)

/// The two hall crates stand this far either side of the centre line, between the shaft walls.
pub const HALL_CRATE_X_M: f32 = 4.5; // new: DECISIONS 2026-11-29 (R48: a quarter of the hall was inside the shaft walls)
/// The two platform crates sit at a quarter of its length either side of the centre.
pub const ROOM_SPOT_FRACTION: f32 = 0.25; // new: DECISIONS 2026-11-28 (even spacing)

/// Every loot crate of one station, hall then platform then train.
pub fn station_loot(st: &SubwayStation) -> Vec<LootSpot> {
    let plan = &st.layout.plan;
    let sizes = &st.layout.sizes;
    let mut out = Vec::with_capacity(HALL_CRATES + PLATFORM_CRATES + TRAIN_CRATES);

    let hall_span = HALL_CRATE_X_M;
    let hall_local = Vec2::from(plan.hall_centre_m);
    let hall_spots = [
        st.to_world(hall_local + Vec2::new(-hall_span, 0.0)),
        st.to_world(hall_local + Vec2::new(hall_span, 0.0)),
    ];
    push_room(&mut out, st, "hall", &hall_spots[..HALL_CRATES], st.hall_floor_y, st.hall_centre);

    let platform_span = sizes.platform_m[0] * ROOM_SPOT_FRACTION;
    let platform_local = Vec2::from(plan.platform_centre_m);
    let platform_spots = [
        st.to_world(platform_local + Vec2::new(-platform_span, 0.0)),
        st.to_world(platform_local + Vec2::new(platform_span, 0.0)),
    ];
    push_room(
        &mut out,
        st,
        "platform",
        &platform_spots[..PLATFORM_CRATES],
        st.platform_floor_y,
        st.platform_centre,
    );

    // Train: one crate at each car centre, facing the platform centre (the doors side).
    let cars: Vec<Vec2> = st.train_car_centres.iter().copied().take(TRAIN_CRATES).collect();
    push_room(&mut out, st, "train", &cars, st.platform_floor_y, st.platform_centre);
    out
}

/// Adds one crate per spot. `face` is where the crate turns to.
fn push_room(
    out: &mut Vec<LootSpot>,
    st: &SubwayStation,
    room: &str,
    spots: &[Vec2],
    floor_y: f32,
    face: Vec2,
) {
    for (i, p) in spots.iter().enumerate() {
        let crate_id = format!("subway_{}_{}_{}", st.id, room, i + 1);
        let mut spot = LootSpot::new(
            crate_id,
            Vec3::new(p.x, floor_y, p.y),
            facing_yaw(*p, face),
            BiomeId::Plains,
        );
        spot.table = Some(format!("metro_subway_{room}"));
        out.push(spot);
    }
}

/// World yaw that faces from `from` toward `to` (forward = (-sin yaw, -cos yaw) in XZ).
pub fn facing_yaw(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    if d.length_squared() < 1e-6 {
        return 0.0;
    }
    (-d.x).atan2(-d.y)
}
