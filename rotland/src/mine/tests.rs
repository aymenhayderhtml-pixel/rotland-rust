//! Unit tests for the pure parts of the mine in the game (MINE-2B).

use std::f32::consts::FRAC_PI_2;

use glam::Vec3;

use super::build::build_one;
use super::draw::to_vertices;
use super::solid::{solid_action, SolidAction};
use super::spot::{local_spot, yaw_facing_xz, MineSpot};
use super::{dist_to_box, MineGame};
use world::mine::{MineBlockMesh, MineConfig};

fn game() -> MineGame {
    MineGame::load().expect("data/mine.json has a game block")
}

#[test]
fn game_block_has_the_planned_numbers() {
    let g = game();
    assert_eq!(g.draw_range_m, 250.0);
    assert_eq!(g.solid_range_m, 120.0);
    assert_eq!(g.solid_off_extra_m, 40.0);
    assert_eq!(g.uploads_per_frame, 4);
    assert_eq!(g.entrance_spot_m, 14.0);
    assert_eq!(g.hall_node, "l1hall");
    assert_eq!(g.drift_node, "coal");
}

#[test]
fn spot_names_parse() {
    assert_eq!(MineSpot::parse("Entrance"), Some(MineSpot::Entrance));
    assert_eq!(MineSpot::parse(" hall "), Some(MineSpot::Hall));
    assert_eq!(MineSpot::parse("Drift"), Some(MineSpot::Drift));
    assert_eq!(MineSpot::parse("bend"), None);
}

#[test]
fn hall_spot_is_the_hall_node() {
    let cfg = MineConfig::load().expect("mine config");
    let (local, facing) = local_spot(MineSpot::Hall, &cfg, &game()).expect("hall node");
    assert_eq!(local, Vec3::new(-34.5, -25.2, -147.0));
    assert_eq!(facing, Vec3::X);
}

#[test]
fn entrance_spot_faces_the_mouth() {
    let cfg = MineConfig::load().expect("mine config");
    let (local, facing) = local_spot(MineSpot::Entrance, &cfg, &game()).expect("entrance");
    assert_eq!(local, Vec3::new(14.0, 0.0, 0.0));
    // The facing vector points from the pad back to the mouth at the origin.
    assert!((local + facing).length() < 1e-5);
}

#[test]
fn drift_spot_stands_in_the_coal_drift_facing_the_room() {
    let (c, g) = (MineConfig::load().expect("mine config"), game());
    let coal = c.nodes.iter().find(|n| n.id == g.drift_node).expect("drift node");
    let target = Vec3::from_array(coal.pos);
    let (at, facing) = local_spot(MineSpot::Drift, &c, &g).expect("drift spot");
    let to_room = (target - at).normalize();
    assert!(facing.dot(to_room) > 0.99, "the drift spot looks at the room: {facing:?} vs {to_room:?}");
    // It is in the drift, back from the room and off the centre line (beside the rails).
    let t = (0..c.tunnels.len()).find(|&t| {
        let (a, b) = tunnel_ends(&c, t);
        a.distance(target) < 1e-3 || b.distance(target) < 1e-3
    }).expect("the tunnel to the drift node");
    let (a, b) = tunnel_ends(&c, t);
    let seg = (b - a).normalize();
    let off = at - (a + seg * (at - a).dot(seg));
    assert!((off.length() - g.drift_side_m).abs() < 0.1, "beside the rails by driftSideM: {}", off.length());
    assert!((at - target).length() < (b - a).length(), "inside the tunnel, not past it");
    // Inside mode: the coal drift is not one of the parts seen from outside.
    let out = outside_ids(&c, &g);
    assert!(classify(&c, MINE_SEED, &out, at).inside, "the drift spot is inside the mine");
}

#[test]
fn props_face_where_the_dress_list_says() {
    // A prop whose front is mine-local +X: at site yaw 0 that is world -Z (yaw 0, the model's own
    // front), and the site yaw turns it further (a quarter turn gives yaw +PI/2).
    use glam::Vec2;
    use super::props::world_place;
    use world::mine::{MineProp, MineSite};
    let prop = MineProp { model: "mine_crate".into(), local: Vec3::new(2.0, 0.0, 3.0), front: Vec2::X, part: 0 };
    let site = MineSite { origin: Vec3::new(10.0, 1.0, -5.0), yaw: 0.0 };
    let (at, yaw) = world_place(&prop, &site);
    assert_eq!(at, Vec3::new(13.0, 1.0, -7.0));
    assert!(yaw.abs() < 1e-5, "local +X at yaw 0 is world -Z: yaw {yaw}");
    let turned = MineSite { yaw: FRAC_PI_2, ..site };
    let (_, yaw) = world_place(&prop, &turned);
    assert!((yaw - FRAC_PI_2).abs() < 1e-5, "turned a quarter: yaw {yaw}");
}

#[test]
fn yaw_matches_the_godot_convention() {
    // Facing east (+X) is yaw -PI/2 (AGENTS.md rule 7).
    assert!((yaw_facing_xz(1.0, 0.0) + FRAC_PI_2).abs() < 1e-5);
    // Facing north (-Z) is yaw 0: forward = (-sin 0, -cos 0) = (0, -1).
    assert!(yaw_facing_xz(0.0, -1.0).abs() < 1e-5);
    // Whatever the yaw, forward = (-sin yaw, -cos yaw) points the same way as the input.
    let (dx, dz) = (0.6f32, -0.8f32);
    let yaw = yaw_facing_xz(dx, dz);
    assert!((-yaw.sin() - dx).abs() < 1e-5 && (-yaw.cos() - dz).abs() < 1e-5);
}

#[test]
fn solid_block_hysteresis() {
    // Added inside the range, kept while between the two ranges, removed only beyond the outer one.
    assert_eq!(solid_action(false, 100.0, 120.0, 160.0), SolidAction::Add);
    assert_eq!(solid_action(false, 130.0, 120.0, 160.0), SolidAction::Keep);
    assert_eq!(solid_action(true, 130.0, 120.0, 160.0), SolidAction::Keep);
    assert_eq!(solid_action(true, 161.0, 120.0, 160.0), SolidAction::Remove);
    assert_eq!(solid_action(false, 300.0, 120.0, 160.0), SolidAction::Keep);
}

#[test]
fn distance_to_a_box() {
    let bounds = (Vec3::ZERO, Vec3::splat(10.0));
    assert_eq!(dist_to_box(Vec3::splat(5.0), bounds), 0.0);
    assert!((dist_to_box(Vec3::new(13.0, 5.0, 5.0), bounds) - 3.0).abs() < 1e-5);
}

#[test]
fn vertices_are_a_triangle_list_with_face_normals() {
    let mesh = MineBlockMesh {
        positions: vec![Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::Y],
        indices: vec![0, 2, 1, 0, 1, 3],
        colors: vec![[10, 20, 30, 255]; 4],
        ..Default::default()
    };
    let verts = to_vertices(&mesh);
    assert_eq!(verts.len(), 6);
    let n = verts[0].normal;
    assert!((n[1].abs() - 1.0).abs() < 1e-5, "first face is flat on the ground: {n:?}");
    assert_eq!(verts[3].position, [0.0, 0.0, 0.0]);
    assert_eq!(verts[0].color, [10, 20, 30, 255]);
    assert_eq!(verts[0].bone, 0);
}

#[test]
fn a_block_far_from_the_rock_builds_nothing() {
    // Far outside the mine's footprint: the layout has no rock there, so no block is made.
    let cfg = MineConfig::load().expect("mine config");
    let site = world::mine::MineSite { origin: Vec3::new(500.0, 0.0, 500.0), yaw: 0.0 };
    let height = |_: f32, _: f32| 0.0;
    let block = glam::IVec3::new(1000, 1000, 1000);
    assert!(build_one(&cfg, 42, &site, &height, block).is_none());
}

// --- MINE-3: inside mode, visible blocks, lamps ---

use super::inside::classify;
use super::lamps::{nearest, world_lamps};
use world::mine::{hall_lamps, tunnel_lamps};
use super::visible::{touches_any, within_hops};
use world::mine::{hops_from, part_index, tunnel_ends};

const MINE_SEED: i32 = 1234;

fn outside_ids(cfg: &MineConfig, g: &MineGame) -> Vec<usize> {
    g.outside_parts.iter().filter_map(|n| part_index(cfg, n)).collect()
}

#[test]
fn outside_parts_all_exist_in_the_layout() {
    let (c, g) = (MineConfig::load().expect("mine config"), game());
    assert_eq!(outside_ids(&c, &g).len(), g.outside_parts.len(), "every outside part name is a part");
}

#[test]
fn hall_spot_is_inside_and_entrance_spot_is_not() {
    let (c, g) = (MineConfig::load().expect("mine config"), game());
    let out = outside_ids(&c, &g);
    let (hall, _) = local_spot(MineSpot::Hall, &c, &g).expect("hall spot");
    assert!(classify(&c, MINE_SEED, &out, hall).inside, "the level 1 hall is inside");
    let (entrance, _) = local_spot(MineSpot::Entrance, &c, &g).expect("entrance spot");
    assert!(!classify(&c, MINE_SEED, &out, entrance).inside, "the entrance spot is outside");
    let mouth = Vec3::from_array(c.nodes[0].pos);
    assert!(!classify(&c, MINE_SEED, &out, mouth).inside, "the mouth room is seen from outside");
}

#[test]
fn ten_metres_past_the_bend_is_inside() {
    let (c, g) = (MineConfig::load().expect("mine config"), game());
    let out = outside_ids(&c, &g);
    let bend = layout_node(&c, "bend");
    let hall = layout_node(&c, &g.hall_node);
    let dir = (hall - bend).normalize();
    let past = bend + dir * 10.0;
    let view = classify(&c, MINE_SEED, &out, past);
    assert!(view.inside, "10 m down the bend->l1hall ramp is inside");
    assert_eq!(view.part.map(|p| world::mine::part_name(&c, p)).as_deref(), Some("bend-l1hall"));
    assert!(!classify(&c, MINE_SEED, &out, bend).inside, "the bend itself is still seen from outside");
}

fn layout_node(c: &MineConfig, id: &str) -> Vec3 {
    let n = c.nodes.iter().find(|n| n.id == id).expect("node");
    Vec3::from_array(n.pos)
}

#[test]
fn visible_blocks_inside_follow_the_graph() {
    let (c, g) = (MineConfig::load().expect("mine config"), game());
    let hall = world::mine::part_index(&c, &g.hall_node).expect("hall part");
    let hops = hops_from(&c, hall);
    let max = g.visible_hops;
    assert!(within_hops(&[hall], &hops, max), "the hall's own blocks are drawn");
    let lvl3 = world::mine::part_index(&c, "lvl3").expect("lvl3");
    assert!(!within_hops(&[lvl3], &hops, max), "level 3 blocks are not drawn from the hall");
    assert!(!within_hops(&[], &hops, max), "a block with no parts is never drawn inside");
}

#[test]
fn visible_blocks_outside_are_the_entrance_parts_only() {
    let (c, g) = (MineConfig::load().expect("mine config"), game());
    let out = outside_ids(&c, &g);
    let adit = world::mine::part_index(&c, "adit").expect("adit");
    let hall = world::mine::part_index(&c, &g.hall_node).expect("hall");
    assert!(touches_any(&[adit, hall], &out), "a block touching the adit is drawn outside");
    assert!(!touches_any(&[hall], &out), "a hall-only block is hidden from outside");
}

#[test]
fn every_tunnel_has_lamps_at_the_planned_spacing() {
    let c = MineConfig::load().expect("mine config");
    for t in 0..c.tunnels.len() {
        let lamps = tunnel_lamps(&c, t);
        assert!(!lamps.is_empty(), "tunnel {t} has a lamp");
        let (a, b) = tunnel_ends(&c, t);
        let len = a.distance(b);
        for pair in lamps.windows(2) {
            let gap = pair[0].distance(pair[1]);
            assert!((gap - c.lamps.spacing_m).abs() <= 1.0, "tunnel {t} lamp gap {gap}");
        }
        assert!(lamps.iter().all(|p| p.distance(a) <= len + 1.0 && p.distance(b) <= len + 1.0));
    }
    assert!(!hall_lamps(&c).is_empty(), "halls and caverns have lamps");
}

#[test]
fn lamp_list_is_deterministic_and_nearest_first() {
    let c = MineConfig::load().expect("mine config");
    let site = world::mine::MineSite { origin: Vec3::ZERO, yaw: 0.0 };
    let lamps = crate::inside_world::mine_inside(&c, site, MINE_SEED).expect("mine inside world").def.lamps;
    let a = world_lamps(&c, &site, &lamps);
    let b = world_lamps(&c, &site, &lamps);
    assert_eq!(a.len(), b.len());
    assert!(a.iter().zip(&b).all(|(x, y)| x.position == y.position), "same lamps every time");
    let at = Vec3::new(-34.5, -25.2, -147.0);
    let near = nearest(&a, at, 5);
    assert_eq!(near.len(), 5);
    assert!(near.windows(2).all(|w| w[0].position.distance(at) <= w[1].position.distance(at)));
    assert_eq!(nearest(&a, at, 1000).len(), a.len(), "asking for more than exist gives all");
}

// --- MINE-3B: baked light ---

#[test]
fn renderer_items_without_mine_light_say_so() {
    // Every `DrawItem { .. }` literal in the game and examples names its `baked` field (None outside the mine).
    let sources = [
        include_str!("../app/render_frame/world_props.rs"),
        include_str!("../metro_render/skyline.rs"),
        include_str!("../../examples/humanoid_view.rs"),
        include_str!("draw.rs"),
    ];
    let mut literals = 0;
    for src in sources {
        for (at, _) in src.match_indices("DrawItem {") {
            let end = src[at..].find('}').map_or(src.len(), |e| at + e);
            assert!(src[at..end].contains("baked"), "DrawItem without baked: {}", &src[at..end]);
            literals += 1;
        }
    }
    assert!(literals >= 4, "the literals were found ({literals})");
}

#[test]
fn ore_and_mine_furniture_reach_the_draw_groups() {
    // Placed props must be in the lighting list AND in the batching groups of render_frame.rs,
    // otherwise they are lit but never drawn (MINE-4C item 3).
    let src = include_str!("../app/render_frame.rs");
    for name in ["ore_placed", "mine_props"] {
        let placed = format!(".chain({name}.iter())");
        let groups = format!(".chain({name}.iter().map(crate::props::PropGroup::One))");
        assert!(src.contains(&placed), "{name} is in the placed list");
        assert!(src.contains(&groups), "{name} is in the draw groups");
    }
}

#[test]
fn mine_lamp_colour_is_warm_and_scaled_for_the_bake() {
    let c = MineConfig::load().expect("mine config");
    let lin = engine::render::lit::srgb_to_linear(Vec3::from_array(c.lamps.rgb)) * c.lamps.baked_max;
    assert!(lin.x > 0.0 && lin.y > 0.0 && lin.z > 0.0, "a warm colour with some light");
    assert!(lin.x >= lin.z, "the lamp colour is warm (more red than blue)");
}
