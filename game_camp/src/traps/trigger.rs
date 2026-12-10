//! Trigger and wear rules: who a trap hits, how hard and how often.

use glam::Vec3;

use super::config::TrapConfigData;
use super::state::Traps;

/// One zombie (or other thing a trap may hit) near the player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrapTarget {
    pub id: u64,
    pub position: Vec3,
}

/// What one trap did this tick, for the game to apply to the world.
#[derive(Clone, Debug, PartialEq)]
pub enum TrapEvent {
    /// A zombie stepped on a damaging trap.
    Hit {
        trap: u64,
        zombie: u64,
        damage: f32,
        slow_seconds: f32,
    },
    /// The auto turret fired a round.
    Shot {
        trap: u64,
        zombie: u64,
        damage: f32,
        ammo_used: u32,
        power: f32,
    },
    /// The tripwire flare went off (noise) or is still burning (light).
    Flare {
        trap: u64,
        position: Vec3,
        noise_radius: f32,
        light_radius: f32,
    },
}

impl Traps {
    /// Steps every trap for `dt` seconds against the targets: damage and slow, turret shots,
    /// flare light and noise. Worn-out traps are dropped. Only `powered` turrets shoot.
    pub fn tick(
        &mut self,
        cfg: &TrapConfigData,
        dt: f32,
        targets: &[TrapTarget],
        powered: bool,
    ) -> Vec<TrapEvent> {
        let dt = dt.max(0.0);
        let mut events = Vec::new();
        for trap in &mut self.list {
            let Some(def) = cfg.kinds.get(&trap.kind) else {
                continue;
            };
            trap.cooldown = (trap.cooldown - dt).max(0.0);
            // A burning flare keeps lighting the area until it burns out.
            if trap.burning_s > 0.0 {
                trap.burning_s = (trap.burning_s - dt).max(0.0);
                events.push(TrapEvent::Flare {
                    trap: trap.id,
                    position: trap.position,
                    noise_radius: 0.0,
                    light_radius: def.light_radius_m,
                });
            }
            if trap.uses_left == 0 || trap.cooldown > 0.0 {
                continue;
            }
            // The auto turret: a long reach, but it needs grid power and loaded ammo.
            if def.range_m > 0.0 {
                if !powered || trap.ammo < def.ammo_per_shot {
                    continue;
                }
                let Some(target) = nearest(targets, trap.position, def.range_m) else {
                    continue;
                };
                trap.ammo -= def.ammo_per_shot;
                trap.uses_left -= 1;
                trap.cooldown = def.cooldown_s;
                events.push(TrapEvent::Shot {
                    trap: trap.id,
                    zombie: target.id,
                    damage: def.damage,
                    ammo_used: def.ammo_per_shot,
                    power: def.power_per_shot,
                });
                continue;
            }
            let Some(target) = nearest(targets, trap.position, def.radius_m) else {
                continue;
            };
            if def.damage > 0.0 || def.slow_seconds > 0.0 {
                trap.uses_left -= 1;
                trap.cooldown = def.cooldown_s;
                events.push(TrapEvent::Hit {
                    trap: trap.id,
                    zombie: target.id,
                    damage: def.damage,
                    slow_seconds: def.slow_seconds,
                });
            } else if def.noise_radius_m > 0.0 {
                // The tripwire flare: one loud pop, then it burns for light.
                trap.uses_left -= 1;
                trap.burning_s = def.light_seconds;
                events.push(TrapEvent::Flare {
                    trap: trap.id,
                    position: trap.position,
                    noise_radius: def.noise_radius_m,
                    light_radius: def.light_radius_m,
                });
            }
        }
        // Spent traps are gone; a burning flare stays until it burns out.
        self.list.retain(|t| t.uses_left > 0 || t.burning_s > 0.0);
        events
    }
}

/// The nearest target inside `radius` of `at`.
fn nearest(targets: &[TrapTarget], at: Vec3, radius: f32) -> Option<TrapTarget> {
    let mut best: Option<(TrapTarget, f32)> = None;
    for target in targets {
        let d = target.position.distance(at);
        if d <= radius && best.is_none_or(|(_, bd)| d < bd) {
            best = Some((*target, d));
        }
    }
    best.map(|(target, _)| target)
}
