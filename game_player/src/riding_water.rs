//! Water rules while seated in a boat (pure, no GPU).
//!
//! A seated player is on dry land for the water code: no float, no stamina drain,
//! no drowning, no weapon stow, no in-deep warning. The swimming rules in
//! `swimming.rs` are not changed; the caller wraps their result with these helpers.

use world::LakeZone;

use crate::swimming::WaterMovementResult;

/// Water result for the player. When seated in a boat, this is the dry-land result.
/// Not seated: `base` is returned unchanged.
pub fn seated_water_result(
    zone: LakeZone,
    seated: bool,
    base: WaterMovementResult,
) -> WaterMovementResult {
    if !seated {
        return base;
    }
    WaterMovementResult {
        zone,
        // new: DECISIONS 2026-11-29 (seated player is on dry land: normal walk speed)
        speed_multiplier: 1.0,
        can_sprint: true,
        // new: DECISIONS 2026-11-29 (a seated player does not jump)
        can_jump: false,
        // new: DECISIONS 2026-11-29 (no swimming stamina drain while seated)
        stamina_drain: 0.0,
        // new: DECISIONS 2026-11-29 (nobody drowns while seated)
        drowning_damage: 0.0,
        float_y: None,
        disarm_weapons: false,
    }
}

/// Zone the fishing and in-deep checks should use. Seated (in a boat or on a mounted horse): always dry land.
pub fn swim_zone_for_seated(zone: LakeZone, seated: bool) -> LakeZone {
    if seated {
        LakeZone::Land
    } else {
        zone
    }
}
