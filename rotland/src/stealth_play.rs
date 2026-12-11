//! V10 C1: the player's stealth this frame.
//!
//! One place computes how visible the player is (the zombie senses and the HUD both use it)
//! and how loud the footsteps are. The rules live in `game::stealth`; this file only reads the
//! game state (`data/stealth.json` numbers, the hour, the flashlight and the player).

use std::sync::OnceLock;

use game::stealth::{noise_radius, visibility, StealthConfig, VisibilityInput};
use glam::Vec3;
use world::WorldGenerator;

/// A player this far below the ground surface counts as underground (mine, subway, tunnel):
/// no daylight reaches them. // new: DECISIONS 2026-12-09 (simple depth test; the mine floor is well below)
const UNDERGROUND_BELOW_M: f32 = 3.0;

/// What the stealth rules say about this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StealthSense {
    /// 0..1: fraction of a zombie's sight range at which it can notice the player.
    pub visibility: f32,
    /// Footstep noise radius in metres (0 when still).
    pub noise_radius_m: f32,
}

fn config() -> &'static StealthConfig {
    static CONFIG: OnceLock<StealthConfig> = OnceLock::new();
    CONFIG.get_or_init(|| match StealthConfig::from_repo() {
        Ok(cfg) => cfg,
        Err(e) => {
            log::warn!("data/stealth.json: {e}; using defaults");
            StealthConfig::default()
        }
    })
}

/// True when the player is under the ground surface (the mine, a subway station or a tunnel).
pub fn underground(world_gen: Option<&WorldGenerator>, at: Vec3) -> bool {
    world_gen.is_some_and(|g| at.y < g.height(at.x, at.z) - UNDERGROUND_BELOW_M)
}

/// Visibility and footstep noise for this frame.
pub fn sense(
    hour: f32,
    flashlight: bool,
    player: Option<&game::Player>,
    world_gen: Option<&WorldGenerator>,
    armor_noise: f32,
) -> StealthSense {
    let (at, crouching, speed) = player.map_or((Vec3::ZERO, false, 0.0), |p| {
        (p.position, p.crouching, p.horizontal_speed())
    });
    let input = VisibilityInput {
        hour,
        underground: underground(world_gen, at),
        crouching,
        speed_mps: speed,
        flashlight,
    };
    let cfg = config();
    let mut noise_radius_m = noise_radius(cfg, speed, crouching);
    // V10 QD: worn metal armor adds to the noise while running (armor.json noise, a share of the sprint radius).
    if speed >= cfg.sprint_speed_mps && !crouching {
        noise_radius_m += armor_noise.max(0.0) * cfg.sprint_noise_radius_m;
    }
    StealthSense {
        visibility: visibility(cfg, &input),
        noise_radius_m,
    }
}
