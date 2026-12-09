//! Melee depth: where a swing lands on a body, and how a held attack charges up.
//!
//! Pure math only. `game_world::melee` asks this module for the zone of a hit point
//! (head crit, leg cripple) and for the multipliers of a charged heavy swing.

mod config;

pub use config::{ChargeConfig, MeleeDepthConfig};

/// Where a melee hit landed on a body, by height above the feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HitZone {
    Head,
    Torso,
    Legs,
}

/// Multipliers for one swing, from how long attack was held. All 1.0 for a normal swing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChargeScale {
    pub damage: f32,
    pub stagger: f32,
    pub knockback: f32,
    pub stamina: f32,
    pub windup: f32,
}

impl Default for ChargeScale {
    fn default() -> Self {
        Self { damage: 1.0, stagger: 1.0, knockback: 1.0, stamina: 1.0, windup: 1.0 }
    }
}

/// The shared tuning (`data/melee_depth.json`).
pub fn config() -> &'static MeleeDepthConfig {
    MeleeDepthConfig::shared()
}

/// The zone of a hit `height_m` above the target's feet.
pub fn zone_for(height_m: f32, cfg: &MeleeDepthConfig) -> HitZone {
    if height_m >= cfg.head_height_m {
        HitZone::Head
    } else if height_m <= cfg.hip_height_m {
        HitZone::Legs
    } else {
        HitZone::Torso
    }
}

/// Damage multiplier for a zone: head crits, legs do less, torso is normal.
pub fn zone_damage_mult(zone: HitZone, cfg: &MeleeDepthConfig) -> f32 {
    match zone {
        HitZone::Head => cfg.head_damage_mult,
        HitZone::Torso => 1.0,
        HitZone::Legs => cfg.leg_damage_mult,
    }
}

/// Stagger multiplier for a zone (a head hit rocks a zombie harder).
pub fn zone_stagger_mult(zone: HitZone, cfg: &MeleeDepthConfig) -> f32 {
    match zone {
        HitZone::Head => cfg.head_stagger_mult,
        HitZone::Torso | HitZone::Legs => 1.0,
    }
}

/// Clamps an aim point onto a target body: never below the feet, never above the head.
pub fn clamp_body_height(height_m: f32, cfg: &MeleeDepthConfig) -> f32 {
    height_m.clamp(0.05, cfg.body_height_m)
}

/// Charge multipliers for an attack held `held_seconds`. Flat 1.0 below `min_seconds`,
/// then a straight ramp to the maximum at `full_seconds`.
pub fn charge_scale(held_seconds: f32, cfg: &MeleeDepthConfig) -> ChargeScale {
    let charge = &cfg.charge;
    let span = charge.full_seconds - charge.min_seconds;
    if !held_seconds.is_finite() || held_seconds <= charge.min_seconds || span <= 0.0 {
        return ChargeScale::default();
    }
    let t = ((held_seconds - charge.min_seconds) / span).clamp(0.0, 1.0);
    let ramp = |max: f32| 1.0 + (max - 1.0) * t;
    ChargeScale {
        damage: ramp(charge.max_damage_mult),
        stagger: ramp(charge.max_stagger_mult),
        knockback: ramp(charge.max_knockback_mult),
        stamina: ramp(charge.max_stamina_mult),
        windup: ramp(charge.max_windup_mult),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> MeleeDepthConfig {
        MeleeDepthConfig::default()
    }

    #[test]
    fn zones_split_at_hip_and_head() {
        let c = cfg();
        assert_eq!(zone_for(0.1, &c), HitZone::Legs);
        assert_eq!(zone_for(c.hip_height_m, &c), HitZone::Legs);
        assert_eq!(zone_for(c.hip_height_m + 0.01, &c), HitZone::Torso);
        assert_eq!(zone_for(1.0, &c), HitZone::Torso);
        assert_eq!(zone_for(c.head_height_m, &c), HitZone::Head);
        assert_eq!(zone_for(2.0, &c), HitZone::Head);
    }

    #[test]
    fn head_crits_and_legs_do_less() {
        let c = cfg();
        assert!((zone_damage_mult(HitZone::Head, &c) - c.head_damage_mult).abs() < 1e-6);
        assert_eq!(zone_damage_mult(HitZone::Torso, &c), 1.0);
        assert!((zone_damage_mult(HitZone::Legs, &c) - c.leg_damage_mult).abs() < 1e-6);
        assert!(zone_damage_mult(HitZone::Head, &c) > 1.0);
        assert!(zone_damage_mult(HitZone::Legs, &c) < 1.0);
        assert!(zone_stagger_mult(HitZone::Head, &c) > 1.0);
        assert_eq!(zone_stagger_mult(HitZone::Torso, &c), 1.0);
    }

    #[test]
    fn aim_point_is_clamped_onto_the_body() {
        let c = cfg();
        assert_eq!(clamp_body_height(-3.0, &c), 0.05);
        assert_eq!(clamp_body_height(99.0, &c), c.body_height_m);
        assert_eq!(clamp_body_height(1.0, &c), 1.0);
    }

    #[test]
    fn charge_is_flat_below_min_then_ramps_to_max() {
        let c = cfg();
        let min = c.charge.min_seconds;
        let full = c.charge.full_seconds;

        assert_eq!(charge_scale(0.0, &c), ChargeScale::default());
        assert_eq!(charge_scale(min, &c), ChargeScale::default());

        let mid = charge_scale((min + full) * 0.5, &c);
        assert!(mid.damage > 1.0 && mid.damage < c.charge.max_damage_mult);
        assert!(mid.stamina > 1.0 && mid.stamina < c.charge.max_stamina_mult);

        let done = charge_scale(full, &c);
        assert!((done.damage - c.charge.max_damage_mult).abs() < 1e-5);
        assert!((done.stagger - c.charge.max_stagger_mult).abs() < 1e-5);
        assert!((done.knockback - c.charge.max_knockback_mult).abs() < 1e-5);
        assert!((done.stamina - c.charge.max_stamina_mult).abs() < 1e-5);
        assert!((done.windup - c.charge.max_windup_mult).abs() < 1e-5);

        // Past full it stays at the maximum, never above.
        let over = charge_scale(full * 10.0, &c);
        assert!((over.damage - c.charge.max_damage_mult).abs() < 1e-5);
    }

    #[test]
    fn charge_does_not_run_away_on_bad_input() {
        let c = cfg();
        assert_eq!(charge_scale(f32::NAN, &c), ChargeScale::default());
        assert_eq!(charge_scale(-1.0, &c), ChargeScale::default());
    }

    #[test]
    fn real_data_file_parses() {
        let raw = std::fs::read_to_string(paths::repo_path("data/melee_depth.json"))
            .expect("data/melee_depth.json must exist");
        let loaded = MeleeDepthConfig::from_json(&raw).expect("data/melee_depth.json must parse");
        assert_eq!(loaded.version, 1);
        assert!(loaded.head_damage_mult > 1.0);
        assert!(loaded.leg_damage_mult < 1.0);
        assert!(loaded.charge.max_damage_mult > 1.0);
    }
}
