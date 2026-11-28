//! Loot crates of one New Halden subway tunnel (R46b). Pure: built from `SubwayTunnel`.
//!
//! Per tunnel: crates in the service room (`metro_tunnel_service`) and on the wreck's walkway-side
//! top (`metro_tunnel_wreck`). Crate ids are `tunnel_<tunnel>_service_<n>` and
//! `tunnel_<tunnel>_wreck_<n>` (n from 1). Counts come from `data/subway.json` `tunnels.crateCounts`.

use glam::{Vec2, Vec3};

use crate::biome::BiomeId;
use crate::loot::LootSpot;
use crate::metro::subway_loot::{ROOM_SPOT_FRACTION, facing_yaw};
use crate::metro::tunnel::{SubwayTunnel, tunnel_length_m};
use crate::metro::tunnel_path::{runs, world};
use crate::metro::tunnel_walk::wreck_body_lateral;

/// Loot table of the service room crates (`data/loot_tables.json`).
pub const SERVICE_TABLE: &str = "metro_tunnel_service";
/// Loot table of the wreck crates (`data/loot_tables.json`).
pub const WRECK_TABLE: &str = "metro_tunnel_wreck";

/// Every loot crate of one tunnel: service room first, then the wreck.
pub fn tunnel_loot(t: &SubwayTunnel) -> Vec<LootSpot> {
    let rs = runs(&t.centreline);
    let total = tunnel_length_m(t);
    let d = &t.data;
    let floor = t.centreline[0].y;
    let half = d.bore_width_m * 0.5;
    let wall = t.subway.wall_thickness_m;
    let mut out = Vec::new();

    // Service room: crates on the far wall, facing the tunnel centre in front of the door.
    let door_s = total * d.door_fraction;
    let room_lat = -(half + wall + d.room_depth_m * 0.5);
    let front = world(&rs, door_s, 0.0, floor);
    for (i, s) in spread(door_s, d.room_length_m, d.crate_counts.service).into_iter().enumerate() {
        let at = world(&rs, s, room_lat, floor);
        let yaw = facing_yaw(xz(at), xz(front));
        out.push(spot(t, "service", i, at, yaw, SERVICE_TABLE));
    }

    // Wreck: on the walkway-side top of the car body, facing the wreck centre.
    let wreck_s = total * d.wreck_fraction;
    let wreck_lat = wreck_body_lateral(t);
    let top = floor + t.subway.sizes.car_height_m;
    let wreck_at = t.wreck.centre;
    for (i, s) in spread(wreck_s, t.wreck.length_m, d.crate_counts.wreck).into_iter().enumerate() {
        let at = world(&rs, s, wreck_lat, top);
        let yaw = facing_yaw(xz(at), xz(wreck_at));
        out.push(spot(t, "wreck", i, at, yaw, WRECK_TABLE));
    }
    out
}

/// `n` spots spread evenly around arc position `centre` along a `length` (metres from mouth A).
fn spread(centre: f32, length: f32, n: u32) -> Vec<f32> {
    let step = 2.0 * ROOM_SPOT_FRACTION * length;
    (0..n).map(|i| centre + (i as f32 - (n as f32 - 1.0) * 0.5) * step).collect()
}

fn spot(t: &SubwayTunnel, kind: &str, i: usize, at: Vec3, yaw: f32, table: &str) -> LootSpot {
    let mut s = LootSpot::new(
        format!("tunnel_{}_{kind}_{}", t.id, i + 1),
        at,
        yaw,
        BiomeId::Plains,
    );
    s.table = Some(table.to_string());
    s
}

fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}
