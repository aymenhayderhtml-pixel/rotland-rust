//! Horse breeds (draft, courser, mustang). Wild horses get one breed from their spawn seed.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The three breeds. The order of `Breed::ALL` matches `data/horse_gear.json` `order`.
/// Saved in the horse record; a horse without one (an old save) is a mustang.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Breed {
    Draft,
    Courser,
    #[default]
    Mustang,
}

impl Breed {
    /// All breeds in the canonical order.
    pub const ALL: [Breed; 3] = [Breed::Draft, Breed::Courser, Breed::Mustang];

    /// The key used in `data/horse_gear.json`.
    pub fn key(self) -> &'static str {
        match self {
            Breed::Draft => "draft",
            Breed::Courser => "courser",
            Breed::Mustang => "mustang",
        }
    }

    /// Picks a breed for a wild horse from its spawn seed (same seed, same breed).
    pub fn for_seed(seed: u64) -> Breed {
        Self::ALL[(seed % Self::ALL.len() as u64) as usize]
    }
}

/// Multipliers for one breed.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreedStats {
    pub label: String,
    pub speed_mul: f32,
    pub carry_mul: f32,
    pub max_health_mul: f32,
}

/// All horse gear numbers (`data/horse_gear.json`), except the barding and swing blocks
/// which have their own configs.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HorseGearConfig {
    pub order: Vec<String>,
    pub breeds: BTreeMap<String, BreedStats>,
}

impl HorseGearConfig {
    /// Parses the JSON text of `data/horse_gear.json` and checks that every breed is there.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        for breed in Breed::ALL {
            if !cfg.breeds.contains_key(breed.key()) {
                return Err(format!("horse_gear.json: missing breed '{}'", breed.key()));
            }
        }
        Ok(cfg)
    }

    /// Loads `data/horse_gear.json` via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse_gear.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// The stats of one breed. Falls back to neutral numbers if a key is missing.
    pub fn stats(&self, breed: Breed) -> BreedStats {
        self.breeds.get(breed.key()).cloned().unwrap_or(BreedStats {
            label: breed.key().into(),
            speed_mul: 1.0,
            carry_mul: 1.0,
            max_health_mul: 1.0,
        })
    }

    /// Ride speed multiplier of a breed (no clone: it runs every frame).
    pub fn speed_mul(&self, breed: Breed) -> f32 {
        self.breeds.get(breed.key()).map_or(1.0, |s| s.speed_mul)
    }

    /// Saddlebag weight multiplier of a breed.
    pub fn carry_mul(&self, breed: Breed) -> f32 {
        self.breeds.get(breed.key()).map_or(1.0, |s| s.carry_mul)
    }
}

impl Default for HorseGearConfig {
    fn default() -> Self {
        let stats = |label: &str, speed_mul: f32, carry_mul: f32, max_health_mul: f32| BreedStats {
            label: label.to_string(),
            speed_mul,
            carry_mul,
            max_health_mul,
        };
        Self {
            order: Breed::ALL.iter().map(|b| b.key().to_string()).collect(),
            breeds: BTreeMap::from([
                // data: horse_gear.json breeds.draft
                ("draft".to_string(), stats("Draft horse", 0.8, 1.5, 1.25)),
                // data: horse_gear.json breeds.courser
                ("courser".to_string(), stats("Courser", 1.2, 0.8, 0.9)),
                // data: horse_gear.json breeds.mustang
                ("mustang".to_string(), stats("Mustang", 1.0, 1.0, 1.0)),
            ]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"{
        "order": ["draft", "courser", "mustang"],
        "breeds": {
            "draft": {"label": "Draft", "speedMul": 0.8, "carryMul": 1.5, "maxHealthMul": 1.25},
            "courser": {"label": "Courser", "speedMul": 1.2, "carryMul": 0.8, "maxHealthMul": 0.9},
            "mustang": {"label": "Mustang", "speedMul": 1.0, "carryMul": 1.0, "maxHealthMul": 1.0}
        }
    }"#;

    #[test]
    fn breed_for_seed_is_stable_and_covers_all_three() {
        assert_eq!(Breed::for_seed(0), Breed::Draft);
        assert_eq!(Breed::for_seed(1), Breed::Courser);
        assert_eq!(Breed::for_seed(5), Breed::Mustang);
        assert_eq!(Breed::for_seed(9), Breed::for_seed(9));
    }

    #[test]
    fn breed_config_reads_draft_carry_and_courser_speed() {
        let cfg = HorseGearConfig::from_json(TEXT).expect("parses");
        assert!(cfg.stats(Breed::Draft).carry_mul > 1.0);
        assert!(cfg.stats(Breed::Courser).speed_mul > 1.0);
        assert_eq!(cfg.stats(Breed::Mustang).speed_mul, 1.0);
    }

    #[test]
    fn breed_survives_save_text_and_the_default_is_mustang() {
        let text = serde_json::to_string(&Breed::Courser).expect("breed to json");
        assert_eq!(serde_json::from_str::<Breed>(&text).expect("breed from json"), Breed::Courser);
        assert_eq!(Breed::default(), Breed::Mustang);
    }

    #[test]
    fn breed_config_rejects_missing_breed() {
        let text = r#"{"order": [], "breeds": {"draft": {"label": "d", "speedMul": 1.0, "carryMul": 1.0, "maxHealthMul": 1.0}}}"#;
        assert!(HorseGearConfig::from_json(text).is_err());
    }
}
