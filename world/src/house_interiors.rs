//! Furnished house interior layouts and searchable loot containers loaded from `data/house_interiors.json` (R92).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::generator::WorldGenerator;
use crate::loot::LootSpot;
use crate::poi::PoiInstance;
use crate::scatter::PropInstance;

/// Root config of `data/house_interiors.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseInteriorsConfig {
    #[serde(default)]
    pub buildings: BTreeMap<String, HouseInteriorDef>,
}

/// Interior furniture and loot layout for one house type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HouseInteriorDef {
    pub floor_y: f32,
    #[serde(default)]
    pub furniture: Vec<FurnitureSpot>,
    #[serde(default)]
    pub loot: Vec<InteriorLootSpot>,
}

/// One furniture prop in building-local Blender space (`x` right, `y` forward/+Y).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FurnitureSpot {
    pub model: String,
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default = "default_scale")]
    pub scale: f32,
}

fn default_scale() -> f32 {
    1.0 // data: house_interiors.json default scale
}

/// One searchable loot container inside a furnished house.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InteriorLootSpot {
    pub id_suffix: String,
    pub model: String,
    pub table: String,
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub yaw: f32,
}

/// Loads `data/house_interiors.json` once, falling back to an empty config on error.
pub fn house_interiors_config() -> &'static HouseInteriorsConfig {
    static CONFIG: OnceLock<HouseInteriorsConfig> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let loaded = paths::try_repo_path("data/house_interiors.json")
            .map_err(|e| format!("data/house_interiors.json: {e}"))
            .and_then(|p| std::fs::read_to_string(&p).map_err(|e| format!("house_interiors.json: {e}")))
            .and_then(|text| serde_json::from_str(&text).map_err(|e| format!("house_interiors.json: {e}")));
        loaded.unwrap_or_else(|e| {
            eprintln!("warning: {e}; using empty house interiors config");
            HouseInteriorsConfig::default()
        })
    })
}

/// True when `building_id` has an interior layout in `data/house_interiors.json`.
pub fn has_building(building_id: &str) -> bool {
    house_interiors_config().buildings.contains_key(building_id)
}

fn local_to_world_xz(pos: Vec3, yaw: f32, lx: f32, ly: f32) -> Vec2 {
    let forward = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(-forward.y, forward.x);
    Vec2::new(pos.x, pos.z) + right * lx + forward * ly
}

/// Places all interior furniture props for any `pois` whose `building_id` is in `data/house_interiors.json`.
pub fn place_for_pois(pois: &[PoiInstance]) -> Vec<PropInstance> {
    let cfg = house_interiors_config();
    let mut out = Vec::new();
    for poi in pois {
        let Some(def) = cfg.buildings.get(&poi.building_id) else {
            continue;
        };
        let y = poi.position.y + def.floor_y;
        for f in &def.furniture {
            let xz = local_to_world_xz(poi.position, poi.yaw, f.x, f.y);
            out.push(PropInstance::new(&f.model, Vec3::new(xz.x, y, xz.y), poi.yaw + f.yaw, f.scale));
        }
    }
    out
}

/// Places all interior searchable loot containers for any `pois` in `data/house_interiors.json`.
pub fn loot_for_pois(generator: &WorldGenerator, pois: &[PoiInstance]) -> Vec<LootSpot> {
    let cfg = house_interiors_config();
    let mut out = Vec::new();
    for poi in pois {
        let Some(def) = cfg.buildings.get(&poi.building_id) else {
            continue;
        };
        let y = poi.position.y + def.floor_y;
        for l in &def.loot {
            let xz = local_to_world_xz(poi.position, poi.yaw, l.x, l.y);
            let id = format!("{}_{}", poi.id, l.id_suffix);
            let mut spot = LootSpot::with_tier(
                id,
                Vec3::new(xz.x, y, xz.y),
                poi.yaw + l.yaw,
                generator.biome(xz.x, xz.y),
                generator.tier(xz.x, xz.y),
            );
            spot.table = Some(l.table.clone());
            spot.model = Some(l.model.clone());
            out.push(spot);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::WorldGenerator;

    #[test]
    fn r93_house_interiors_json_has_seven_house_types_and_valid_models() {
        let cfg = house_interiors_config();
        assert_eq!(cfg.buildings.len(), 7, "expected 7 furnished house types");
        for id in [
            "house_small",
            "cabin",
            "adobe_house",
            "log_cabin_snow",
            "stilt_shack",
            "motel",
            "ranger_station",
        ] {
            let def = cfg.buildings.get(id).unwrap_or_else(|| panic!("missing {id}"));
            assert!(!def.furniture.is_empty(), "{id} should have furniture");
            for f in &def.furniture {
                assert!(
                    paths::repo_path(&format!("assets/models/kenney/{}.glb", f.model)).exists(),
                    "missing furniture model {}",
                    f.model
                );
            }
            for l in &def.loot {
                assert!(
                    paths::repo_path(&format!("assets/models/kenney/{}.glb", l.model)).exists(),
                    "missing loot model {}",
                    l.model
                );
            }
        }
    }

    #[test]
    fn place_and_loot_for_pois_transform_and_id_correctly() {
        let wgen = WorldGenerator::from_data_dir(42, paths::repo_path("data"))
            .expect("WorldGenerator::from_data_dir");
        let pois = vec![
            PoiInstance::new(
                "poi_1",
                "house_small",
                Vec3::new(100.0, 5.0, -40.0),
                std::f32::consts::FRAC_PI_2,
            ),
            PoiInstance::new("poi_2", "cabin", Vec3::new(200.0, 3.0, 20.0), 0.0),
            PoiInstance::new(
                "poi_3",
                "adobe_house",
                Vec3::new(-50.0, 2.0, 80.0),
                std::f32::consts::PI,
            ),
        ];
        let props = place_for_pois(&pois);
        assert!(props.len() >= 25, "expected furniture for all 3 houses, got {}", props.len());
        assert!(props.iter().all(|p| (p.position.y - 5.1).abs() < 1e-4 || (p.position.y - 3.1).abs() < 1e-4 || (p.position.y - 2.1).abs() < 1e-4));

        let loot = loot_for_pois(&wgen, &pois);
        assert_eq!(loot.len(), 5, "house_small (3) + adobe_house (2) loot spots");
        assert!(loot.iter().all(|s| s.table.as_deref() == Some("house")));
        assert!(loot.iter().all(|s| s.model.as_deref().is_some_and(|m| m.starts_with("kenney_furn_"))));
    }

    #[test]
    fn r93_towns_furnished_types_skip_old_interior() {
        // generator_contents.rs only calls towns::interior::place when has_building() is false.
        for id in ["log_cabin_snow", "stilt_shack", "motel", "ranger_station"] {
            assert!(has_building(id), "{id} should use the furnished house layout");
        }
        for id in ["desert_store", "bait_shop", "research_station"] {
            assert!(!has_building(id), "{id} should keep the old interior");
        }
    }
}
