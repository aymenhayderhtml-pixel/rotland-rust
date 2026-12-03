//! R54-02: a flat pad under every normal POI cabin (ISSUES 009), so the green ground never rises
//! through the cabin floor. Pure rules: the pad height is the cabin's own lowest corner
//! (`position.y`), flat inside the lot plus a margin, and it blends back to the natural ground
//! over a fixed band outside that zone.

use serde::{Deserialize, Serialize};

use crate::math::{lerp, smooth_step};
use crate::poi::{PoiBuildingDef, PoiGeometry, PoiInstance};

/// The building id that gets a pad (data/poi.json buildings[0]).
pub const CABIN_ID: &str = "cabin";

/// Shape of data/poi_pad.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PoiPadConfig {
    /// Flat zone = the cabin lot grown by this margin (metres).
    pub flat_margin_m: f32,
    /// Distance outside the flat zone over which the pad blends back to the natural ground (metres).
    pub blend_m: f32,
}

impl Default for PoiPadConfig {
    fn default() -> Self {
        Self {
            flat_margin_m: 0.5, // data: poi_pad.json flatMarginM
            blend_m: 4.0,       // data: poi_pad.json blendM
        }
    }
}

impl PoiPadConfig {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/poi_pad.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("poi_pad.json: {e}"))?;
        Self::from_json(&text).map_err(|e| format!("poi_pad.json: {e}"))
    }
}

/// Half extents (cabin frame) of the flat zone: the lot plus the flat margin.
pub fn flat_half_extents(def: &PoiBuildingDef, cfg: &PoiPadConfig) -> (f32, f32) {
    (def.half_width() + cfg.flat_margin_m, def.half_depth() + cfg.flat_margin_m)
}

/// How far a point reaches into the pad's influence: flat zone plus blend band.
pub fn pad_reach(def: &PoiBuildingDef, cfg: &PoiPadConfig) -> f32 {
    def.reach() + cfg.flat_margin_m + cfg.blend_m
}

/// Distance (metres) from a world point to the cabin's flat zone; 0 inside it.
pub fn flat_distance(cabin: &PoiInstance, def: &PoiBuildingDef, cfg: &PoiPadConfig, x: f32, z: f32) -> f32 {
    let (lx, lz) = PoiGeometry::to_local(cabin, x, z);
    let (hx, hz) = flat_half_extents(def, cfg);
    let dx = (lx.abs() - hx).max(0.0);
    let dz = (lz.abs() - hz).max(0.0);
    (dx * dx + dz * dz).sqrt()
}

/// Height at one point after the cabin pads: each cabin pulls the ground to its floor level
/// (`position.y`) inside the flat zone, blending back to `raw` over `blend_m`.
/// `cabins` must all be cabins described by `def`. Points outside every pad return `raw`.
pub fn pad_blend(
    raw: f32,
    x: f32,
    z: f32,
    cabins: &[PoiInstance],
    def: &PoiBuildingDef,
    cfg: &PoiPadConfig,
) -> f32 {
    let mut height = raw;
    for cabin in cabins {
        let d = flat_distance(cabin, def, cfg, x, z);
        if d >= cfg.blend_m {
            continue;
        }
        let t = smooth_step(0.0, cfg.blend_m, d);
        height = lerp(cabin.position.y, height, t);
    }
    height
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn cabin_def() -> PoiBuildingDef {
        serde_json::from_str(
            r#"{ "id": "cabin", "lot": [6.0, 5.0], "chancePerChunk": 1.0,
                 "minFlatness": 0.9, "minDistanceFromSpawn": 60.0 }"#,
        )
        .expect("cabin def")
    }

    fn cabin_at_10() -> PoiInstance {
        PoiInstance::new("poi_test", CABIN_ID, Vec3::new(0.0, 10.0, 0.0), 0.0)
    }

    #[test]
    fn inside_the_flat_zone_the_pad_is_the_floor_level() {
        let (def, cfg, cabin) = (cabin_def(), PoiPadConfig::default(), cabin_at_10());
        // Lot half extents 3.0 x 2.5, flat zone adds 0.5: x = 3.5 is still flat.
        for (x, z) in [(0.0, 0.0), (3.4, 2.4), (-3.5, 0.0)] {
            assert_eq!(pad_blend(12.0, x, z, std::slice::from_ref(&cabin), &def, &cfg), 10.0);
        }
    }

    #[test]
    fn two_metres_outside_the_flat_zone_is_between_pad_and_ground() {
        let (def, cfg, cabin) = (cabin_def(), PoiPadConfig::default(), cabin_at_10());
        let h = pad_blend(12.0, 3.5 + 2.0, 0.0, std::slice::from_ref(&cabin), &def, &cfg);
        assert!(h > 10.0 && h < 12.0, "blend gave {h}");
    }

    #[test]
    fn beyond_the_blend_band_the_ground_is_untouched() {
        let (def, cfg, cabin) = (cabin_def(), PoiPadConfig::default(), cabin_at_10());
        let h = pad_blend(12.0, 3.5 + 4.0 + 1.0, 0.0, std::slice::from_ref(&cabin), &def, &cfg);
        assert_eq!(h, 12.0);
    }

    #[test]
    fn no_cabins_means_no_change() {
        let (def, cfg) = (cabin_def(), PoiPadConfig::default());
        assert_eq!(pad_blend(7.5, 0.0, 0.0, &[], &def, &cfg), 7.5);
    }

    #[test]
    fn the_cabin_frame_turns_with_yaw() {
        let (def, cfg) = (cabin_def(), PoiPadConfig::default());
        // Yaw a quarter turn: the 6 m side now runs along z, so z = 3.4 is flat and x = 3.4 is not.
        let turned = PoiInstance::new("poi_turned", CABIN_ID, Vec3::new(0.0, 10.0, 0.0), std::f32::consts::FRAC_PI_2);
        assert_eq!(pad_blend(12.0, 0.0, 3.4, std::slice::from_ref(&turned), &def, &cfg), 10.0);
        assert!(pad_blend(12.0, 3.4, 0.0, std::slice::from_ref(&turned), &def, &cfg) > 10.0);
    }
}
