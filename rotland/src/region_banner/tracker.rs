use rotland_ui::hud::region_banner::RegionBannerInfo;
use world::BiomeId;
use world::biome::layout::BiomeSample;

use super::state::{ActiveBanner, RegionState};

const CHECK_INTERVAL_S: f32 = 0.5; // new: DECISIONS 2026-11-25
const HYSTERESIS_S: f32 = 3.0; // new: DECISIONS 2026-11-25
const BANNER_DURATION_S: f32 = 3.0; // new: DECISIONS 2026-11-25
const FADE_IN_S: f32 = 0.25; // new: DECISIONS 2026-11-25
const FADE_OUT_S: f32 = 0.5; // new: DECISIONS 2026-11-25
const DANGER_SUBTITLE_MIN_TIER: u8 = 2; // new: DECISIONS 2026-11-25

/// Tracks biome/tier transitions and produces HUD banner display info.
#[derive(Clone, Debug, Default)]
pub struct RegionBannerTracker {
    current: Option<RegionState>,
    check_accum: f32,
    hysteresis_remaining: f32,
    banner: Option<ActiveBanner>,
}

impl RegionBannerTracker {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Advances timers and samples the world at most twice per second.
    pub fn update(
        &mut self,
        dt: f32,
        mut sample_fn: impl FnMut() -> BiomeSample,
        mut biome_name: impl FnMut(BiomeId) -> String,
        mut town_name: impl FnMut() -> Option<String>,
        mut metro_name: impl FnMut() -> Option<String>,
    ) {
        let dt = dt.max(0.0);
        self.hysteresis_remaining = (self.hysteresis_remaining - dt).max(0.0);

        if let Some(active) = self.banner.as_mut() {
            active.elapsed += dt;
            if active.elapsed >= BANNER_DURATION_S {
                self.banner = None;
            }
        }

        // Initialize immediately on the first tick without showing a banner.
        if self.current.is_none() {
            self.current = Some(RegionState::from_sample(
                sample_fn(),
                town_name(),
                metro_name(),
            ));
            return;
        }

        self.check_accum += dt;
        if self.check_accum < CHECK_INTERVAL_S {
            return;
        }
        self.check_accum %= CHECK_INTERVAL_S;

        if self.hysteresis_remaining > 0.0 {
            return;
        }

        let next = RegionState::from_sample(sample_fn(), town_name(), metro_name());
        let Some(prev) = self.current.as_ref() else {
            self.current = Some(next);
            return;
        };
        if &next == prev {
            return;
        }

        let leaving_town = matches!(prev, RegionState::Town { .. } | RegionState::Metro { .. })
            && !matches!(next, RegionState::Town { .. } | RegionState::Metro { .. });
        self.current = Some(next.clone());
        self.hysteresis_remaining = HYSTERESIS_S;
        if leaving_town {
            return;
        }
        self.banner = Some(match next {
            RegionState::Core => ActiveBanner {
                title: "Back in home lands".to_string(),
                subtitle: None,
                elapsed: 0.0,
            },
            RegionState::Outer { biome, tier } => ActiveBanner {
                title: format!("Entering: {}", biome_name(biome)),
                subtitle: (tier >= DANGER_SUBTITLE_MIN_TIER).then(|| format!("Danger {tier}")),
                elapsed: 0.0,
            },
            RegionState::Town { name, tier, .. } | RegionState::Metro { name, tier, .. } => {
                ActiveBanner {
                    title: format!("Entering: {name}"),
                    subtitle: (tier >= DANGER_SUBTITLE_MIN_TIER).then(|| format!("Danger {tier}")),
                    elapsed: 0.0,
                }
            }
        });
    }

    /// Returns the currently visible banner (with fade alpha), if any.
    pub fn active(&self) -> Option<RegionBannerInfo> {
        let active = self.banner.as_ref()?;
        let remaining = (BANNER_DURATION_S - active.elapsed).max(0.0);
        let fade_in = (active.elapsed / FADE_IN_S).clamp(0.0, 1.0);
        let fade_out = (remaining / FADE_OUT_S).clamp(0.0, 1.0);
        Some(RegionBannerInfo {
            title: active.title.clone(),
            subtitle: active.subtitle.clone(),
            alpha: fade_in.min(fade_out),
        })
    }
}
