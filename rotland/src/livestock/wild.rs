//! Wild chickens, goats and rabbits roaming near the farms (V10 Q-B). The rules are in
//! `game::livestock` (`wander_target`, `step_toward`); this file only places and moves them.

use game::livestock::{LivestockConfig, LivestockRng, step_toward, wander_target};
use glam::Vec2;

/// One wild animal on the ground (x, z in metres).
#[derive(Clone, Debug)]
pub struct WildAnimal {
    pub species: String,
    /// Centre of its roaming circle.
    pub home: Vec2,
    pub pos: Vec2,
    pub target: Vec2,
    /// True once lured with food: it walks after the player until put in a pen.
    pub following: bool,
    /// Seconds since spawn; drives the hop bob.
    pub clock: f32,
    /// Facing, in the game's yaw convention (forward = -sin yaw, -cos yaw).
    pub yaw: f32,
}

/// Spawns the configured wild animals, each around a random centre.
pub fn spawn_wild(cfg: &LivestockConfig, centres: &[Vec2], rng: &mut LivestockRng) -> Vec<WildAnimal> {
    let mut out = Vec::new();
    if centres.is_empty() {
        return out;
    }
    for spawn in &cfg.wild.spawns {
        for i in 0..spawn.count {
            let centre = centres[(rng.next_u64() as usize) % centres.len()];
            let home = wander_target(centre, cfg.wild.wander_radius_m, rng.next_unit(), rng.next_unit());
            out.push(WildAnimal {
                species: spawn.species.clone(),
                home,
                pos: home,
                target: home,
                following: false,
                clock: i as f32 * 0.37,
                yaw: 0.0,
            });
        }
    }
    out
}

/// Yaw that faces a flat direction, with the game's rule: forward is (-sin yaw, -cos yaw).
fn yaw_toward(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    (-d.x).atan2(-d.y)
}

/// Moves every wild animal by `dt`: wander between spots, or follow the player when lured.
pub fn step_wild(animals: &mut [WildAnimal], cfg: &LivestockConfig, dt: f32, player: Vec2, rng: &mut LivestockRng) {
    let wild = &cfg.wild;
    for a in animals.iter_mut() {
        a.clock += dt;
        let before = a.pos;
        if a.following && a.pos.distance(player) > 1.5 {
            a.pos = step_toward(a.pos, player, wild.wander_speed_mps * 1.5, dt);
        } else if !a.following {
            if a.pos.distance(a.target) < 0.05 {
                a.target = wander_target(a.home, wild.wander_radius_m, rng.next_unit(), rng.next_unit());
            }
            a.pos = step_toward(a.pos, a.target, wild.wander_speed_mps, dt);
        }
        if a.pos != before {
            a.yaw = yaw_toward(before, a.pos);
        }
    }
}
