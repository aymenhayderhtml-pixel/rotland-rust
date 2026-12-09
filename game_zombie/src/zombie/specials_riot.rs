//! Riot special zombie (V10 Z1): a torso armoured with a plate. Body shots barely get through,
//! head shots do full damage. Pure rule; the live hit code multiplies the damage with it.

use super::specials::RiotConfig;

/// Damage share of one hit on a riot zombie.
///
/// `headshot` is the hit's own head flag and `height_above_feet` the hit height (m). A head shot or
/// anything above the armour does `headDamageMult`; everything else hits the plate for
/// `bodyDamageMult`.
pub fn riot_hit_multiplier(cfg: &RiotConfig, headshot: bool, height_above_feet: f32) -> f32 {
    let over_armour = height_above_feet.is_finite() && height_above_feet > cfg.torso_top_m;
    if headshot || over_armour {
        cfg.head_damage_mult.max(0.0)
    } else {
        cfg.body_damage_mult.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zombie::specials::SpecialConfig;

    fn cfg() -> RiotConfig {
        SpecialConfig::from_repo()
            .expect("data/special_zombies.json loads")
            .riot
    }

    #[test]
    fn body_shots_are_quarter_damage_and_head_shots_normal() {
        let cfg = cfg();
        assert!((riot_hit_multiplier(&cfg, false, 1.2) - 0.25).abs() < 1e-5, "torso");
        assert!((riot_hit_multiplier(&cfg, false, 0.4) - 0.25).abs() < 1e-5, "legs count as body");
        assert!((riot_hit_multiplier(&cfg, true, 1.2) - 1.0).abs() < 1e-5, "head flag wins");
        assert!((riot_hit_multiplier(&cfg, false, 1.7) - 1.0).abs() < 1e-5, "above the plate");
    }

    #[test]
    fn unknown_hit_height_is_a_body_shot() {
        let cfg = cfg();
        assert!((riot_hit_multiplier(&cfg, false, f32::NAN) - 0.25).abs() < 1e-5);
    }
}
