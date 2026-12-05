//! The colour look numbers (R74): which tone curve, its exposure, the glow and the edge filter.
//! They live in `data/post_look.json`; a missing or broken file falls back to the built-in values.

use std::sync::OnceLock;

use engine::render::curves::Curve;
use engine::render::fxaa::FxaaUniform;
use engine::render::post::Glow;
use serde::Deserialize;

/// Exposure per curve (each curve is set so 0.18 grey lands near the same brightness).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Exposure {
    pub filmic: f32,
    pub aces: f32,
    pub agx: f32,
}

/// Glow: the bright cut (linear light) and how much is added.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct GlowData {
    pub threshold: f32,
    pub strength: f32,
}

/// Edge filter: absolute and relative contrast needed to act, and how much is blended.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct FxaaData {
    pub edge_threshold: f32,
    pub edge_relative: f32,
    pub blend: f32,
}

/// The whole of `data/post_look.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PostLookData {
    pub curve: String,
    pub exposure: Exposure,
    pub glow: GlowData,
    pub fxaa: FxaaData,
}

impl Default for PostLookData {
    /// The values as written in `data/post_look.json` (used if the file cannot be read).
    fn default() -> Self {
        Self {
            curve: "agx".to_string(), // data: post_look.json curve
            exposure: Exposure { filmic: 1.0, aces: 1.675, agx: 1.0 }, // data: post_look.json exposure
            glow: GlowData { threshold: 0.6, strength: 0.15 }, // data: post_look.json glow
            fxaa: FxaaData { edge_threshold: 0.0312, edge_relative: 0.125, blend: 0.5 }, // data: post_look.json fxaa
        }
    }
}

impl PostLookData {
    /// Reads `data/post_look.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/post_look.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("could not parse {}: {e}", path.display()))
    }

    /// The curve named in the file. An unknown name is logged and AgX is used.
    pub fn curve(&self) -> Curve {
        Curve::parse(&self.curve).unwrap_or_else(|| {
            log::warn!("post_look.json: unknown curve '{}', using agx", self.curve);
            Curve::Agx
        })
    }

    /// The exposure of `curve`.
    pub fn exposure_for(&self, curve: Curve) -> f32 {
        match curve {
            Curve::Filmic => self.exposure.filmic,
            Curve::Aces => self.exposure.aces,
            Curve::Agx => self.exposure.agx,
        }
    }

    pub fn glow(&self) -> Glow {
        Glow { threshold: self.glow.threshold, strength: self.glow.strength }
    }

    pub fn fxaa(&self) -> FxaaUniform {
        FxaaUniform { params: [self.fxaa.edge_threshold, self.fxaa.edge_relative, self.fxaa.blend, 0.0] }
    }
}

/// The look read once per run (falls back to the built-in values).
pub fn cached() -> &'static PostLookData {
    static DATA: OnceLock<PostLookData> = OnceLock::new();
    DATA.get_or_init(|| match PostLookData::from_repo() {
        Ok(data) => data,
        Err(err) => {
            log::warn!("post look: {err}; using built-in values");
            PostLookData::default()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn post_look_file_loads_and_matches_the_defaults() {
        let data = PostLookData::from_repo().expect("data/post_look.json must load");
        assert_eq!(data, PostLookData::default(), "built-in values drifted from the file");
    }

    #[test]
    fn the_chosen_curve_is_agx() {
        assert_eq!(PostLookData::default().curve(), Curve::Agx);
    }

    #[test]
    fn unknown_curve_name_falls_back_to_agx() {
        let data = PostLookData { curve: "reinhard".to_string(), ..PostLookData::default() };
        assert_eq!(data.curve(), Curve::Agx);
    }

    #[test]
    fn exposure_follows_the_curve() {
        let data = PostLookData::default();
        assert_eq!(data.exposure_for(Curve::Aces), 1.675);
        assert_eq!(data.exposure_for(Curve::Filmic), 1.0);
    }
}
