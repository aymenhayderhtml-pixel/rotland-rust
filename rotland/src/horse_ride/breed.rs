//! Horse breeds in the game (V10 V7): the tamed horse's breed sets its ride speed and the weight
//! its saddlebags hold. Numbers come from `data/horse_gear.json`.

use std::sync::OnceLock;

use game_player::horse_gear::{Breed, HorseGearConfig};

use crate::horse_view::HorseSim;

/// The breed numbers, loaded once from `data/horse_gear.json`.
pub fn gear() -> &'static HorseGearConfig {
    static GEAR: OnceLock<HorseGearConfig> = OnceLock::new();
    GEAR.get_or_init(|| HorseGearConfig::from_repo().unwrap_or_default())
}

/// Ride speed multiplier of a breed.
pub fn speed_mul(breed: Breed) -> f32 {
    gear().speed_mul(breed)
}

/// Saddlebag weight multiplier of a breed.
pub fn carry_mul(breed: Breed) -> f32 {
    gear().carry_mul(breed)
}

/// Applies the tamed horse's breed carry to its saddlebags. Safe with no horse (mustang, 1x).
pub fn apply_carry(sim: &mut HorseSim) {
    let breed = sim.tamed.as_ref().map_or(Breed::default(), |t| t.breed());
    sim.apply_breed_carry(carry_mul(breed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_carries_more_and_courser_runs_faster() {
        assert!(carry_mul(Breed::Draft) > carry_mul(Breed::Courser));
        assert!(speed_mul(Breed::Courser) > speed_mul(Breed::Draft));
    }
}
