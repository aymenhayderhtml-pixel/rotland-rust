//! Visible wounds and limb loss tuning from `data/gore.json` (R87). Every number is in the file.

use serde::Deserialize;

/// Error reading `data/gore.json`.
#[derive(Debug)]
pub struct GoreConfigError(pub String);

impl std::fmt::Display for GoreConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// One limb that a strong hit can knock off. `joints` are the rig joints a hit must land near;
/// `cut` is the joint the part comes off at (its whole subtree is hidden).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LimbDef {
    pub name: String,
    pub joints: Vec<String>,
    pub cut: String,
    /// Losing this limb kills the zombie (the head).
    pub lethal: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoreConfig {
    /// Heavy melee (damage type "melee") at or above this is strong. Guns are strong only by type.
    pub strong_melee_min: f32,
    pub strong_damage_types: Vec<String>,
    pub limb_radius_m: f32,
    pub explosion_limb_radius_m: f32,
    pub explosion_hit_height_m: f32,
    pub max_wounds_per_zombie: usize,
    pub wound_fresh_sec: f32,
    pub wound_lift_m: f32,
    pub wound_radius_m: f32,
    pub stump_radius_m: f32,
    pub max_loose_limbs: usize,
    pub loose_limb_sec: f32,
    pub loose_limb_length_m: f32,
    pub loose_limb_thick_m: f32,
    pub loose_limb_throw_ms: f32,
    pub loose_limb_up_ms: f32,
    pub loose_gravity_ms2: f32,
    pub loose_friction_per_sec: f32,
    pub loose_spin_rad_s: f32,
    pub armless_bite_mul: f32,
    pub puff_particle_preset: String,
    pub limbs: Vec<LimbDef>,
}

impl GoreConfig {
    /// Reads and checks `data/gore.json`.
    pub fn load() -> Result<Self, GoreConfigError> {
        let path = paths::repo_path("data/gore.json");
        let text = std::fs::read_to_string(&path).map_err(|e| GoreConfigError(format!("{}: {e}", path.display())))?;
        Self::from_json(&text)
    }

    /// Parses and checks the JSON text.
    pub fn from_json(text: &str) -> Result<Self, GoreConfigError> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| GoreConfigError(format!("gore.json: {e}")))?;
        cfg.check()?;
        Ok(cfg)
    }

    fn check(&self) -> Result<(), GoreConfigError> {
        let bad = |what: &str| Err(GoreConfigError(format!("gore.json: {what}")));
        if self.limbs.is_empty() {
            return bad("no limbs");
        }
        if self.limbs.iter().any(|l| l.joints.is_empty() || l.cut.is_empty()) {
            return bad("a limb has no joints or no cut joint");
        }
        if self.max_wounds_per_zombie == 0 || self.max_loose_limbs == 0 {
            return bad("caps must be at least 1");
        }
        if self.wound_fresh_sec <= 0.0 || self.loose_limb_sec <= 0.0 {
            return bad("times must be positive");
        }
        if !(0.0..=1.0).contains(&self.armless_bite_mul) {
            return bad("armlessBiteMul must be between 0 and 1");
        }
        Ok(())
    }

    /// Index of the limb with this name.
    pub fn limb_index(&self, name: &str) -> Option<usize> {
        self.limbs.iter().position(|l| l.name == name)
    }
}
