//! Tests for the mine's furniture placement (MINE-4C): the kit stands on the carved floor, supports
//! sit only in drifts and ramps, the walking path stays clear, and the counts follow data/mine.json.

use glam::{Vec2, Vec3};

use super::dress::{dress, MineProp};
use super::dress_clutter::Floor;
use super::{local_lamps, MineConfig, TunnelStyle};
use super::layout::{part_name, tunnel_ends};

const SEED: i32 = 42;

fn cfg() -> MineConfig {
    MineConfig::load().expect("data/mine.json loads")
}

fn of<'a>(kit: &'a [MineProp], model: &str) -> Vec<&'a MineProp> {
    kit.iter().filter(|p| p.model == model).collect()
}

#[test]
fn dress_is_deterministic() {
    let c = cfg();
    assert_eq!(dress(&c, SEED), dress(&c, SEED), "the same seed gives the same kit");
}

#[test]
fn portal_stands_at_the_mouth_facing_out() {
    let c = cfg();
    let kit = dress(&c, SEED);
    let portal = kit.first().expect("the kit starts with the portal");
    assert_eq!(portal.model, "mine_portal");
    assert!((portal.local.x - c.dress.portal_x_m).abs() < 1e-6, "portal at the configured x");
    assert!(portal.local.y.abs() < 1e-6, "portal on the pad (floor 0)");
    assert!(portal.front.x > 0.99 && portal.front.y.abs() < 1e-6, "portal faces +X");
}

#[test]
fn supports_are_only_in_drifts_and_ramps() {
    let c = cfg();
    let kit = dress(&c, SEED);
    let supports: Vec<&MineProp> = kit
        .iter()
        .filter(|p| p.model == "mine_support" || p.model == "mine_support_old")
        .collect();
    assert!(supports.len() >= 20, "many supports: {}", supports.len());
    for s in supports {
        let t = s.part - c.nodes.len();
        assert!(
            s.part >= c.nodes.len() && matches!(c.tunnels[t].style, TunnelStyle::Drift | TunnelStyle::Ramp),
            "support in {} is not a drift or ramp",
            part_name(&c, s.part)
        );
    }
}

#[test]
fn supports_are_spaced_and_not_at_the_ends() {
    let c = cfg();
    let kit = dress(&c, SEED);
    for t in 0..c.tunnels.len() {
        let (a, b) = tunnel_ends(&c, t);
        let len = (b - a).length();
        let part = c.nodes.len() + t;
        let mut at: Vec<f32> = kit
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
    let kit = dress(&c, SEED);
    let old = of(&kit, "mine_support_old");
    assert!(!old.is_empty(), "some old supports exist");
    let deep = old.iter().filter(|p| {
        let t = p.part - c.nodes.len();
        let (a, b) = tunnel_ends(&c, t);
        (a.y + b.y) * 0.5 < c.dress.old_below_m
    });
    assert!(deep.count() > 0, "level 3 (below oldBelowM) has old supports");
}

#[test]
fn rails_run_along_every_drift() {
    let c = cfg();
    let kit = dress(&c, SEED);
    let drift_len: f32 = (0..c.tunnels.len())
        .filter(|&t| c.tunnels[t].style == TunnelStyle::Drift)
        .map(|t| {
            let (a, b) = tunnel_ends(&c, t);
            (b - a).length()
        })
        .sum();
    let rails = of(&kit, "mine_rail").len() as f32;
    assert!(rails * c.dress.rail_piece_m >= drift_len * 0.9, "rails cover the drifts: {rails} pieces");
}

#[test]
fn carts_stand_on_rails_in_drifts() {
    let c = cfg();
    let kit = dress(&c, SEED);
    let carts: Vec<&MineProp> = kit.iter().filter(|p| p.model.starts_with("mine_cart")).collect();
    assert!(!carts.is_empty(), "carts exist");
    for k in carts {
        assert_eq!(c.tunnels[k.part - c.nodes.len()].style, TunnelStyle::Drift, "carts are on drift rails");
    }
}

#[test]
fn lamps_are_one_per_light_point_and_cables_join_them() {
    let c = cfg();
    let kit = dress(&c, SEED);
    assert_eq!(of(&kit, "mine_lamp").len(), local_lamps(&c).len(), "one lamp per light point");
    assert!(!of(&kit, "mine_cable").is_empty(), "cables exist");
}

#[test]
fn every_floor_piece_stands_on_carved_floor() {
    let c = cfg();
    let floor = Floor::new(&c, SEED);
    let kit = dress(&c, SEED);
    let standing = ["mine_support", "mine_support_old", "mine_rail", "mine_cart", "mine_cart_ore", "mine_crate", "mine_barrel"];
    let mut checked = 0;
    for p in kit.iter().filter(|p| standing.contains(&p.model.as_str())) {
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
    let kit = dress(&c, SEED);
    let clear = c.dress.clear_path_m * 0.5;
    let clutter = ["mine_crate", "mine_crates_stack", "mine_barrel", "mine_toolrack", "mine_table", "mine_rubble", "mine_drill"];
    for p in kit.iter().filter(|p| clutter.contains(&p.model.as_str())) {
        let xz = Vec2::new(p.local.x, p.local.z);
        for t in 0..c.tunnels.len() {
            let (a, b) = tunnel_ends(&c, t);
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
    let kit = dress(&c, SEED);
    let ladders = of(&kit, "mine_ladder");
    assert_eq!(ladders.len(), c.dress.ladder_nodes.len(), "one ladder per listed node");
    for name in &c.dress.ladder_nodes {
        assert!(ladders.iter().any(|l| part_name(&c, l.part) == *name), "a ladder in {name}");
    }
}

#[test]
fn clutter_never_exceeds_its_count() {
    let c = cfg();
    let kit = dress(&c, SEED);
    for rule in &c.dress.clutter {
        let placed = kit
            .iter()
            .filter(|p| p.model == rule.model && part_name(&c, p.part) == rule.node)
            .count();
        assert!(placed <= rule.count, "{} in {}: {placed} of {}", rule.model, rule.node, rule.count);
    }
}

#[test]
fn drills_stand_next_to_the_ore_rooms() {
    let c = cfg();
    let kit = dress(&c, SEED);
    let drills = of(&kit, "mine_drill");
    assert!(!drills.is_empty(), "drills exist");
    for d in drills {
        let node = &c.nodes[d.part];
        let centre = Vec2::new(node.pos[0], node.pos[2]);
        let at = Vec2::new(d.local.x, d.local.z);
        assert!((at - centre).length() <= node.size[0].max(node.size[2]) * 1.2 + 0.1, "drill near its room");
    }
}
