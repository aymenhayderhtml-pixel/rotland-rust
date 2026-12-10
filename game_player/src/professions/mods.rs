//! The picked traits as the game reads them (V10 PF). Built from the saved setup
//! and `data/traits.json`, so it is right at world start and after a load alike.
//! Multipliers come back as a factor to multiply by; bonuses come back as an amount to add.

use super::config::{TraitEffects, TraitsData};
use super::setup::NewGameSetup;

/// All the picked traits' effects together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TraitMods {
    effects: TraitEffects,
}

impl TraitMods {
    /// The mods of a saved setup (no setup means no traits).
    pub fn from_setup(setup: Option<&NewGameSetup>, traits: &TraitsData) -> Self {
        let Some(setup) = setup else {
            return Self::default();
        };
        let list: Vec<TraitEffects> = setup
            .traits
            .iter()
            .filter_map(|id| traits.trait_by_id(id))
            .map(|t| t.effects.clone())
            .collect();
        Self { effects: TraitEffects::combined(&list) }
    }

    /// Walk and run speed factor.
    pub fn move_speed_mul(&self) -> f32 {
        self.effects.move_speed_mul
    }

    /// Skill XP factor.
    pub fn xp_mul(&self) -> f32 {
        self.effects.xp_mul
    }

    /// Maximum health factor.
    pub fn max_health_mul(&self) -> f32 {
        self.effects.max_health_mul
    }

    /// Loot found factor.
    pub fn loot_mul(&self) -> f32 {
        self.effects.loot_mul
    }

    /// Stamina regen factor.
    pub fn stamina_mul(&self) -> f32 {
        self.effects.stamina_mul
    }

    /// Noise factor (how far zombies notice the player).
    pub fn noise_mul(&self) -> f32 {
        self.effects.noise_mul
    }

    /// Extra sight in the dark, 0..1 (adds up).
    pub fn night_sight(&self) -> f32 {
        self.effects.night_sight
    }

    /// Extra carry weight in kg (adds up).
    pub fn carry_bonus_kg(&self) -> f32 {
        self.effects.carry_bonus_kg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRAITS: &str = r#"{ "traits": [
        { "id": "smoker", "name": "Smoker", "cost": -1, "effects": { "xpMul": 0.5, "staminaMul": 0.9 } },
        { "id": "clumsy", "name": "Clumsy", "cost": -1, "effects": { "moveSpeedMul": 0.95, "noiseMul": 1.25 } },
        { "id": "strong", "name": "Strong", "cost": 2, "effects": { "carryBonusKg": 5, "maxHealthMul": 1.15 } },
        { "id": "frail", "name": "Frail", "cost": -2, "effects": { "carryBonusKg": -3 } }
    ] }"#;

    fn setup(picked: &[&str]) -> NewGameSetup {
        NewGameSetup {
            traits: picked.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn no_setup_means_neutral_mods() {
        let traits = TraitsData::from_json(TRAITS).unwrap();
        assert_eq!(TraitMods::from_setup(None, &traits), TraitMods::default());
        assert_eq!(TraitMods::default().carry_bonus_kg(), 0.0);
        assert_eq!(TraitMods::default().noise_mul(), 1.0);
    }

    #[test]
    fn multipliers_multiply_and_bonuses_add() {
        let traits = TraitsData::from_json(TRAITS).unwrap();
        let s = setup(&["strong", "frail", "clumsy", "smoker"]);
        let m = TraitMods::from_setup(Some(&s), &traits);
        assert!((m.carry_bonus_kg() - 2.0).abs() < 1e-6);
        assert!((m.max_health_mul() - 1.15).abs() < 1e-6);
        assert!((m.move_speed_mul() - 0.95).abs() < 1e-6);
        assert!((m.noise_mul() - 1.25).abs() < 1e-6);
        assert!((m.stamina_mul() - 0.9).abs() < 1e-6);
        assert!((m.xp_mul() - 0.5).abs() < 1e-6);
        assert_eq!(m.loot_mul(), 1.0);
    }

    #[test]
    fn unknown_trait_ids_are_skipped() {
        let traits = TraitsData::from_json(TRAITS).unwrap();
        let m = TraitMods::from_setup(Some(&setup(&["nope"])), &traits);
        assert_eq!(m, TraitMods::default());
    }
}
