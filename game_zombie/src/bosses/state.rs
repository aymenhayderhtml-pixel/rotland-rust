//! Boss health, phase switching, damage rules and ability timing (V10 Z4). Pure logic: the
//! rotland side turns the returned actions into real zombies, damage and heals.

use super::config::{BossArmor, BossDef, BossPhase};

/// Hit multiplier for one hit. Armor-piercing rounds use `ap_mult` from any side; otherwise a hit
/// from behind uses `back_mult`, and a hit from the front uses `plain_front_mult`.
pub fn hit_multiplier(armor: &BossArmor, from_back: bool, ap: bool) -> f32 {
    if ap {
        armor.ap_mult
    } else if from_back {
        armor.back_mult
    } else {
        armor.plain_front_mult
    }
}

/// The phase index for a health fraction: the last phase whose `below_frac` is at least `frac`.
pub fn phase_index_for(def: &BossDef, frac: f32) -> usize {
    let mut idx = 0;
    for (i, p) in def.phases.iter().enumerate() {
        if frac <= p.below_frac {
            idx = i;
        }
    }
    idx
}

/// What one hit did to the boss.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitOutcome {
    /// Health taken after the armor multiplier.
    pub dealt: f32,
    /// True only on the hit that kills the boss.
    pub killed: bool,
}

/// One thing a boss wants done this tick. The caller applies it to the world.
#[derive(Clone, Debug, PartialEq)]
pub enum BossAction {
    /// Run at the player and hit them for `damage` on arrival.
    Charge { speed: f32, damage: f32 },
    /// Slam the ground: `damage` to anyone within `radius` metres.
    Stomp { radius: f32, damage: f32 },
    /// Scream: `count` zombies of the local kind come to it within `radius` metres.
    CallZombies { count: u32, radius: f32 },
    /// Heal zombies within `radius` metres by `amount` health (this tick's share).
    Heal { radius: f32, amount: f32 },
    /// Go under the ground for `seconds`, then come up again.
    Burrow { seconds: f32 },
}

/// Live state of one boss.
#[derive(Clone, Debug, PartialEq)]
pub struct BossState {
    pub id: String,
    health: f32,
    max: f32,
    phase: usize,
    charge_cd: f32,
    scream_cd: f32,
    dead: bool,
}

impl BossState {
    /// A fresh boss at full health, phase 0, no cooldowns.
    pub fn new(def: &BossDef) -> Self {
        Self {
            id: def.id.clone(),
            health: def.max_health,
            max: def.max_health,
            phase: 0,
            charge_cd: 0.0,
            scream_cd: 0.0,
            dead: false,
        }
    }

    pub fn health(&self) -> f32 {
        self.health
    }

    /// Health as `0..=1`.
    pub fn health_frac(&self) -> f32 {
        if self.max <= 0.0 { 0.0 } else { (self.health / self.max).clamp(0.0, 1.0) }
    }

    pub fn is_dead(&self) -> bool {
        self.dead
    }

    pub fn phase_index(&self) -> usize {
        self.phase
    }

    /// The active phase (index is kept inside the list by `apply_hit`).
    pub fn phase<'a>(&self, def: &'a BossDef) -> &'a BossPhase {
        &def.phases[self.phase.min(def.phases.len() - 1)]
    }

    /// Takes one hit. Phases only move forward. A dead boss takes nothing.
    pub fn apply_hit(&mut self, def: &BossDef, amount: f32, from_back: bool, ap: bool) -> HitOutcome {
        if self.dead || amount <= 0.0 {
            return HitOutcome { dealt: 0.0, killed: false };
        }
        let dealt = amount * hit_multiplier(&def.armor, from_back, ap);
        self.health = (self.health - dealt).max(0.0);
        self.phase = self.phase.max(phase_index_for(def, self.health_frac()));
        let killed = self.health <= 0.0;
        if killed {
            self.dead = true;
        }
        HitOutcome { dealt, killed }
    }

    /// Mirrors the boss zombie's health (armor is already applied to it by the zombie hit). Moves
    /// the phase forward and marks the boss dead at 0. A dead boss keeps its state.
    pub fn sync_health(&mut self, def: &BossDef, health: f32) {
        if self.dead {
            return;
        }
        self.health = health.clamp(0.0, self.max);
        self.phase = self.phase.max(phase_index_for(def, self.health_frac()));
        if self.health <= 0.0 {
            self.dead = true;
        }
    }

    /// Restores a saved health value (clamped to `0..=max`) and the phase that fits it. A boss saved
    /// at 0 health stays dead.
    pub fn restore_health(&mut self, def: &BossDef, health: f32) {
        self.max = def.max_health;
        self.health = health.clamp(0.0, def.max_health);
        self.phase = self.phase.max(phase_index_for(def, self.health_frac()));
        if self.health <= 0.0 {
            self.dead = true;
        }
    }

    /// Advances cooldowns and returns the actions this phase allows. `target_dist_m` is the
    /// player's distance from the boss (planar). Only one charge/stomp/burrow starts per tick.
    pub fn tick(&mut self, def: &BossDef, dt: f32, target_dist_m: f32) -> Vec<BossAction> {
        self.charge_cd = (self.charge_cd - dt).max(0.0);
        self.scream_cd = (self.scream_cd - dt).max(0.0);
        if self.dead {
            return Vec::new();
        }
        let phase = self.phase(def);
        let a = &def.ability;
        let mut out = Vec::new();
        for name in &phase.abilities {
            match name.as_str() {
                "charge" if self.charge_cd <= 0.0
                    && target_dist_m >= a.charge_min_m
                    && target_dist_m <= a.charge_max_m =>
                {
                    out.push(BossAction::Charge {
                        speed: a.charge_speed * phase.speed_mult,
                        damage: a.charge_damage * phase.damage_mult,
                    });
                    self.charge_cd = a.charge_cooldown_s;
                }
                "stomp" if self.charge_cd <= 0.0 && target_dist_m <= a.stomp_radius_m => {
                    out.push(BossAction::Stomp {
                        radius: a.stomp_radius_m,
                        damage: a.stomp_damage * phase.damage_mult,
                    });
                    self.charge_cd = a.charge_cooldown_s;
                }
                "burrow" if self.charge_cd <= 0.0 && target_dist_m > a.charge_max_m => {
                    out.push(BossAction::Burrow { seconds: a.burrow_seconds });
                    self.charge_cd = a.charge_cooldown_s;
                }
                "scream" if self.scream_cd <= 0.0 => {
                    out.push(BossAction::CallZombies {
                        count: a.scream_call_count,
                        radius: a.scream_radius_m,
                    });
                    self.scream_cd = a.scream_cooldown_s;
                }
                "heal" => out.push(BossAction::Heal {
                    radius: a.heal_radius_m,
                    amount: a.heal_per_s * dt,
                }),
                _ => {}
            }
        }
        out
    }
}
