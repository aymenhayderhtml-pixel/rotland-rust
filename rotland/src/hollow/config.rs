//! Reads `data/hollow.json`: the door numbers, the heart line and the prop model names.

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HollowConfig {
    pub keycard_item: String,
    pub fragments_needed: usize,
    pub door_no_keycard: String,
    pub door_missing: String,
    pub heart_line: String,
    pub fade_seconds: f32,
    pub chambers: u32,
    pub lamp: HollowLamp,
    pub models: HollowModels,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HollowLamp {
    pub rgb: [f32; 3],
    pub pulse_hz: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HollowModels {
    pub heart: String,
    pub growth: Vec<String>,
    pub symbol_stone: String,
    pub lab_desk: String,
    /// The sealed door's model (v3 W7). Falls back to the symbol stone in older data.
    #[serde(default)]
    pub door: Option<String>,
}

impl HollowModels {
    pub fn door(&self) -> &str {
        self.door.as_deref().unwrap_or(&self.symbol_stone)
    }
}

impl HollowConfig {
    /// Parses and checks the JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(raw).map_err(|e| format!("data/hollow.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Reads the repo's `data/hollow.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/hollow.json");
        let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    fn validate(&self) -> Result<(), String> {
        if self.fragments_needed == 0 {
            return Err("data/hollow.json: fragmentsNeeded must be above 0".into());
        }
        if self.chambers == 0 {
            return Err("data/hollow.json: chambers must be above 0".into());
        }
        if self.fade_seconds.is_nan() || self.fade_seconds <= 0.0 {
            return Err("data/hollow.json: fadeSeconds must be above 0".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_config_loads() {
        let cfg = HollowConfig::from_repo().expect("data/hollow.json");
        assert_eq!(cfg.keycard_item, "matron_keycard");
        assert_eq!(cfg.models.growth.len(), 3);
    }

    #[test]
    fn zero_fragments_is_refused() {
        let raw = include_str!("../../../data/hollow.json").replace("\"fragmentsNeeded\": 8", "\"fragmentsNeeded\": 0");
        assert!(HollowConfig::from_json(&raw).is_err());
    }
}
