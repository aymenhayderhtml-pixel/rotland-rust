//! Damage states of a base part (R84): what the player sees on a door, window or barricade.

use super::config::BreachConfig;

/// How damaged a part looks. `Broken` parts are removed from the base, so it is only a limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamageState {
    Intact,
    Cracked,
    Bent,
    Broken,
}

/// Damage state for `hp` out of `max` health, using the cut-offs in `breaching.json`.
pub fn damage_state(hp: f32, max: f32, cfg: &BreachConfig) -> DamageState {
    if hp <= 0.0 || max <= 0.0 {
        return DamageState::Broken;
    }
    let fraction = hp / max;
    if fraction < cfg.bent_below {
        DamageState::Bent
    } else if fraction < cfg.cracked_below {
        DamageState::Cracked
    } else {
        DamageState::Intact
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_follow_the_cut_offs() {
        let cfg = BreachConfig { cracked_below: 0.66, bent_below: 0.33, ..Default::default() };
        assert_eq!(damage_state(100.0, 100.0, &cfg), DamageState::Intact);
        assert_eq!(damage_state(50.0, 100.0, &cfg), DamageState::Cracked);
        assert_eq!(damage_state(20.0, 100.0, &cfg), DamageState::Bent);
        assert_eq!(damage_state(0.0, 100.0, &cfg), DamageState::Broken);
        assert_eq!(damage_state(10.0, 0.0, &cfg), DamageState::Broken);
    }
}
