//! Pair planning: which animal fights which zombie every check interval.

use std::collections::HashMap;

use glam::Vec3;

use crate::animals::AnimalMotion;

use super::config::AnimalFightsConfig;

/// One animal as the fight planner sees it.
#[derive(Clone, Copy, Debug)]
pub struct AnimalRow<'a> {
    pub id: u64,
    pub species: &'a str,
    pub position: Vec3,
    pub dead: bool,
}

/// One hit planned by the fight pass.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimalFightHit {
    pub animal_id: u64,
    pub zombie_id: u64,
    pub damage: f32,
    pub knockback: Vec3,
    pub hit_point: Vec3,
    /// True when the animal hit the zombie; false when the zombie hit the animal.
    pub by_predator: bool,
}

/// What the fight pass decided this tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimalFightFrame {
    pub hits: Vec<AnimalFightHit>,
    /// (animal id, threat position) for prey that should run from a zombie.
    pub flee: Vec<(u64, Vec3)>,
}

/// Runs the animal/zombie pair checks at most every `checkInterval` seconds.
#[derive(Clone, Debug)]
pub struct AnimalFights {
    config: AnimalFightsConfig,
    timer: f32,
}

impl AnimalFights {
    pub fn new(config: AnimalFightsConfig) -> Self {
        Self { config, timer: 0.0 }
    }

    pub fn from_repo() -> Result<Self, String> {
        Ok(Self::new(AnimalFightsConfig::from_repo()?))
    }

    pub fn config(&self) -> &AnimalFightsConfig {
        &self.config
    }

    /// True once per `checkInterval`: the caller then runs one pair check.
    pub(crate) fn ready(&mut self, dt: f32) -> bool {
        self.timer -= dt;
        if self.timer > 0.0 {
            return false;
        }
        self.timer = self.config.check_interval;
        true
    }

    /// Plans the fights for one tick: predators bite zombies, zombies bite animals, prey flees.
    pub(crate) fn plan(
        &self,
        player: Vec3,
        animals: &[AnimalRow<'_>],
        zombies: &[(u64, Vec3, bool)],
    ) -> AnimalFightFrame {
        let cfg = &self.config;
        let mut frame = AnimalFightFrame::default();
        let near_player =
            |p: Vec3| AnimalMotion::flat(p - player).length() <= cfg.near_player_radius;
        let zombies: Vec<(u64, Vec3)> = zombies
            .iter()
            .filter(|z| !z.2 && near_player(z.1))
            .map(|(id, p, _)| (*id, *p))
            .collect();
        let animals: Vec<AnimalRow<'_>> = animals
            .iter()
            .filter(|a| !a.dead && near_player(a.position))
            .copied()
            .collect();
        if zombies.is_empty() || animals.is_empty() {
            return frame;
        }

        // 1. Predators bite the nearest zombie in reach.
        for a in &animals {
            let Some(pred) = cfg.predators.get(a.species) else {
                continue;
            };
            if let Some((z_id, z_pos)) = nearest(a.position, &zombies, pred.range) {
                frame.hits.push(AnimalFightHit {
                    animal_id: a.id,
                    zombie_id: z_id,
                    damage: pred.damage,
                    knockback: shove(a.position, z_pos, pred.knockback),
                    hit_point: z_pos + Vec3::Y,
                    by_predator: true,
                });
            }
        }

        // 2. Zombies bite the nearest animal in reach, capped per animal.
        let mut bites: HashMap<u64, usize> = HashMap::new();
        for &(z_id, z_pos) in &zombies {
            let Some(a) = animals
                .iter()
                .filter(|a| {
                    flat_dist(a.position, z_pos) <= cfg.zombie_attack_range
                        && bites.get(&a.id).copied().unwrap_or(0) < cfg.max_zombie_hits_per_animal
                })
                .min_by(|a, b| {
                    flat_dist(a.position, z_pos).total_cmp(&flat_dist(b.position, z_pos))
                })
            else {
                continue;
            };
            *bites.entry(a.id).or_insert(0) += 1;
            frame.hits.push(AnimalFightHit {
                animal_id: a.id,
                zombie_id: z_id,
                damage: cfg.zombie_damage,
                knockback: shove(z_pos, a.position, cfg.zombie_knockback),
                hit_point: a.position + Vec3::Y,
                by_predator: false,
            });
        }

        // 3. Prey runs from the nearest zombie in the flee radius.
        for a in &animals {
            if !cfg.prey.iter().any(|s| s == a.species) {
                continue;
            }
            if let Some((_, z_pos)) = nearest(a.position, &zombies, cfg.flee_radius) {
                frame.flee.push((a.id, z_pos));
            }
        }

        frame
    }
}

/// Nearest position within `range` (flat distance).
fn nearest(pos: Vec3, points: &[(u64, Vec3)], range: f32) -> Option<(u64, Vec3)> {
    points
        .iter()
        .map(|(id, p)| (flat_dist(*p, pos), *id, *p))
        .filter(|(d, _, _)| *d <= range)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, id, p)| (id, p))
}

fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    AnimalMotion::flat(a - b).length()
}

/// Unit shove direction from `from` to `to`, scaled by `strength`.
fn shove(from: Vec3, to: Vec3, strength: f32) -> Vec3 {
    let dir = AnimalMotion::flat(to - from);
    let dir = if dir.length_squared() > 0.0001 {
        dir.normalize()
    } else {
        Vec3::NEG_Z
    };
    dir * strength
}
