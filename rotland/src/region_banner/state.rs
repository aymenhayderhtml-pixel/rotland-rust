use world::BiomeId;
use world::biome::layout::BiomeSample;

/// Normalized region identity used for change detection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum RegionState {
    Core,
    Outer {
        biome: BiomeId,
        tier: u8,
    },
    Town {
        name: String,
        biome: BiomeId,
        tier: u8,
    },
    Metro {
        name: String,
        biome: BiomeId,
        tier: u8,
    },
}

impl RegionState {
    pub(super) fn from_sample(
        sample: BiomeSample,
        town_name: Option<String>,
        metro_name: Option<String>,
    ) -> Self {
        if let Some(name) = metro_name {
            return Self::Metro {
                name,
                biome: sample.primary,
                tier: sample.tier,
            };
        }
        if let Some(name) = town_name {
            return Self::Town {
                name,
                biome: sample.primary,
                tier: sample.tier,
            };
        }
        if sample.outer <= 0.0 || sample.tier == 0 {
            Self::Core
        } else {
            Self::Outer {
                biome: sample.primary,
                tier: sample.tier,
            }
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct ActiveBanner {
    pub(super) title: String,
    pub(super) subtitle: Option<String>,
    pub(super) elapsed: f32,
}
