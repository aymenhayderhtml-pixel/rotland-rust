//! The data list of inside worlds: `data/inside_worlds.json`. Every number lives there.

use serde::Deserialize;

/// The whole file: every inside world the game knows.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsideWorldsConfig {
    pub worlds: Vec<InsideWorldDef>,
}

/// One inside world: its portal, the parts seen from outside, its lamps and ranges.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsideWorldDef {
    /// Unique id, used to look the world up ("mine").
    pub id: String,
    /// The layout generator this interior uses ("mine"; a new interior names its own).
    pub layout: String,
    /// The portal (entrance) in the interior's own metres. The world position is the interior's
    /// placement origin plus this (the mine's mouth is its origin, so [0, 0, 0]).
    pub portal: [f32; 3],
    /// Part names seen from outside (node ids or "from-to"): the camera in any other part is in
    /// inside mode.
    pub outside_parts: Vec<String>,
    pub lamps: InsideLampSettings,
    pub draw: InsideDraw,
    pub solid: InsideSolid,
    /// A point is inside the carved interior when its distance is below this.
    pub inside_sdf_m: f32,
    /// Inside mode keeps actors outside the interior drawn this close to the camera.
    pub actor_keep_m: f32,
}

/// Lamp settings of an interior (colour, reach and how many lamps light moving things).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsideLampSettings {
    pub rgb: [f32; 3],
    pub range_m: f32,
    pub energy: f32,
    pub angle_deg: f32,
    /// Inside mode: this many nearest lamps light moving things (the cave has baked light).
    pub dynamic: usize,
}

/// Draw ranges of an interior.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsideDraw {
    pub range_m: f32,
    pub uploads_per_frame: usize,
    /// Inside mode draws the blocks of parts this many graph steps from the camera's part.
    pub visible_hops: usize,
}

/// Solid (collider) ranges of an interior.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsideSolid {
    pub range_m: f32,
    /// A collider is removed only beyond `rangeM + offExtraM`, so it does not flicker at the edge.
    pub off_extra_m: f32,
}

impl InsideWorldsConfig {
    /// Reads the data list from JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("data/inside_worlds.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Reads `data/inside_worlds.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path =
            paths::try_repo_path("data/inside_worlds.json").map_err(|e| format!("data/inside_worlds.json: {e}"))?;
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// The world with this id, if any.
    pub fn world(&self, id: &str) -> Option<&InsideWorldDef> {
        self.worlds.iter().find(|w| w.id == id)
    }

    /// Ids must be unique and every number usable; a bad entry is an error, not a silent skip.
    fn validate(&self) -> Result<(), String> {
        if self.worlds.is_empty() {
            return Err("no inside worlds".into());
        }
        for (i, w) in self.worlds.iter().enumerate() {
            if w.id.is_empty() {
                return Err(format!("inside world {i} has no id"));
            }
            if self.worlds[..i].iter().any(|other| other.id == w.id) {
                return Err(format!("inside world '{}' appears twice", w.id));
            }
            if w.layout.is_empty() {
                return Err(format!("inside world '{}' has no layout", w.id));
            }
            if w.draw.range_m <= 0.0 || w.solid.range_m <= 0.0 {
                return Err(format!("inside world '{}': draw and solid ranges must be positive", w.id));
            }
            if w.solid.off_extra_m < 0.0 {
                return Err(format!("inside world '{}': solid offExtraM must not be negative", w.id));
            }
            if w.draw.uploads_per_frame == 0 {
                return Err(format!("inside world '{}': uploadsPerFrame must be at least 1", w.id));
            }
            if w.lamps.range_m <= 0.0 || w.lamps.rgb.iter().any(|c| !(0.0..=1.0).contains(c)) {
                return Err(format!("inside world '{}': bad lamp settings", w.id));
            }
        }
        Ok(())
    }
}
