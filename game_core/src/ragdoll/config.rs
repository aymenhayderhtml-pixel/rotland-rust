//! Ragdoll tuning and body layout from `data/ragdoll.json` (R86). Every number is in the file.

use serde::Deserialize;

/// Error reading `data/ragdoll.json`.
#[derive(Debug)]
pub struct RagdollConfigError(pub String);

impl std::fmt::Display for RagdollConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// One body segment: a capsule that follows the rig bones `from` (and `to`, when given).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentDef {
    pub name: String,
    /// Rig bone where the segment starts (its joint with the parent).
    pub from: String,
    /// Rig bone where the segment ends. None means a leaf: the segment continues the parent's
    /// direction for `length` metres.
    pub to: Option<String>,
    /// Leaf length in metres (only used when `to` is None).
    #[serde(default)]
    pub length: f32,
    /// Name of the parent segment (None for the root).
    pub parent: Option<String>,
    pub radius: f32,
    /// Joint swing limit in degrees.
    pub limit_deg: f32,
    pub mass: f32,
}

/// Tuning for active ragdolls and corpses.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RagdollConfig {
    pub version: u32,
    /// Most active ragdolls at once, per graphics preset (0 = cheap death only).
    pub ragdoll_cap_by_preset: std::collections::BTreeMap<String, usize>,
    /// Only zombies this close to the player get a ragdoll.
    pub near_distance_m: f32,
    /// Knockback (m/s) that counts as a strong hit (shotgun, explosion).
    pub strong_knock_m: f32,
    pub strong_impulse_scale: f32,
    pub impulse_scale: f32,
    pub max_speed_ms: f32,
    /// Body speed under which a ragdoll counts as settled.
    pub settle_speed_ms: f32,
    pub settle_seconds: f32,
    /// A ragdoll is frozen into a corpse after this long even if still moving.
    pub max_ragdoll_seconds: f32,
    /// Dead bodies stay this long before they are removed.
    pub corpse_seconds: f32,
    /// The last seconds of a corpse sink into the ground.
    pub sink_seconds: f32,
    pub sink_depth_m: f32,
    /// Most dead bodies kept in the world; the oldest go first.
    pub corpse_cap: usize,
    /// Half width of the terrain grid each ragdoll lands on (sampled from the ground).
    pub ground_half_m: f32,
    /// Distance between terrain samples in the grid (metres).
    pub ground_cell_m: f32,
    pub segments: Vec<SegmentDef>,
}

impl RagdollConfig {
    /// Parses the JSON text.
    pub fn from_json(text: &str) -> Result<Self, RagdollConfigError> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| RagdollConfigError(format!("ragdoll.json: {e}")))?;
        cfg.check()?;
        Ok(cfg)
    }

    /// Loads `data/ragdoll.json` from the repository.
    pub fn load() -> Result<Self, RagdollConfigError> {
        let path = paths::repo_path("data/ragdoll.json");
        let text = std::fs::read_to_string(&path).map_err(|e| RagdollConfigError(format!("{}: {e}", path.display())))?;
        Self::from_json(&text)
    }

    /// Samples per side of the ground grid (odd, so the body's own cell is in the middle).
    pub fn ground_size(&self) -> usize {
        (2.0 * self.ground_half_m / self.ground_cell_m).round() as usize + 1
    }

    /// Active ragdoll cap for a graphics preset name (unknown names get the medium cap).
    pub fn cap_for(&self, preset: &str) -> usize {
        self.ragdoll_cap_by_preset
            .get(preset)
            .or_else(|| self.ragdoll_cap_by_preset.get("medium"))
            .copied()
            .unwrap_or(0)
    }

    /// Checks that every parent name exists, parents come first, and the numbers make sense.
    fn check(&self) -> Result<(), RagdollConfigError> {
        let err = |m: String| Err(RagdollConfigError(format!("ragdoll.json: {m}")));
        for (i, s) in self.segments.iter().enumerate() {
            if let Some(p) = &s.parent {
                match self.segments[..i].iter().position(|q| &q.name == p) {
                    Some(_) => {}
                    None => return err(format!("segment {} has parent {p} that is not listed before it", s.name)),
                }
            }
            if s.to.is_none() && s.length <= 0.0 {
                return err(format!("leaf segment {} needs a length", s.name));
            }
            if s.radius <= 0.0 || s.mass <= 0.0 || s.limit_deg <= 0.0 {
                return err(format!("segment {} needs radius, mass and limitDeg above 0", s.name));
            }
        }
        if self.segments.is_empty() || self.segments[0].parent.is_some() {
            return err("the first segment must be the root (no parent)".into());
        }
        if self.max_speed_ms <= 0.0 || self.corpse_seconds <= 0.0 || self.sink_seconds > self.corpse_seconds {
            return err("bad speed or corpse timing".into());
        }
        if self.ground_cell_m <= 0.0 || self.ground_half_m < self.ground_cell_m {
            return err("ground grid needs a cell size above 0 and a half width of at least one cell".into());
        }
        Ok(())
    }
}
