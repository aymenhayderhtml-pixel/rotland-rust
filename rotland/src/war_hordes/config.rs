//! Data-driven settings for distant marching horde columns (`data/war_view.json`, `"hordes"`).

use std::sync::OnceLock;

use serde::Deserialize;

/// Tuning numbers for distant horde columns (`data/war_view.json`, `"hordes"` object).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WarHordesConfig {
    /// Max player distance (m) for stationary big-horde territories to show a column.
    pub territory_range_m: f32,
    /// Minimum territory `horde` value to show a marching column without a `HordeMoved` event.
    pub big_horde_min: f32,
    /// Minimum `HordeMoved.size` to render a column.
    pub min_move_size: f32,
    /// Game days taken for a column to walk from `from` centre to `to` centre.
    pub march_days: f32,
    /// Stand-ins spawned per unit of region horde strength.
    pub standins_per_horde: f32,
    /// Minimum stand-ins in any visible column.
    pub min_standins: usize,
    /// Maximum stand-ins in any single column (keeps Intel UHD >= 20 FPS).
    pub max_standins: usize,
    /// Maximum simultaneous columns rendered around the player.
    pub max_columns: usize,
    /// Stand-ins closer than this (m) are hidden (real spawner owns close range).
    pub min_player_dist_m: f32,
    /// Stand-ins fade out linearly between `fade_start_dist_m` and `min_player_dist_m`.
    pub fade_start_dist_m: f32,
    /// Stand-ins farther than this (m) from the player are culled.
    pub max_draw_dist_m: f32,
    /// Nominal spacing (m) between consecutive zombies along the column.
    pub column_spacing_m: f32,
    /// Half-width (m) of lateral scatter across the marching column.
    pub column_half_width_m: f32,
    /// Maximum length (m) of a column along the march path.
    pub max_column_length_m: f32,
}

impl Default for WarHordesConfig {
    fn default() -> Self {
        // data: war_view.json hordes
        Self {
            territory_range_m: 1600.0,
            big_horde_min: 8.0,
            min_move_size: 0.5,
            march_days: 1.0,
            standins_per_horde: 4.0,
            min_standins: 16,
            max_standins: 120,
            max_columns: 6,
            min_player_dist_m: 150.0,
            fade_start_dist_m: 210.0,
            max_draw_dist_m: 2000.0,
            column_spacing_m: 3.0,
            column_half_width_m: 7.0,
            max_column_length_m: 180.0,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WarViewRoot {
    hordes: WarHordesConfig,
}

impl WarHordesConfig {
    /// Parses the `"hordes"` object from `data/war_view.json` text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let root: WarViewRoot = serde_json::from_str(text).map_err(|e| e.to_string())?;
        Ok(root.hordes)
    }

    /// Cached `"hordes"` config from `data/war_view.json` (falls back to defaults on read error).
    pub fn cached() -> &'static Self {
        static CFG: OnceLock<WarHordesConfig> = OnceLock::new();
        CFG.get_or_init(|| {
            let path = paths::repo_path("data/war_view.json");
            match std::fs::read_to_string(&path) {
                Ok(text) => Self::from_json(&text).unwrap_or_else(|e| {
                    log::warn!("{}: {e}, using defaults", path.display());
                    Self::default()
                }),
                Err(e) => {
                    log::warn!("{}: {e}, using defaults", path.display());
                    Self::default()
                }
            }
        })
    }
}
