//! Occlusion-culling numbers, read once from `data/view_culling.json` (V22-S3).
//!
//! The same file holds the prop cell size (read by `props::cells`); this reader only
//! takes the occlusion keys, so the two users stay independent.

use std::sync::OnceLock;

use serde::Deserialize;

/// Everything the occlusion pass needs to know, in one value so tests can pass their own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CullConfig {
    /// Master switch in the data file (`--no-occlusion` turns it off for one run).
    pub occlusion: bool,
    /// Width of the little depth picture, in pixels.
    pub buffer_width: usize,
    /// Height of the little depth picture, in pixels.
    pub buffer_height: usize,
    /// Most occluder boxes used in one frame (the nearest ones win).
    pub max_occluders: usize,
    /// How much of a model's bounds an occluder box may use (0..1; smaller is safer).
    pub occluder_shrink: f32,
    /// An occluder's footprint (x and z) must be at least this many metres.
    pub min_occluder_size: f32,
    /// Ignore an occluder whose box is this close to (or around) the camera.
    pub occluder_near: f32,
}

#[derive(Deserialize)]
struct FileConfig {
    occlusion: bool,
    #[serde(rename = "occlusionBufferWidth")]
    buffer_width: usize,
    #[serde(rename = "occlusionBufferHeight")]
    buffer_height: usize,
    #[serde(rename = "maxOccluders")]
    max_occluders: usize,
    #[serde(rename = "occluderShrink")]
    occluder_shrink: f32,
    #[serde(rename = "minOccluderSizeM")]
    min_occluder_size: f32,
    #[serde(rename = "occluderNearM")]
    occluder_near: f32,
}

impl From<FileConfig> for CullConfig {
    fn from(f: FileConfig) -> Self {
        Self {
            occlusion: f.occlusion,
            buffer_width: f.buffer_width,
            buffer_height: f.buffer_height,
            max_occluders: f.max_occluders,
            occluder_shrink: f.occluder_shrink,
            min_occluder_size: f.min_occluder_size,
            occluder_near: f.occluder_near,
        }
    }
}

impl CullConfig {
    /// Checks the numbers make sense (an empty picture or a box bigger than its model is a bug).
    pub fn validate(&self, origin: &str) {
        assert!(self.buffer_width > 0 && self.buffer_height > 0, "{origin}: the occlusion buffer must not be empty");
        assert!(self.max_occluders > 0, "{origin}: maxOccluders must be positive");
        assert!(
            self.occluder_shrink > 0.0 && self.occluder_shrink <= 1.0,
            "{origin}: occluderShrink must be in (0, 1]"
        );
        assert!(self.min_occluder_size >= 0.0, "{origin}: minOccluderSizeM must not be negative");
        assert!(self.occluder_near >= 0.0, "{origin}: occluderNearM must not be negative");
    }
}

/// The occlusion settings from `data/view_culling.json`, read once.
pub fn config() -> &'static CullConfig {
    static CFG: OnceLock<CullConfig> = OnceLock::new();
    CFG.get_or_init(|| {
        let path = paths::repo_path("data/view_culling.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let file: FileConfig =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let cfg = CullConfig::from(file);
        cfg.validate(&path.display().to_string());
        cfg
    })
}

/// Which models may occlude (V22-T4): a name must contain an `occluderNames` entry and no
/// `occluderExcludeNames` entry. Open or damaged pieces therefore never block the view.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OccluderNames {
    include: Vec<String>,
    exclude: Vec<String>,
}

impl OccluderNames {
    pub fn new(include: Vec<String>, exclude: Vec<String>) -> Self {
        Self { include, exclude }
    }

    /// True when the model named `id` is a solid mass allowed to occlude.
    pub fn allows(&self, id: &str) -> bool {
        self.include.iter().any(|p| id.contains(p.as_str()))
            && !self.exclude.iter().any(|p| id.contains(p.as_str()))
    }
}

#[derive(Deserialize)]
struct NameLists {
    #[serde(rename = "occluderNames", default)]
    include: Vec<String>,
    #[serde(rename = "occluderExcludeNames", default)]
    exclude: Vec<String>,
}

/// The occluder name lists from `data/view_culling.json`, read once.
pub fn occluder_names() -> &'static OccluderNames {
    static NAMES: OnceLock<OccluderNames> = OnceLock::new();
    NAMES.get_or_init(|| {
        let path = paths::repo_path("data/view_culling.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let lists: NameLists =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        OccluderNames::new(lists.include, lists.exclude)
    })
}
