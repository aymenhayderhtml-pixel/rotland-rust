//! Spring strengths from `data/springs.json` (R85). Every number has its source in the file.

use serde::Deserialize;

/// Error reading `data/springs.json`.
#[derive(Debug)]
pub struct SpringConfigError(pub String);

impl std::fmt::Display for SpringConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Tuning for every spring in the game.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpringConfig {
    pub version: u32,
    /// Gun view kick recovery: critically damped (`zeta` 1) so it settles without bounce.
    pub recoil_omega: f32,
    pub recoil_zeta: f32,
    /// Zombie hit shove: under-damped, a short stagger that settles.
    pub hit_shove_omega: f32,
    pub hit_shove_zeta: f32,
    /// Largest visual shove offset in metres (clamped, never changes hit boxes).
    pub hit_shove_max_m: f32,
    /// Shove speed added per hit at the reference knockback.
    pub hit_shove_impulse_m: f32,
    /// Knockback (m/s) that counts as one full impulse.
    pub hit_shove_knock_ref_m: f32,
}

impl SpringConfig {
    /// Parses the JSON text.
    pub fn from_json(text: &str) -> Result<Self, SpringConfigError> {
        serde_json::from_str(text).map_err(|e| SpringConfigError(format!("springs.json: {e}")))
    }

    /// Loads `data/springs.json` from the repository.
    pub fn load() -> Result<Self, SpringConfigError> {
        let path = paths::repo_path("data/springs.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| SpringConfigError(format!("{}: {e}", path.display())))?;
        Self::from_json(&text)
    }
}
