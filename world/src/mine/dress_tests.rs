//! Tests for the mine's furniture placement (MINE-4C) and the detail pass (MINE-8B): the kit stands
//! on the carved floor, supports sit only in drifts and ramps, the walking path stays clear, the
//! lamps light every hall, the hall rails never cross, and the counts follow data/mine.json.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use super::dress::{dress, MineProp, RAIL};
use super::dress_clutter::Floor;
use super::lamps::hall_lamps_for;
use super::layout::node_index;
use super::{hall_lamps, local_lamps, CarvedShape, MineConfig, NodeKind, TunnelStyle};

const SEED: i32 = 42;

fn cfg() -> MineConfig {
    MineConfig::load().expect("data/mine.json loads")
}

/// The dressed kit, built once for all tests (the detail pass makes it expensive to rebuild).
fn kit() -> &'static [MineProp] {
    static KIT: OnceLock<Vec<MineProp>> = OnceLock::new();
    KIT.get_or_init(|| dress(&cfg(), SEED)).as_slice()
}

fn of<'a>(list: &'a [MineProp], model: &str) -> Vec<&'a MineProp> {
    list.iter().filter(|p| p.model == model).collect()
}

/// The new detail models of MINE-8B.
const DETAIL: [&str; 9] = [
    "mine_stalactites",
    "mine_lagging",
    "mine_vent_pipe",
    "mine_chain",
    "mine_bucket",
    "mine_lantern_floor",
    "mine_rocks_small",
    "mine_puddle",
    "mine_brace",
];

#[test]
fn dress_is_deterministic() {
    let c = cfg();
    assert_eq!(dress(&c, SEED), dress(&c, SEED), "the same seed gives the same kit");
}

#[test]
fn portal_stands_at_the_mouth_facing_out() {
    let portal = kit().first().expect("the kit starts with the portal");
    let c = cfg();
    assert_eq!(portal.model, "mine_portal");
    assert!((portal.local.x - c.dress.portal_x_m).abs() < 1e-6, "portal at the configured x");
    assert!(portal.local.y.abs() < 1e-6, "portal on the pad (floor 0)");
    assert!(portal.front.x > 0.99 && portal.front.y.abs() < 1e-6, "portal faces +X");
}

#[test]
fn supports_are_only_in_drifts_and_ramps() {
    let c = cfg();
    let supports: Vec<&MineProp> = kit()
        .iter()
        .filter(|p| p.model == "mine_support" || p.model == "mine_support_old")
        .collect();
    assert!(supports.len() >= 20, "many supports: {}", supports.len());
    for s in supports {
        let t = s.part - c.nodes.len();
        assert!(
            s.part >= c.nodes.len() && matches!(c.tunnels[t].style, TunnelStyle::Drift | TunnelStyle::Ramp),
            "support in part {} is not a drift or ramp",
            s.part
        );
    }
}

#[test]
fn supports_are_spaced_and_not_at_the_ends() {
    let c = cfg();
    for t in 0..c.tunnels.len() {
        let (a, b) = super::layout::tunnel_ends(&c, t);
        let len = (b - a).length();
        let part = c.nodes.len() + t;
        let mut at: Vec<f32> = kit()
            .iter()
            .filter(|p| p.part == part && p.model.starts_with("mine_support"))
            .map(|p| (Vec2::new(p.local.x - a.x, p.local.z - a.z)).length())
            .collect();
        at.sort_by(f32::total_cmp);
        for w in at.windows(2) {
            assert!(w[1] - w[0] >= c.dress.support_spacing_m * 0.9, "supports closer than spacing in tunnel {t}");
        }
        for d in &at {
            assert!(*d >= c.dress.support_end_clear_m * 0.9 && *d <= len - c.dress.support_end_clear_m * 0.9 + 0.5);
        }
    }
}

#[test]
fn level_three_has_old_supports() {
    let c = cfg();
    let old = of(kit(), "mine_support_old");
    assert!(!old.is_empty(), "some old supports exist");
    let deep = old.iter().filter(|p| {
        let t = p.part - c.nodes.len();
        let (a, b) = super::layout::tunnel_ends(&c, t);
        (a.y + b.y) * 0.5 < c.dress.old_below_m
    });
    assert!(deep.count() > 0, "level 3 (below oldBelowM) has old supports");
}

#[test]
fn rails_run_along_every_drift() {
    let c = cfg();
    let mut rails = 0usize;
    for t in 0..c.tunnels.len() {
        if c.tunnels[t].style != TunnelStyle::Drift {
            continue;
        }
        let part = c.nodes.len() + t;
        let pieces = kit().iter().filter(|p| p.part == part && p.model == RAIL).count();
        let (a, b) = super::layout::tunnel_ends(&c, t);
        let (start, end) = super::dress::rail_range(&c, t, (b - a).length());
        let run = (end - start).max(0.0) * (b - a).length();
        let want = (run / c.dress.rail_piece_m).floor() as usize;
        assert_eq!(pieces, want, "drift {t} has one rail piece per full 4 m of its run");
        rails += pieces;
    }
    assert!(rails > 40, "rails on many drifts: {rails}");
}

#[test]
fn carts_stand_on_rails_in_drifts() {
    let c = cfg();
    let carts: Vec<&MineProp> = kit().iter().filter(|p| p.model.starts_with("mine_cart")).collect();
    assert!(!carts.is_empty(), "carts exist");
    for k in carts {
        assert_eq!(c.tunnels[k.part - c.nodes.len()].style, TunnelStyle::Drift, "carts are on drift rails");
    }
}

#[test]
fn lamps_are_one_per_light_point_and_cables_join_them() {
    let c = cfg();
    assert_eq!(of(kit(), "mine_lamp").len(), local_lamps(&c).len(), "one lamp per light point");
    assert!(!of(kit(), "mine_cable").is_empty(), "cables exist");
}

#[test]
fn every_hall_has_enough_lamps() {
    // The wall ring plus a ceiling row: a big hall must never be lit by a handful of lamps.
    const MIN_HALL_LAMPS: usize = 8;
    let c = cfg();
    for (i, node) in c.nodes.iter().enumerate() {
        if !matches!(node.kind, NodeKind::Hall | NodeKind::Cavern) {
            continue;
        }
        let lamps = hall_lamps_for(&c, i);
        assert!(lamps.len() >= MIN_HALL_LAMPS, "{} has {} lamps, want {MIN_HALL_LAMPS}", node.id, lamps.len());
    }
}

#[test]
fn hall_lamps_are_not_in_rock() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    for p in hall_lamps(&c) {
        assert!(shape.distance(p) < 0.0, "hall lamp at {p:?} is inside rock");
    }
}

/// One rail piece as a horizontal segment (its two ends).
fn rail_segment(c: &MineConfig, p: &MineProp) -> (Vec2, Vec2) {
    let at = Vec2::new(p.local.x, p.local.z);
    let along = Vec2::new(p.front.x, p.front.y) * (c.dress.rail_piece_m * 0.5);
    (at - along, at + along)
}

/// True when two segments share more than a point: a real crossing or a length of overlap.
fn segments_clash(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let ab = b - a;
    let cd = d - c;
    let ac = c - a;
    let denom = ab.perp_dot(cd);
    if denom.abs() > 1e-6 {
        let t = ac.perp_dot(cd) / denom;
        let u = ac.perp_dot(ab) / denom;
        // Endpoint touches (a rail joining another) are allowed; interior crossings are not.
        return t > 1e-4 && t < 1.0 - 1e-4 && u > 1e-4 && u < 1.0 - 1e-4;
    }
    if ac.perp_dot(ab).abs() > 1e-4 {
        return false; // parallel and apart
    }
    let len = ab.length();
    if len < 1e-6 {
        return false;
    }
    let u = ab / len;
    let (c0, d0) = ((c - a).dot(u), (d - a).dot(u));
    let (lo, hi) = (c0.min(d0), c0.max(d0));
    hi.min(len) - lo.max(0.0) > 1e-3
}

/// Rail segments whose centre is inside the rail hall (plan view).
fn hall_rail_segments(c: &MineConfig) -> Vec<(Vec2, Vec2)> {
    let ni = node_index(c, &c.dress.rail_node).expect("rail hall exists");
    let node = &c.nodes[ni];
    let centre = Vec2::new(node.pos[0], node.pos[2]);
    let half = Vec2::new(node.size[0], node.size[2]);
    kit()
        .iter()
        .filter(|p| p.model == RAIL)
        .filter(|p| ((Vec2::new(p.local.x, p.local.z) - centre) / half).length() <= 1.0)
        .map(|p| rail_segment(c, p))
        .collect()
}

#[test]
fn hall_rails_never_cross_or_overlap() {
    let c = cfg();
    let segs = hall_rail_segments(&c);
    assert!(segs.len() >= 5, "the hall has a rail line: {}", segs.len());
    for (i, &(a, b)) in segs.iter().enumerate() {
        for (j, &(c0, d0)) in segs.iter().enumerate().skip(i + 1) {
            assert!(!segments_clash(a, b, c0, d0), "rail pieces {i} and {j} cross or overlap");
        }
    }
}

#[test]
fn hall_rails_are_one_straight_line() {
    let c = cfg();
    let ni = node_index(&c, &c.dress.rail_node).expect("rail hall exists");
    let node = &c.nodes[ni];
    let along_x = node.size[0] >= node.size[2];
    let rails: Vec<&MineProp> = kit().iter().filter(|p| p.model == RAIL && p.part == ni).collect();
    assert!(rails.len() >= 5);
    for r in &rails {
        if along_x {
            assert!((r.local.z - node.pos[2]).abs() < 1e-3, "the hall rail line keeps z");
            assert!((r.front - Vec2::X).length() < 1e-3, "the hall rail line runs along x");
        } else {
            assert!((r.local.x - node.pos[0]).abs() < 1e-3, "the hall rail line keeps x");
            assert!((r.front - Vec2::Y).length() < 1e-3, "the hall rail line runs along z");
        }
    }
}

#[test]
fn every_floor_piece_stands_on_carved_floor() {
    let c = cfg();
    let floor = Floor::new(&c, SEED);
    let standing = [
        "mine_support",
        "mine_support_old",
        "mine_rail",
        "mine_cart",
        "mine_cart_ore",
        "mine_crate",
        "mine_barrel",
        "mine_bucket",
        "mine_lantern_floor",
        "mine_puddle",
        "mine_brace",
    ];
    let mut checked = 0;
    for p in kit().iter().filter(|p| standing.contains(&p.model.as_str())) {
        let rim = p.local.y + 0.3;
        let below = p.local - Vec3::Y * 0.2;
        assert!(floor.distance(Vec3::new(p.local.x, rim, p.local.z)) < 0.0, "{} at {:?} starts in rock", p.model, p.local);
        assert!(floor.distance(below) >= -0.05, "{} at {:?} floats above the floor", p.model, p.local);
        checked += 1;
    }
    assert!(checked > 50, "enough floor pieces checked: {checked}");
}

#[test]
fn walking_path_stays_clear_of_clutter() {
    let c = cfg();
    let clear = c.dress.clear_path_m * 0.5;
    let clutter = ["mine_crate", "mine_crates_stack", "mine_barrel", "mine_toolrack", "mine_table", "mine_rubble", "mine_drill"];
    for p in kit().iter().filter(|p| clutter.contains(&p.model.as_str())) {
        let xz = Vec2::new(p.local.x, p.local.z);
        for t in 0..c.tunnels.len() {
            let (a, b) = super::layout::tunnel_ends(&c, t);
            let (a, b) = (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z));
            let ab = b - a;
            let s = ((xz - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
            let d = (xz - (a + ab * s)).length();
            assert!(d >= clear, "{} at {:?} blocks the path of tunnel {t} ({d:.2} m)", p.model, p.local);
        }
    }
}

#[test]
fn ladders_stand_in_the_hall_and_the_cavern() {
    let c = cfg();
    let ladders = of(kit(), "mine_ladder");
    assert_eq!(ladders.len(), c.dress.ladder_nodes.len(), "one ladder per listed node");
    for name in &c.dress.ladder_nodes {
        assert!(
            ladders.iter().any(|l| super::layout::part_name(&c, l.part) == *name),
            "a ladder in {name}"
        );
    }
}

#[test]
fn clutter_never_exceeds_its_count() {
    let c = cfg();
    for rule in &c.dress.clutter {
        let placed = kit()
            .iter()
            .filter(|p| p.model == rule.model && super::layout::part_name(&c, p.part) == rule.node)
            .count();
        assert!(placed <= rule.count, "{} in {}: {placed} of {}", rule.model, rule.node, rule.count);
    }
}

#[test]
fn drills_stand_next_to_the_ore_rooms() {
    let c = cfg();
    let drills = of(kit(), "mine_drill");
    assert!(!drills.is_empty(), "drills exist");
    for d in drills {
        let node = &c.nodes[d.part];
        let centre = Vec2::new(node.pos[0], node.pos[2]);
        let at = Vec2::new(d.local.x, d.local.z);
        assert!((at - centre).length() <= node.size[0].max(node.size[2]) * 1.2 + 0.1, "drill near its room");
    }
}

// --- MINE-8B: the detail pass ---

#[test]
fn detail_kinds_are_all_placed() {
    for model in DETAIL {
        assert!(!of(kit(), model).is_empty(), "{model} is placed");
    }
}

#[test]
fn detail_prop_counts_are_rich() {
    let mut counts = Vec::new();
    for model in DETAIL {
        counts.push((model, of(kit(), model).len()));
    }
    let total: usize = counts.iter().map(|(_, n)| n).sum();
    eprintln!("detail props: {counts:?} total {total}");
    assert!(total >= 300, "several hundred detail props: {total}");
}

#[test]
fn detail_floor_props_keep_the_path_clear() {
    let c = cfg();
    let d = &c.dress.detail;
    let floor = [
        ("mine_bucket", d.bucket_radius_m),
        ("mine_lantern_floor", d.lantern_radius_m),
        ("mine_rocks_small", d.rocks_radius_m),
        ("mine_puddle", d.puddle_radius_m),
        ("mine_brace", d.brace_radius_m),
        ("mine_lagging", d.lagging_radius_m),
    ];
    for (model, radius) in floor {
        for p in of(kit(), model) {
            let xz = Vec2::new(p.local.x, p.local.z);
            for t in 0..c.tunnels.len() {
                let (a, b) = super::layout::tunnel_ends(&c, t);
                let (a, b) = (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z));
                let ab = b - a;
                let s = ((xz - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                let dist = (xz - (a + ab * s)).length();
                assert!(
                    dist >= c.dress.clear_path_m * 0.5 + radius,
                    "{model} at {:?} blocks the path of tunnel {t} ({dist:.2} m)",
                    p.local
                );
            }
        }
    }
}

#[test]
fn stalactites_hang_from_air_ceilings() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    for p in of(kit(), "mine_stalactites") {
        assert!(shape.distance(p.local) < 0.0, "a stalactite starts in air at {:?}", p.local);
        assert!(
            shape.distance(p.local - Vec3::Y * 0.25) < 0.0,
            "the rock below a stalactite at {:?} is air",
            p.local
        );
    }
}

#[test]
fn vent_pipes_run_inside_the_drift_ceilings() {
    let c = cfg();
    let shape = CarvedShape::new(&c, SEED);
    let vents = of(kit(), "mine_vent_pipe");
    assert!(vents.len() >= 50, "vent pipes along the drifts: {}", vents.len());
    for p in vents {
        assert!(shape.distance(p.local) < 0.0, "a vent pipe is inside the tunnel air at {:?}", p.local);
    }
}

// --- MINE-8E: the big hall set pieces ---

use super::dress_hall::{foot_samples, path_clear, prop_foot, rail_segments, Foot, SegmentAxis};

/// The eight hall models of MINE-8E.
const HALL_MODELS: [&str; 8] = [
    "mine_office",
    "mine_hoist",
    "mine_cage",
    "mine_generator",
    "mine_ore_chute",
    "mine_sorting_table",
    "mine_stairs",
    "mine_walkway",
];

fn hall_props() -> Vec<&'static MineProp> {
    kit().iter().filter(|p| HALL_MODELS.contains(&p.model.as_str())).collect()
}

/// Expected count of every hall model, summed from the plan in data/mine.json.
fn hall_wanted(c: &MineConfig) -> Vec<(String, usize)> {
    let mut want: Vec<(String, usize)> = Vec::new();
    let add = |want: &mut Vec<(String, usize)>, model: &str, n: usize| match want.iter_mut().find(|(m, _)| m == model) {
        Some((_, k)) => *k += n,
        None => want.push((model.to_string(), n)),
    };
    for plan in &c.dress.hall.plans {
        if let Some(run) = &plan.run {
            add(&mut want, &run.walkway, run.walkway_count);
            add(&mut want, &run.stairs, run.stairs_count);
        }
        for model in &plan.wall {
            add(&mut want, model, 1);
        }
        for pair in &plan.near {
            add(&mut want, &pair[0], 1);
        }
        for model in &plan.rail {
            add(&mut want, model, 1);
        }
    }
    want
}

/// The hall feet (one per set piece) and the feet of the rest of the kit.
fn hall_feet(c: &MineConfig) -> Vec<(&'static MineProp, Foot)> {
    hall_props().into_iter().filter_map(|p| prop_foot(c, p).map(|f| (p, f))).collect()
}

fn kit_feet(c: &MineConfig) -> Vec<(usize, Foot)> {
    kit()
        .iter()
        .filter(|p| !HALL_MODELS.contains(&p.model.as_str()))
        .filter_map(|p| prop_foot(c, p).map(|f| (p.part, f)))
        .collect()
}

#[test]
fn hall_set_pieces_are_all_placed() {
    let c = cfg();
    let props = hall_props();
    let want = hall_wanted(&c);
    assert!(want.len() >= HALL_MODELS.len(), "the plan names every hall model");
    for (model, n) in want {
        let got = props.iter().filter(|p| p.model == model).count();
        assert_eq!(got, n, "{model}: {got} placed, {n} in the plan");
    }
}

#[test]
fn hall_set_pieces_stand_on_the_carved_floor() {
    let c = cfg();
    let floor = Floor::new(&c, SEED);
    let props = hall_props();
    assert!(props.len() >= 15, "the halls and caverns are dressed: {}", props.len());
    for p in props {
        let node = &c.nodes[p.part];
        let y = floor
            .floor_y(p.local.x, p.local.z, node.pos[1], node.size[1] * 2.0 + 2.0)
            .unwrap_or_else(|| panic!("{} at {:?} has no floor", p.model, p.local));
        assert!((p.local.y - y).abs() < 1e-2, "{} at {:?} is off the floor ({y})", p.model, p.local);
    }
}

#[test]
fn hall_set_pieces_rest_on_the_slope() {
    let c = cfg();
    let hc = &c.dress.hall;
    let floor = Floor::new(&c, SEED);
    for p in hall_props() {
        let node = &c.nodes[p.part];
        let Some(size) = hc.size_m.get(&p.model) else { continue };
        let front = Vec2::new(p.front.x, p.front.y);
        let side = Vec2::new(-front.y, front.x);
        let xz = Vec2::new(p.local.x, p.local.z);
        let (mut lo, mut hi) = (p.local.y, p.local.y);
        for sx in [-1.0, 1.0] {
            for sf in [-1.0, 1.0] {
                let q = xz + side * (sx * size.width_m * 0.5) + front * (sf * size.depth_m * 0.5);
                let f = floor
                    .floor_y(q.x, q.y, p.local.y + hc.max_bury_m, node.size[1] * 2.0 + 4.0)
                    .unwrap_or_else(|| panic!("{} at {:?} rises out of the floor", p.model, p.local));
                lo = lo.min(f);
                hi = hi.max(f);
            }
        }
        assert!(hi - p.local.y <= hc.max_bury_m + 1e-2, "{} at {:?} is buried {:.2} m", p.model, p.local, hi - p.local.y);
        assert!(p.local.y - lo <= hc.max_float_m + 1e-2, "{} at {:?} floats {:.2} m", p.model, p.local, p.local.y - lo);
    }
}

#[test]
fn hall_set_pieces_keep_the_path_and_rails_clear() {
    let c = cfg();
    let hc = &c.dress.hall;
    for p in hall_props() {
        let foot = prop_foot(&c, p).unwrap_or_else(|| panic!("{} has a footprint", p.model));
        for (q, r) in foot_samples(&foot) {
            assert!(
                path_clear(&c, p.part, q, r),
                "{} at {:?} blocks a tunnel",
                p.model,
                p.local
            );
            for (a, b) in rail_segments(&c, p.part) {
                let d = super::dress_clutter::dist_to_segment(q, a, b);
                assert!(d >= hc.rail_gap_m + r, "{} at {:?} is on the rail line ({d:.2} m)", p.model, p.local);
            }
        }
    }
}

#[test]
fn hall_set_pieces_do_not_overlap() {
    let c = cfg();
    let hc = &c.dress.hall;
    let feet = hall_feet(&c);
    for i in 0..feet.len() {
        for j in i + 1..feet.len() {
            let (pi, fi) = feet[i];
            let (pj, fj) = feet[j];
            if pi.part != pj.part {
                continue;
            }
            // Two walkway sections of one run join end to end with the smaller walkway gap.
            let joined = pi.model == pj.model && hc.segments.get(&pi.model) == Some(&SegmentAxis::Side);
            let need = if joined { hc.walkway_gap_m } else { hc.piece_gap_m };
            let gap = fi.gap(&fj);
            assert!(gap >= need - 1e-3, "{} and {} at {:?}/{:?} overlap ({gap:.2} m)", pi.model, pj.model, pi.local, pj.local);
        }
    }
    let existing = kit_feet(&c);
    for (p, f) in &feet {
        for (part, g) in &existing {
            if p.part != *part {
                continue;
            }
            let gap = f.gap(g);
            assert!(gap >= hc.piece_gap_m - 1e-3, "{} at {:?} overlaps the kit ({gap:.2} m)", p.model, p.local);
        }
    }
}

#[test]
fn hall_office_faces_the_open_floor() {
    let c = cfg();
    for p in hall_props().iter().filter(|p| p.model == "mine_office") {
        let node = &c.nodes[p.part];
        let centre = Vec2::new(node.pos[0], node.pos[2]);
        let at = Vec2::new(p.local.x, p.local.z);
        assert!(Vec2::new(p.front.x, p.front.y).dot(centre - at) > 0.0, "the office door faces the hall");
        let k = ((at - centre) / Vec2::new(node.size[0], node.size[2])).length();
        assert!(k >= c.dress.hall.wall_frac - 1e-3, "the office is in the wall band ({k:.2})");
    }
}

#[test]
fn hall_pairs_stand_together() {
    let c = cfg();
    let hc = &c.dress.hall;
    for plan in &hc.plans {
        let ni = node_index(&c, &plan.node).expect("plan node exists");
        for pair in &plan.near {
            let a: Vec<&MineProp> = kit().iter().filter(|p| p.part == ni && p.model == pair[0]).collect();
            let b: Vec<&MineProp> = kit().iter().filter(|p| p.part == ni && p.model == pair[1]).collect();
            assert_eq!(a.len(), 1, "one {}", pair[0]);
            assert!(!b.is_empty(), "{} exists", pair[1]);
            let d = b
                .iter()
                .map(|t| Vec2::new(a[0].local.x - t.local.x, a[0].local.z - t.local.z).length())
                .fold(f32::MAX, f32::min);
            assert!(d <= hc.near_max_m + 1e-3, "{} stands by {} ({d:.2} m)", pair[0], pair[1]);
        }
    }
}

#[test]
fn hall_walkway_run_joins_the_stairs() {
    let c = cfg();
    let hc = &c.dress.hall;
    for plan in &hc.plans {
        let Some(run) = &plan.run else { continue };
        let ni = node_index(&c, &plan.node).expect("plan node exists");
        let walk: Vec<&MineProp> = kit().iter().filter(|p| p.part == ni && p.model == run.walkway).collect();
        let stairs: Vec<&MineProp> = kit().iter().filter(|p| p.part == ni && p.model == run.stairs).collect();
        assert_eq!(walk.len(), run.walkway_count, "walkway sections");
        assert_eq!(stairs.len(), run.stairs_count, "stairs");
        let length = hc.size_m[&run.walkway].width_m;
        for w in walk.windows(2) {
            let d = Vec2::new(w[1].local.x - w[0].local.x, w[1].local.z - w[0].local.z).length();
            assert!((d - (length + hc.walkway_gap_m)).abs() < 1e-2, "walkway sections end to end ({d:.2} m)");
        }
        if walk.len() < 2 {
            continue;
        }
        let last = walk[walk.len() - 1];
        let dir = (Vec2::new(last.local.x - walk[0].local.x, last.local.z - walk[0].local.z)).normalize();
        let end = Vec2::new(last.local.x, last.local.z) + dir * (length * 0.5);
        let st = stairs[0];
        let top = Vec2::new(st.local.x, st.local.z) - Vec2::new(st.front.x, st.front.y) * hc.stairs_back_m;
        let gap = (top - end).length();
        assert!((gap - hc.stairs_gap_m).abs() < 1e-2, "the stairs' top landing meets the walkway end ({gap:.2} m)");
    }
}
