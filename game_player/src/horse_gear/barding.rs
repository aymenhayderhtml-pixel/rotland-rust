//! Barding: horse armor that cuts the damage the horse takes.

use serde::Deserialize;

/// Barding numbers (`data/horse_gear.json` `barding`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BardingConfig {
    pub item: String,
    pub label: String,
    pub damage_taken_mul: f32,
    pub craft_cost_items: Vec<String>,
}

impl BardingConfig {
    /// Parses the `barding` block text (a whole `horse_gear.json` file).
    pub fn from_json(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Top {
            barding: BardingConfig,
        }
        let top: Top = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if !(0.0..=1.0).contains(&top.barding.damage_taken_mul) {
            return Err("horse_gear.json: barding damageTakenMul must be 0..1".into());
        }
        Ok(top.barding)
    }

    /// Loads `data/horse_gear.json` via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse_gear.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Damage the horse takes after barding. Unbarded horses take the full hit.
    pub fn damage_taken(&self, damage: f32, barded: bool) -> f32 {
        if barded { damage * self.damage_taken_mul } else { damage }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = r#"{"barding": {"item": "horse_barding", "label": "Barding",
        "damageTakenMul": 0.6, "craftCostItems": ["leather"]}}"#;

    #[test]
    fn barding_cuts_damage_only_when_fitted() {
        let cfg = BardingConfig::from_json(TEXT).expect("parses");
        assert!((cfg.damage_taken(10.0, true) - 6.0).abs() < 1e-5);
        assert_eq!(cfg.damage_taken(10.0, false), 10.0);
    }

    #[test]
    fn barding_rejects_multiplier_above_one() {
        let bad = TEXT.replace("0.6", "1.5");
        assert!(BardingConfig::from_json(&bad).is_err());
    }
}
