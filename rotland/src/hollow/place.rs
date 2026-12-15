//! Where the Hollow sits in the mine (V3 W6): the deepest hall or cavern, its door at the entry
//! tunnel, the heart in the middle and the dressing around it. Pure: mine data in, mine-local props out.

use glam::{Vec2, Vec3};
use world::mine::{MineConfig, MineProp, NodeKind};

use super::config::HollowModels;

/// The Hollow's props and its two spots, in mine-local metres (floor at y 0 at the mouth).
#[derive(Debug, Clone)]
pub struct HollowLayout {
    pub props: Vec<MineProp>,
    /// The sealed door: a stone on the floor at the entry, facing the approach.
    pub door: Vec3,
    /// The heart: on the floor of the hall.
    pub heart: Vec3,
}

/// A node's floor height (the node's position is its centre, its size the full extent).
fn floor_of(pos: [f32; 3], size: [f32; 3]) -> f32 {
    pos[1] - size[1]
}

/// Index of the hall or cavern with the lowest floor, or None when the mine has none.
pub fn deepest_hall(cfg: &MineConfig) -> Option<usize> {
    cfg.nodes
        .iter()
        .enumerate()
        .filter(|(_, n)| matches!(n.kind, NodeKind::Hall | NodeKind::Cavern))
        .min_by(|a, b| floor_of(a.1.pos, a.1.size).total_cmp(&floor_of(b.1.pos, b.1.size)))
        .map(|(i, _)| i)
}

/// A horizontal (x, z) pair as a mine-local point at height `y`.
fn at(v: Vec2, y: f32) -> Vec3 {
    Vec3::new(v.x, y, v.y)
}

/// The Hollow's layout in the deepest hall. None when the mine has no hall or no tunnel into it.
pub fn layout(cfg: &MineConfig, models: &HollowModels) -> Option<HollowLayout> {
    let hall_index = deepest_hall(cfg)?;
    let hall = &cfg.nodes[hall_index];
    let tunnel = cfg.tunnels.iter().find(|t| t.from == hall.id || t.to == hall.id)?;
    let other_id = if tunnel.from == hall.id { &tunnel.to } else { &tunnel.from };
    let other = cfg.nodes.iter().find(|n| &n.id == other_id)?;
    // The entry faces the tunnel's room: `toward` is the unit step from the hall to it.
    let (dx, dz) = (other.pos[0] - hall.pos[0], other.pos[2] - hall.pos[2]);
    let len = (dx * dx + dz * dz).sqrt().max(1e-3);
    let toward = Vec2::new(dx / len, dz / len);
    let side = Vec2::new(-toward.y, toward.x);
    let half = if toward.x.abs() > toward.y.abs() { hall.size[0] } else { hall.size[2] } * 0.5;
    let base = Vec3::new(hall.pos[0], floor_of(hall.pos, hall.size), hall.pos[2]);
    let door = base + at(toward * (half - 0.5), 0.0);
    let heart = base;
    let prop = |model: &str, local: Vec3, front: Vec2| MineProp {
        model: model.to_string(),
        local,
        front,
        part: hall_index,
    };
    let mut props = vec![
        prop(&models.symbol_stone, door, toward),
        prop(&models.heart, heart, toward),
        prop(&models.lab_desk, base + at(-toward * 4.0, 0.0), toward),
    ];
    for (i, model) in models.growth.iter().enumerate() {
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let spot = side * (sign * 3.0) - toward * (i as f32 * 1.5);
        props.push(prop(model, base + at(spot, 0.0), toward));
    }
    Some(HollowLayout { props, door, heart })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hollow::config::HollowConfig;

    #[test]
    fn deepest_is_the_lowest_hall_or_cavern() {
        let cfg = MineConfig::load().expect("data/mine.json");
        let i = deepest_hall(&cfg).expect("a hall");
        let lowest = cfg
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Hall | NodeKind::Cavern))
            .map(|n| floor_of(n.pos, n.size))
            .fold(f32::MAX, f32::min);
        assert_eq!(floor_of(cfg.nodes[i].pos, cfg.nodes[i].size), lowest);
    }

    #[test]
    fn layout_has_door_heart_and_dressing() {
        let cfg = MineConfig::load().expect("data/mine.json");
        let hollow = HollowConfig::from_repo().expect("data/hollow.json");
        let l = layout(&cfg, &hollow.models).expect("layout");
        assert_eq!(l.props[0].model, hollow.models.symbol_stone);
        assert_eq!(l.props[1].model, hollow.models.heart);
        assert_eq!(l.props.len(), 3 + hollow.models.growth.len());
    }
}
