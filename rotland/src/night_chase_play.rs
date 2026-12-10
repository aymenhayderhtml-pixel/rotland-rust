//! Night chase in the game (V10 W6 Z6).
//!
//! Owns the chase state for one play session and reads `data/night_chase.json` once. The pure
//! rules live in `game::night_chase`; the zombie side is in `zombies/step/night_chase_glue.rs`.

use std::sync::OnceLock;

use game::night_chase::{
    ChaseInput, ChaseOutput, NightChase, NightChaseConfig, is_night, night_xp_multiplier,
};

/// The chase state carried across frames (saved nowhere: it resets at dawn).
#[derive(Clone, Debug, Default)]
pub struct NightChasePlay {
    chase: NightChase,
}

impl NightChasePlay {
    /// One frame of the chase.
    pub fn step(&mut self, input: ChaseInput, cfg: &NightChaseConfig) -> ChaseOutput {
        self.chase.update(input, cfg)
    }

    /// The HUD meter, only at night.
    pub fn hud_info(
        &self,
        hour: f32,
        cfg: &NightChaseConfig,
    ) -> Option<crate::hud::ChaseMeterInfo> {
        is_night(hour, cfg).then(|| {
            crate::hud::ChaseMeterInfo::new(self.chase.level(cfg), self.chase.heat_fraction(cfg))
        })
    }
}

/// `data/night_chase.json`, read once. Defaults if the file is broken; the game runs on.
pub fn config() -> &'static NightChaseConfig {
    static CONFIG: OnceLock<NightChaseConfig> = OnceLock::new();
    CONFIG.get_or_init(|| match NightChaseConfig::load_default() {
        Ok(cfg) => cfg,
        Err(e) => {
            log::warn!("data/night_chase.json: {e}; using defaults");
            NightChaseConfig::default()
        }
    })
}

/// The XP multiplier at `hour`: doubled at night, 1 by day.
pub fn xp_multiplier(hour: f32) -> f32 {
    night_xp_multiplier(hour, config())
}

/// The HUD meter for this frame, only at night.
pub fn hud_info(play: &NightChasePlay, hour: f32) -> Option<crate::hud::ChaseMeterInfo> {
    play.hud_info(hour, config())
}

/// A noise this loud (m radius) counts as a gunshot for the chase.
pub fn gunshot_radius_m() -> f32 {
    config().heat.gunshot_min_radius_m
}
