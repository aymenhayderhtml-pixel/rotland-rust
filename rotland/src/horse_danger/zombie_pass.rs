//! R53-06: zombies go for the owned horse when it is outside camp, and hurt it while in reach.
//! `decide` and `apply` are pure (tested); `run` loops over the live zombies once per frame.

use std::sync::OnceLock;

use game::horse_target::{TargetConfig, ZombieTarget, horse_hit_per_second, in_hit_reach, pick_target};
use game::horses::danger::{DangerConfig, HorseEvent, HorseHealth};
use game_player::horse_gear::BardingConfig;
use glam::Vec3;

use crate::horse_view::HorseSim;
use crate::zombies::Zombies;

/// The zombie facts the pass reads (copied out of `Zombie`, so the rule can be tested alone).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZombieRead {
    pub xz: [f32; 2],
    pub dead: bool,
    pub attack_damage: f32,
    pub attack_cooldown: f32,
}

/// What one zombie does about the horse this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decision {
    pub target: ZombieTarget,
    /// Damage to the horse from this zombie this frame (already times dt).
    pub damage: f32,
    /// True when this zombie is within `fleeClearM` of the horse.
    pub near_horse: bool,
}

/// Sum of all zombie decisions for one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tally {
    pub damage: f32,
    /// True when no living zombie is within `fleeClearM` of the horse.
    pub clear: bool,
}

impl Default for Tally {
    fn default() -> Self {
        Self { damage: 0.0, clear: true }
    }
}

impl Tally {
    pub fn add(&mut self, d: Decision) {
        self.damage += d.damage;
        self.clear &= !d.near_horse;
    }
}

/// Inputs that are the same for every zombie this frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub horse_xz: [f32; 2],
    pub player_xz: [f32; 2],
    pub horse_in_camp: bool,
    /// False when there is no owned horse or it is dead. Nothing targets or hurts it then.
    pub horse_active: bool,
    pub dt: f32,
}

fn planar_dist_sq(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dz = a[1] - b[1];
    dx * dx + dz * dz
}

/// One zombie's decision. The horse is ignored (target Player, no damage) when it is not active.
pub fn decide(z: &ZombieRead, f: &Frame, danger: &DangerConfig, cfg: &TargetConfig) -> Decision {
    if z.dead || !f.horse_active {
        return Decision { target: ZombieTarget::Player, damage: 0.0, near_horse: false };
    }
    let clear = danger.flee_clear_m;
    let near_horse = planar_dist_sq(z.xz, f.horse_xz) <= clear * clear;
    let target = pick_target(z.xz, f.horse_xz, f.player_xz, f.horse_in_camp, cfg);
    let damage = if target == ZombieTarget::Horse && in_hit_reach(z.xz, f.horse_xz, cfg) {
        horse_hit_per_second(z.attack_damage, z.attack_cooldown, cfg.min_attack_cooldown_sec) * f.dt
    } else {
        0.0
    };
    Decision { target, damage, near_horse }
}

/// Applies the frame's total damage once (no call when it is 0). Returns the events to queue.
pub fn apply(danger: &mut HorseHealth, dcfg: &DangerConfig, tally: &Tally, ridden: bool) -> Vec<HorseEvent> {
    if tally.damage > 0.0 {
        danger.take_hit(tally.damage, ridden, dcfg)
    } else {
        Vec::new()
    }
}

fn target_cfg() -> &'static TargetConfig {
    static CFG: OnceLock<TargetConfig> = OnceLock::new();
    CFG.get_or_init(|| TargetConfig::from_repo().unwrap_or_default())
}

/// The barding numbers, loaded once from `data/horse_gear.json`.
fn barding_cfg() -> &'static BardingConfig {
    static CFG: OnceLock<BardingConfig> = OnceLock::new();
    CFG.get_or_init(|| {
        BardingConfig::from_repo().unwrap_or(BardingConfig {
            item: "horse_barding".to_string(),
            label: "Horse barding".to_string(),
            // data: horse_gear.json barding
            damage_taken_mul: 0.6,
            craft_cost_items: Vec::new(),
        })
    })
}

/// Runs the pass for this frame: sets every zombie's lure (or clears it), sums the hits, and
/// applies them to the owned horse. Does nothing to the horse when it is not owned or is dead.
pub fn run(
    sim: &mut HorseSim,
    zombies: &mut Zombies,
    player_xz: [f32; 2],
    horse_in_camp: bool,
    ridden: bool,
    dt: f32,
) {
    let horse_pos = sim.tamed.as_ref().map(|t| t.position);
    let horse_active = horse_pos.is_some() && !sim.danger.is_dead();
    let pos: Vec3 = horse_pos.unwrap_or(Vec3::ZERO);
    let frame = Frame {
        horse_xz: [pos.x, pos.z],
        player_xz,
        horse_in_camp,
        horse_active,
        dt,
    };
    let cfg = target_cfg();
    let mut tally = Tally::default();
    for z in zombies.list.iter_mut() {
        let read = ZombieRead {
            xz: [z.position.x, z.position.z],
            dead: z.health.is_dead(),
            attack_damage: z.def.attack_damage,
            attack_cooldown: z.def.attack_cooldown,
        };
        let d = decide(&read, &frame, &sim.danger_cfg, cfg);
        match d.target {
            ZombieTarget::Horse => {
                if z.brain.lure().is_none() {
                    z.brain.alert_chase(pos);
                }
                z.brain.set_lure(Some(pos));
            }
            ZombieTarget::Player => z.brain.set_lure(None),
        }
        tally.add(d);
    }
    sim.zombie_clear = tally.clear;
    // V10 V7: barding cuts the damage the horse takes
    if sim.care.barded {
        tally.damage *= barding_cfg().damage_taken_mul;
    }
    let events = apply(&mut sim.danger, &sim.danger_cfg, &tally, ridden);
    sim.danger_events.extend(events);
}

#[cfg(test)]
#[path = "zombie_pass_tests.rs"]
mod tests;
