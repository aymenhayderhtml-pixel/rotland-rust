//! Tests for the mine generator: data, layout graph, shape signs, meshes, shading and the stats report.

use std::time::Instant;

use glam::{IVec3, Vec2, Vec3};

use super::config::TunnelStyle;

use super::*;
use super::layout;
use super::mesh::extract;

fn cfg() -> MineConfig {
    MineConfig::load().expect("data/mine.json loads")
}

const SEED: i32 = 1234;

/// A placement at the origin, and ground far below every block: nothing is cut by the ground.
const PLAIN: MineSite = MineSite { origin: Vec3::ZERO, yaw: 0.0 };

fn deep(_x: f32, _z: f32) -> f32 {
    -1000.0
}

fn tri_normal(positions: &[Vec3], tri: &[u32]) -> Vec3 {
    let (a, b, c) = (positions[tri[0] as usize], positions[tri[1] as usize], positions[tri[2] as usize]);
    (b - a).cross(c - a).normalize_or_zero()
}

#[test]
fn mine_data_loads_and_validates() {
    let c = cfg();
    assert!(c.nodes.len() > 10, "layout has nodes");
    assert!(c.tunnels.len() > 10, "layout has tunnels");
    assert!(c.ore_spots.iter().all(|o| o.count > 0));
    assert!(MineConfig::from_json("{}").is_err(), "empty config is refused");
}

#[test]
fn every_node_is_reachable_from_entrance() {
    let c = cfg();
    let seen = layout::reachable_from(&c, "entrance");
    for (i, node) in c.nodes.iter().enumerate() {
        assert!(seen[i], "node {} is not reachable from the entrance", node.id);
    }
    assert!(layout::node_index(&c, "bend").is_some(), "bend node exists");
}

#[test]
fn total_passage_length_is_medium() {
    let len = layout::passage_length(&cfg());
    assert!((550.0..=1000.0).contains(&len), "passage length {len} m");
}

#[test]
fn sdf_is_air_at_nodes_and_tunnel_middles() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    for node in &c.nodes {
        let d = shape.distance(Vec3::from_array(node.pos));
        assert!(d < 0.0, "node {} centre is air, d={d}", node.id);
    }
    for t in 0..c.tunnels.len() {
        let (a, b) = layout::tunnel_ends(&c, t);
        let d = shape.distance((a + b) * 0.5);
        assert!(d < 0.0, "tunnel {t} middle is air, d={d}");
    }
    let (lo, hi) = layout::all_bounds(&c);
    let out = Vec3::splat(10.0);
    assert!(shape.distance(lo - out) > 0.0, "10 m outside the low corner is rock");
    assert!(shape.distance(hi + out) > 0.0, "10 m outside the high corner is rock");
}

#[test]
fn same_seed_gives_identical_block() {
    let c = cfg();
    let block = IVec3::new(-2, -1, 0); // the entrance ramp
    let g = Ground { site: &PLAIN, height: &deep, cell_m: 2.0 };
    let a = build_block(&c, SEED, &g, block, c.voxel_m);
    let b = build_block(&c, SEED, &g, block, c.voxel_m);
    assert!(!a.indices.is_empty(), "first block has triangles");
    assert_eq!(a, b);
}

#[test]
fn neighbouring_blocks_share_edge_vertices() {
    let c = cfg();
    let list = blocks_near_mine(&c);
    let g = Ground { site: &PLAIN, height: &deep, cell_m: 2.0 };
    let tol = 1e-3;
    let mut checked = 0;
    for &block in &list {
        let next = block + IVec3::X;
        if !list.contains(&next) {
            continue;
        }
        let a = build_block(&c, SEED, &g, block, c.voxel_m);
        let b = build_block(&c, SEED, &g, next, c.voxel_m);
        let edge_x = a.bounds.1.x;
        let edge: Vec<Vec3> = a
            .positions
            .iter()
            .copied()
            .filter(|p| p.x > edge_x - c.voxel_m + tol)
            .collect();
        if edge.is_empty() {
            continue;
        }
        for p in &edge {
            let found = b.positions.iter().any(|q| q.distance(*p) < tol);
            assert!(found, "vertex {p:?} on the seam has no partner in the next block");
        }
        checked += 1;
        if checked >= 3 {
            break;
        }
    }
    assert!(checked > 0, "found a seam to check");
}

#[test]
fn triangles_face_the_air() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    let mut total = 0;
    let mut ok = 0;
    for block in [IVec3::new(-2, -1, 0), IVec3::new(-2, -1, -1), IVec3::new(-3, -1, 0)] {
        let g = Ground { site: &PLAIN, height: &deep, cell_m: 2.0 };
        let Some(s) = extract(&c, SEED, &g, block, c.voxel_m) else { continue };
        for tri in s.indices.as_chunks::<3>().0.iter().step_by(37).take(200) {
            let n = tri_normal(&s.positions, tri);
            let centroid = (s.positions[tri[0] as usize] + s.positions[tri[1] as usize] + s.positions[tri[2] as usize]) / 3.0;
            total += 1;
            if shape.distance(centroid + n * 0.1) < 0.0 {
                ok += 1;
            }
        }
    }
    assert!(total > 0);
    assert!(ok as f32 >= total as f32 * 0.95, "{ok} of {total} triangles face the air");
}

#[test]
fn entrance_floor_is_the_mouth_level_and_the_adit_is_level() {
    let c = cfg();
    let node = |id: &str| c.nodes.iter().find(|n| n.id == id).expect("node exists").clone();
    let e = node("entrance");
    assert!((e.pos[1] - e.size[1]).abs() < 1e-4, "entrance floor at y=0");
    let ceiling = e.pos[1] + e.size[1];
    assert!((3.5..=4.0).contains(&ceiling), "entrance ceiling {ceiling} m");
    let drift = c.tunnels.iter().find(|t| t.from == "entrance" && t.to == "adit").expect("entrance drift");
    assert_eq!(drift.style, TunnelStyle::Drift, "the way in is a drift");
    let (a, b) = layout::tunnel_ends(&c, c.tunnels.iter().position(|t| t.to == "adit").unwrap());
    assert!((a.y - b.y).abs() < 1e-4, "the drift into the hill is level");
    assert!(((a - b).length() - 18.0).abs() < 0.5, "the adit is about 18 m in");
}

#[test]
fn entrance_ramps_are_at_most_fifteen_percent() {
    let c = cfg();
    for (t, tun) in c.tunnels.iter().enumerate() {
        // The ramps from the mouth to the first hall (the spiral ramps are steeper; see Worker notes).
        let near = ["adit", "bend", "l1hall"];
        if tun.style != TunnelStyle::Ramp || !near.contains(&tun.from.as_str()) || !near.contains(&tun.to.as_str()) {
            continue;
        }
        let (a, b) = layout::tunnel_ends(&c, t);
        let run = Vec2::new(a.x - b.x, a.z - b.z).length();
        let slope = (a.y - b.y).abs() / run;
        assert!(slope <= 0.15, "ramp {} to {} is {:.1}%", tun.from, tun.to, slope * 100.0);
    }
}

#[test]
fn adit_ramp_floor_is_walkable() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    // The ramp from the adit to the bend: at x=-30 its centre is on the slope, the floor one half
    // height lower.
    let t = c.tunnels.iter().position(|t| t.from == "adit" && t.to == "bend").expect("adit ramp");
    let (a, b) = layout::tunnel_ends(&c, t);
    let x = -30.0;
    let centre_y = a.y + (b.y - a.y) * (a.x - x) / (a.x - b.x);
    let planned = centre_y - c.tunnels[t].height * 0.5;
    let mut y = centre_y + 0.5;
    let mut prev = shape.distance(Vec3::new(x, y, 0.0));
    assert!(prev < 0.0, "the centre is air");
    let mut floor = None;
    while y > centre_y - 10.0 {
        y -= 0.01;
        let d = shape.distance(Vec3::new(x, y, 0.0));
        if prev < 0.0 && d >= 0.0 {
            floor = Some(y);
            break;
        }
        prev = d;
    }
    let floor = floor.expect("floor found under the ramp");
    assert!((floor - planned).abs() <= 0.3, "floor {floor} vs planned {planned}");
}

#[test]
fn ore_spots_sit_on_rock_surface() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    let ores = ore_spot_positions(&c, SEED);
    assert!(!ores.is_empty(), "some ore spots were placed");
    for (_, p) in &ores {
        assert!(shape.distance(*p).abs() <= c.voxel_m * 2.0, "ore at {p:?} is not on the surface");
    }
}

#[test]
fn mine_stats_report() {
    let c = cfg();
    let started = Instant::now();
    let blocks = blocks_near_mine(&c);
    let g = Ground { site: &PLAIN, height: &deep, cell_m: 2.0 };
    let (mut render_tris, mut collider_tris) = (0usize, 0usize);
    for &block in &blocks {
        render_tris += build_block(&c, SEED, &g, block, c.voxel_m).indices.len() / 3;
        collider_tris += build_collider_block(&c, SEED, &g, block).indices.len() / 3;
    }
    let secs = started.elapsed().as_secs_f32();
    eprintln!(
        "mine stats: blocks={} render_triangles={} collider_triangles={} build_time_s={secs:.2} (single thread)",
        blocks.len(),
        render_tris,
        collider_tris
    );
    assert!(!blocks.is_empty());
    assert!(render_tris > 0);
}

#[test]
fn part_at_finds_nodes_and_tunnels() {
    let c = cfg();
    for (name, want) in [("coal", "coal"), ("l1hall", "l1hall"), ("cavern", "cavern")] {
        let node = layout::node_index(&c, name).expect("node exists");
        let centre = Vec3::from_array(c.nodes[node].pos);
        let found = part_at(&c, SEED, centre).map(|p| part_name(&c, p));
        assert_eq!(found.as_deref(), Some(want), "centre of {name}");
    }
    let t = layout::part_index(&c, "l1hall-coal").expect("tunnel exists");
    let (a, b) = layout::tunnel_ends(&c, t - c.nodes.len());
    let mid = (a + b) * 0.5;
    assert_eq!(part_at(&c, SEED, mid).map(|p| part_name(&c, p)).as_deref(), Some("l1hall-coal"));
}

#[test]
fn part_at_is_none_in_rock_and_outside() {
    let c = cfg();
    assert_eq!(part_at(&c, SEED, Vec3::new(0.0, 0.0, 60.0)), None, "open air far from the mouth");
    assert_eq!(part_at(&c, SEED, Vec3::new(-60.0, 40.0, 0.0)), None, "rock above the ramp");
}

#[test]
fn hops_count_graph_steps() {
    let c = cfg();
    let hall = layout::node_index(&c, "l1hall").expect("hall");
    let hops = layout::hops_from(&c, hall);
    assert_eq!(hops[hall], 0);
    let coal_tunnel = layout::part_index(&c, "l1hall-coal").expect("tunnel");
    assert_eq!(hops[coal_tunnel], 1, "a tunnel touching the hall is one step");
    let coal = layout::node_index(&c, "coal").expect("coal");
    assert_eq!(hops[coal], 2, "its far room is two steps");
    let lvl3 = layout::node_index(&c, "lvl3").expect("lvl3");
    assert!(hops[lvl3] > 3, "level 3 is far from the level 1 hall");
}
