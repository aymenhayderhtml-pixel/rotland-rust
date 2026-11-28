//! Tunnel props (R46b): the model name, world position and yaw of every tunnel piece and fixture.
//!
//! Pure: no GPU, no physics. Models are visual only (colliders come from `tunnel_walk.rs`). Each
//! 16 m piece is placed at its start point on the floor, turned to its chord (`yaw_for_dir`, the
//! Godot convention). Model +X runs along the tunnel and model +Y is the walkway side (see 02).

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::metro::tunnel::{SubwayTunnel, piece_count, piece_span, tunnel_length_m};
use crate::scatter::PropInstance;
use crate::metro::tunnel_path::{Run, run_for, runs, world, yaw_for_dir};
use crate::metro::tunnel_walk::wreck_body_lateral;

const SEGMENT: &str = "subway_tunnel_segment";
const TRACK: &str = "subway_tunnel_track_segment";
const WALKWAY: &str = "subway_tunnel_walkway_segment";
const PUDDLE: &str = "subway_tunnel_puddle";
const SIGNAL: &str = "subway_signal_light";
const WRECK: &str = "subway_wreck_car";
const RUBBLE: &str = "subway_rubble_side_pile";
const CRAWL: &str = "subway_crawl_gap";
const ROOM: &str = "subway_service_room";
const DOOR: &str = "subway_service_door";

/// Puddles sit on the track bed, this far from the centreline. // new: DECISIONS 2026-11-28 (track bed lateral)
const PUDDLE_LAT_M: f32 = -1.0;
/// Signal posts stand by the far wall, clear of the rails. // new: DECISIONS 2026-11-28 (post lateral)
const SIGNAL_LAT_M: f32 = -2.6;
/// No signal post closer than this past the wreck or the door. // new: DECISIONS 2026-11-28 (clear span)
const SIGNAL_CLEAR_M: f32 = 3.0;
/// Rubble side piles: arc offset from the wreck centre, lateral. // new: DECISIONS 2026-11-28 (pile spots)
const RUBBLE_AT: [(f32, f32); 2] = [(-6.5, -2.2), (6.5, 0.6)];
/// Crawl gap: arc offset from the wreck centre and lateral (visual only). // new: DECISIONS 2026-11-28
const CRAWL_AT: (f32, f32) = (9.0, -1.8);

/// Every tunnel prop whose position lies in chunk `coord` (the chunk of its position, as the station props).
pub fn tunnel_props_in_chunk(tunnels: &[SubwayTunnel], coord: IVec2) -> Vec<PropInstance> {
    let chunk_of = |p: Vec3| {
        IVec2::new(
            (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
            (p.z / WorldGenerator::CHUNK_SIZE).floor() as i32,
        )
    };
    tunnels
        .iter()
        .flat_map(tunnel_pieces)
        .filter(|(_, pos, _)| chunk_of(*pos) == coord)
        .map(|(model, pos, yaw)| PropInstance::new(model, pos, yaw, 1.0))
        .collect()
}

/// Every prop of tunnel `t`, as (model name, world position, yaw). Positions are on the floor.
pub fn tunnel_pieces(t: &SubwayTunnel) -> Vec<(&'static str, Vec3, f32)> {
    let rs = runs(&t.centreline);
    let floor = t.centreline[0].y;
    let total = tunnel_length_m(t);
    let half = t.bore_width_m * 0.5;
    let wreck_s = total * t.data.wreck_fraction;
    let door_s = total * t.data.door_fraction;
    let mut out = Vec::new();
    for k in 0..piece_count(t) {
        let (s0, s1) = piece_span(t, k);
        let yaw = chord_yaw(&rs, s0, s1);
        let origin = world(&rs, s0, 0.0, floor);
        for name in [SEGMENT, TRACK, WALKWAY] {
            out.push((name, origin, yaw));
        }
    }
    for i in 0..t.data.puddle_count {
        let s = total * (i as f32 + 1.0) / (t.data.puddle_count as f32 + 1.0);
        out.push((PUDDLE, world(&rs, s, PUDDLE_LAT_M, floor), dir_yaw(&rs, s)));
    }
    let every = t.data.signal_every_m;
    let wreck_span = t.wreck.length_m * 0.5 + SIGNAL_CLEAR_M;
    let mut s = every;
    while s < total - t.data.mouth_lead_m {
        let near_block = (s - wreck_s).abs() < wreck_span || (s - door_s).abs() < SIGNAL_CLEAR_M;
        if !near_block {
            out.push((SIGNAL, world(&rs, s, SIGNAL_LAT_M, floor), dir_yaw(&rs, s)));
        }
        s += every;
    }
    let car_lat = wreck_body_lateral(t);
    out.push((WRECK, world(&rs, wreck_s, car_lat, floor), t.wreck.yaw));
    for (ds, lat) in RUBBLE_AT {
        let s = wreck_s + ds;
        out.push((RUBBLE, world(&rs, s, lat, floor), dir_yaw(&rs, s)));
    }
    let (ds, lat) = CRAWL_AT;
    out.push((CRAWL, world(&rs, wreck_s + ds, lat, floor), dir_yaw(&rs, wreck_s + ds)));
    // The room and the door share one origin: the floor centre of the far-wall opening.
    let door_origin = world(&rs, door_s, -half, floor);
    let door_yaw = dir_yaw(&rs, door_s);
    out.push((ROOM, door_origin, door_yaw));
    out.push((DOOR, door_origin, door_yaw));
    out
}

/// Yaw of the chord from arc `s0` to arc `s1` (the piece's own direction).
fn chord_yaw(rs: &[Run], s0: f32, s1: f32) -> f32 {
    let a = world(rs, s0, 0.0, 0.0);
    let b = world(rs, s1, 0.0, 0.0);
    yaw_for_dir((Vec2::new(b.x, b.z) - Vec2::new(a.x, a.z)).normalize_or_zero())
}

/// Prop yaw of the tunnel direction at arc `s`.
fn dir_yaw(rs: &[Run], s: f32) -> f32 {
    yaw_for_dir(run_for(rs, s).dir)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::metro::tunnel_tests::built;

    #[test]
    fn each_tunnel_prop_is_placed_in_exactly_one_chunk() {
        let (_, tunnels) = built();
        for t in &tunnels {
            let pieces = tunnel_pieces(t);
            let coords: BTreeSet<(i32, i32)> = pieces
                .iter()
                .map(|(_, p, _)| {
                    let c = (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32;
                    let d = (p.z / WorldGenerator::CHUNK_SIZE).floor() as i32;
                    (c, d)
                })
                .collect();
            let placed: usize = coords
                .iter()
                .map(|&(x, z)| tunnel_props_in_chunk(std::slice::from_ref(t), IVec2::new(x, z)).len())
                .sum();
            assert_eq!(placed, pieces.len(), "{}: every prop placed once", t.id);
        }
    }
}
