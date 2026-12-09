//! Claim rules: the clear check, the claim check and the board numbers shared with
//! the breaching code (`data/breaching.json`).

use glam::Vec3;

use super::config::ClaimsConfig;
use super::state::Claims;

/// Board numbers for a claim, taken from `data/breaching.json` so
/// boarding a safehouse uses the same code and costs as boarding a base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoardRules {
    /// Wood one board costs.
    pub board_wood: u32,
    /// Most boards on one claim.
    pub max_boards: u32,
    /// Seconds one board takes.
    pub board_seconds: f32,
}

impl Default for BoardRules {
    fn default() -> Self {
        Self {
            board_wood: 1,     // data: breaching.json boardWood
            max_boards: 3,     // data: breaching.json maxBoards
            board_seconds: 2.0, // data: breaching.json boardSeconds
        }
    }
}

/// Why a claim attempt did not happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimBlock {
    /// The player is not inside a building.
    NotIndoors,
    /// Zombies are too near (how many).
    ZombiesNear(usize),
    /// The player already has the maximum number of claims.
    Full,
    /// A claim already stands here.
    AlreadyClaimed,
}

/// How many of `positions` are within `radius` of `at`.
pub fn zombies_within(positions: impl IntoIterator<Item = Vec3>, at: Vec3, radius: f32) -> usize {
    let r = radius.max(0.0);
    let r2 = r * r;
    positions
        .into_iter()
        .filter(|p| p.distance_squared(at) <= r2)
        .count()
}

/// Checks a claim attempt: indoors, no zombie within the radius, room for one more,
/// and not already claimed here.
pub fn claim_check(
    claims: &Claims,
    at: Vec3,
    indoors: bool,
    zombies_near: usize,
    cfg: &ClaimsConfig,
) -> Result<(), ClaimBlock> {
    if !indoors {
        return Err(ClaimBlock::NotIndoors);
    }
    if zombies_near > 0 {
        return Err(ClaimBlock::ZombiesNear(zombies_near));
    }
    if claims.at(at, cfg.inside_radius_m).is_some() {
        return Err(ClaimBlock::AlreadyClaimed);
    }
    if claims.is_full(cfg.max_claims) {
        return Err(ClaimBlock::Full);
    }
    Ok(())
}
