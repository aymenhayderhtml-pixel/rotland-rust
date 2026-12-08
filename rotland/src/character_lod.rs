//! Picks the detail level (LOD) of characters and animals by their distance to the camera (V22-T2).
//! Distances and levels come from `data/mesh_lod.json`. Pure helpers, so they can be tested alone.

use std::sync::OnceLock;

use engine::render::{SkinInstance, SkinnedBatch};
use glam::Vec3;
use serde::Deserialize;

/// The character settings of `data/mesh_lod.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharacterLodConfig {
    /// Beyond this distance (metres) a character uses level 1.
    pub character_lod1_m: f32,
    /// Beyond this distance (metres) a character uses level 2.
    pub character_lod2_m: f32,
    /// The level used for every character shadow.
    pub shadow_lod: u8,
    /// Characters farther than this (metres) cast no shadow.
    pub character_shadow_max_m: f32,
}

impl CharacterLodConfig {
    /// The same settings with every distance multiplied by `scale` (V22-T3). Scaling the distances
    /// is the same as dividing each character's distance by `scale`. `scale` 1.0 gives back `self`.
    pub fn scaled(&self, scale: f32) -> CharacterLodConfig {
        CharacterLodConfig {
            character_lod1_m: self.character_lod1_m * scale,
            character_lod2_m: self.character_lod2_m * scale,
            shadow_lod: self.shadow_lod,
            character_shadow_max_m: self.character_shadow_max_m * scale,
        }
    }
}

/// The settings from `data/mesh_lod.json`, read once.
pub fn config() -> &'static CharacterLodConfig {
    static CFG: OnceLock<CharacterLodConfig> = OnceLock::new();
    CFG.get_or_init(|| load().unwrap_or_else(|e| panic!("data/mesh_lod.json: {e}")))
}

fn load() -> Result<CharacterLodConfig, String> {
    let path = paths::repo_path("data/mesh_lod.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The level for a character at `dist` metres: 0 near, 1 mid, 2 far.
pub fn lod_for_distance(dist: f32, cfg: &CharacterLodConfig) -> u8 {
    if dist < cfg.character_lod1_m {
        0
    } else if dist < cfg.character_lod2_m {
        1
    } else {
        2
    }
}

/// Whether a character at `dist` metres still casts a shadow.
pub fn casts_shadow(dist: f32, cfg: &CharacterLodConfig) -> bool {
    dist <= cfg.character_shadow_max_m
}

/// Puts each item into the bucket of its level. Item `i` is `(value, distance to camera)`.
pub fn group_by_lod<T>(items: impl IntoIterator<Item = (T, f32)>, cfg: &CharacterLodConfig) -> [Vec<T>; 3] {
    let mut groups: [Vec<T>; 3] = Default::default();
    for (item, dist) in items {
        groups[lod_for_distance(dist, cfg) as usize].push(item);
    }
    groups
}

/// The distance of a skinned instance from the camera (its model matrix holds the world position).
pub fn instance_distance(inst: &SkinInstance, camera: Vec3) -> f32 {
    let m = inst.model[3];
    Vec3::new(m[0], m[1], m[2]).distance(camera)
}

/// Splits a batch into one batch per level, each with its level set. Empty levels are dropped.
pub fn split_by_lod<'a>(batch: SkinnedBatch<'a>, camera: Vec3, cfg: &CharacterLodConfig) -> Vec<SkinnedBatch<'a>> {
    let mesh = batch.mesh;
    let items = batch.instances.into_iter().map(|i| {
        let d = instance_distance(&i, camera);
        (i, d)
    });
    group_by_lod(items, cfg)
        .into_iter()
        .enumerate()
        .filter(|(_, group)| !group.is_empty())
        .map(|(lod, group)| SkinnedBatch::new(mesh, group).with_lod(lod as u8))
        .collect()
}

/// The shadow batch of a character batch: only the instances close enough to cast a shadow, at
/// the shadow level. None when no instance casts one.
pub fn shadow_batch<'a>(batch: &SkinnedBatch<'a>, camera: Vec3, cfg: &CharacterLodConfig) -> Option<SkinnedBatch<'a>> {
    let kept: Vec<SkinInstance> = batch
        .instances
        .iter()
        .copied()
        .filter(|i| casts_shadow(instance_distance(i, camera), cfg))
        .collect();
    (!kept.is_empty()).then(|| SkinnedBatch::new(batch.mesh, kept).with_lod(cfg.shadow_lod))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Mat4;

    fn cfg() -> CharacterLodConfig {
        CharacterLodConfig { character_lod1_m: 15.0, character_lod2_m: 35.0, shadow_lod: 1, character_shadow_max_m: 30.0 }
    }

    #[test]
    fn distance_picks_the_level() {
        let c = cfg();
        assert_eq!(lod_for_distance(0.0, &c), 0);
        assert_eq!(lod_for_distance(14.9, &c), 0);
        assert_eq!(lod_for_distance(15.0, &c), 1);
        assert_eq!(lod_for_distance(34.9, &c), 1);
        assert_eq!(lod_for_distance(35.0, &c), 2);
        assert_eq!(lod_for_distance(500.0, &c), 2);
    }

    #[test]
    fn grouping_puts_each_item_in_its_level_bucket() {
        let c = cfg();
        let items = vec![("near", 3.0), ("mid", 20.0), ("far", 60.0), ("near2", 10.0)];
        let [near, mid, far] = group_by_lod(items, &c);
        assert_eq!(near, vec!["near", "near2"]);
        assert_eq!(mid, vec!["mid"]);
        assert_eq!(far, vec!["far"]);
    }

    #[test]
    fn scale_two_equals_half_the_distance() {
        let c = cfg();
        let scaled = c.scaled(2.0);
        for d in [3.0, 14.9, 15.0, 20.0, 34.9, 35.0, 60.0, 80.0] {
            assert_eq!(lod_for_distance(d, &scaled), lod_for_distance(d / 2.0, &c), "lod at {d} m");
            assert_eq!(casts_shadow(d, &scaled), casts_shadow(d / 2.0, &c), "shadow at {d} m");
        }
        assert_eq!(c.scaled(1.0).character_lod2_m, c.character_lod2_m);
    }

    #[test]
    fn shadows_stop_at_the_max_distance() {
        let c = cfg();
        assert!(casts_shadow(30.0, &c));
        assert!(!casts_shadow(30.5, &c));
    }

    fn at(x: f32) -> SkinInstance {
        SkinInstance::new(Mat4::from_translation(Vec3::new(x, 0.0, 0.0)), 0)
    }

    #[test]
    fn instance_distance_uses_the_model_translation() {
        assert!((instance_distance(&at(3.0), Vec3::ZERO) - 3.0).abs() < 1e-5);
        assert!((instance_distance(&at(3.0), Vec3::new(3.0, 4.0, 0.0)) - 4.0).abs() < 1e-5);
    }

    #[test]
    fn grouping_by_instance_distance_keeps_every_instance() {
        let c = cfg();
        let camera = Vec3::ZERO;
        let items = [at(5.0), at(20.0), at(40.0), at(6.0)].map(|i| {
            let d = instance_distance(&i, camera);
            (i, d)
        });
        let groups = group_by_lod(items, &c);
        assert_eq!(groups.iter().map(Vec::len).collect::<Vec<_>>(), vec![2, 1, 1]);
    }
}
