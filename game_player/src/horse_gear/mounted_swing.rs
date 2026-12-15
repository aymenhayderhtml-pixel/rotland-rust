//! Melee swing from the saddle: which zombies a rider's swing reaches.
//! Weapon rules (one-handed melee only) are in `riding_weapon::saddle_refusal`.

use serde::Deserialize;

/// Mounted swing numbers (`data/horse_gear.json` `mountedSwing`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MountedSwingConfig {
    pub reach_m: f32,
    pub damage_mul: f32,
    pub cooldown_sec: f32,
}

impl MountedSwingConfig {
    /// Parses the `mountedSwing` block (a whole `horse_gear.json` file).
    pub fn from_json(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Top {
            #[serde(rename = "mountedSwing")]
            mounted_swing: MountedSwingConfig,
        }
        let top: Top = serde_json::from_str(text).map_err(|e| e.to_string())?;
        Ok(top.mounted_swing)
    }

    /// Loads `data/horse_gear.json` via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse_gear.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}

/// True when a target at `target_xz` is inside the swing reach of the rider at `rider_xz`
/// (planar distance, metres).
pub fn mounted_swing_hits(rider_xz: [f32; 2], target_xz: [f32; 2], reach_m: f32) -> bool {
    let dx = target_xz[0] - rider_xz[0];
    let dz = target_xz[1] - rider_xz[1];
    dx * dx + dz * dz <= reach_m * reach_m
}

/// True when the mounted swing should damage a target: inside reach and not already hit by the
/// normal swing this frame (one hit per zombie per swing).
pub fn mounted_swing_takes(rider_xz: [f32; 2], target_xz: [f32; 2], reach_m: f32, already_hit: bool) -> bool {
    !already_hit && mounted_swing_hits(rider_xz, target_xz, reach_m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mounted_swing_reaches_only_inside_reach() {
        assert!(mounted_swing_hits([0.0, 0.0], [1.0, 1.0], 2.2));
        assert!(!mounted_swing_hits([0.0, 0.0], [3.0, 0.0], 2.2));
    }

    #[test]
    fn mounted_swing_skips_a_target_already_hit() {
        assert!(mounted_swing_takes([0.0, 0.0], [1.0, 0.0], 2.2, false));
        assert!(!mounted_swing_takes([0.0, 0.0], [1.0, 0.0], 2.2, true));
    }

    #[test]
    fn mounted_swing_config_parses_block() {
        let text = r#"{"mountedSwing": {"reachM": 2.2, "damageMul": 0.8, "cooldownSec": 0.6}}"#;
        let cfg = MountedSwingConfig::from_json(text).expect("parses");
        assert!((cfg.damage_mul - 0.8).abs() < 1e-5);
    }
}
