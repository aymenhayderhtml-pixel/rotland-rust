//! Night stalker rules (pure): creeps up while not looked at, freezes while seen, rushes when close.
//! The numbers come from the `"stalker"` block of `data/stalker.json` (or `special_zombies.json`).
//! The stalker is not a `SpecialKind`; it is found by its id.

use glam::Vec2;
use serde::Deserialize;

/// The zombie type id of the night stalker (a name, not a number).
pub const STALKER_ID: &str = "stalker";

/// True for the night stalker id.
pub fn is_stalker(kind: &str) -> bool {
    kind == STALKER_ID
}

/// Tuning numbers for the stalker, from the `"stalker"` block of the JSON.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StalkerConfig {
    /// Creep speed (m/s) while the player is not looking at it.
    pub sneak_speed: f32,
    /// Charge speed (m/s) when close.
    pub rush_speed: f32,
    /// Horizontal distance (m) at which it always charges, seen or not.
    pub rush_range: f32,
    /// Half angle (degrees) of the player's view cone: inside it, the stalker freezes.
    pub seen_cone_deg: f32,
    /// Most stalkers alive at once.
    pub max_alive: usize,
}

/// Wrapper so the loader reads only the `"stalker"` key and ignores other keys (such as `_why`).
#[derive(Deserialize)]
struct StalkerFile {
    stalker: Option<StalkerConfig>,
}

impl StalkerConfig {
    /// Reads the `"stalker"` block from JSON text (`data/stalker.json` or `data/special_zombies.json`).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: StalkerFile = serde_json::from_str(text).map_err(|err| err.to_string())?;
        let cfg = file
            .stalker
            .ok_or_else(|| "missing \"stalker\" block".to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the numbers are usable: positive speeds and range, cone 0..=180, 1..=10 alive.
    pub fn validate(&self) -> Result<(), String> {
        if self.sneak_speed <= 0.0 {
            return Err("stalker sneakSpeed must be above 0".into());
        }
        if self.rush_speed <= 0.0 {
            return Err("stalker rushSpeed must be above 0".into());
        }
        if self.rush_range <= 0.0 {
            return Err("stalker rushRange must be above 0".into());
        }
        if !(0.0..=180.0).contains(&self.seen_cone_deg) {
            return Err("stalker seenConeDeg must be between 0 and 180".into());
        }
        if !(1..=10).contains(&self.max_alive) {
            return Err("stalker maxAlive must be between 1 and 10".into());
        }
        Ok(())
    }
}

/// What the stalker does this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StalkerStep {
    /// True when it charges at the player.
    pub rush: bool,
    /// Speed to move at this frame (0 when frozen).
    pub speed: f32,
}

/// Decides one frame of stalker movement.
///
/// `to_player_xz` is the flat vector from the stalker to the player, `player_forward_xz` the player's
/// flat facing, and `dist` the horizontal distance. Close range always rushes; otherwise the stalker
/// freezes while the player's view cone covers it, and creeps while it does not.
pub fn stalker_step(
    cfg: &StalkerConfig,
    to_player_xz: Vec2,
    player_forward_xz: Vec2,
    dist: f32,
) -> StalkerStep {
    if dist <= cfg.rush_range {
        return StalkerStep { rush: true, speed: cfg.rush_speed };
    }
    if is_seen(cfg, to_player_xz, player_forward_xz) {
        return StalkerStep { rush: false, speed: 0.0 };
    }
    StalkerStep { rush: false, speed: cfg.sneak_speed }
}

/// True when the player's facing points at the stalker within the cone. Zero vectors count as unseen.
fn is_seen(cfg: &StalkerConfig, to_player_xz: Vec2, player_forward_xz: Vec2) -> bool {
    let to_stalker = -to_player_xz.normalize_or_zero();
    let forward = player_forward_xz.normalize_or_zero();
    if to_stalker == Vec2::ZERO || forward == Vec2::ZERO {
        return false;
    }
    let cos_angle = to_stalker.dot(forward).clamp(-1.0, 1.0);
    cos_angle.acos().to_degrees() < cfg.seen_cone_deg
}

/// True when another stalker may appear: only at night, and only while under the cap.
pub fn may_spawn(alive: usize, max_alive: usize, is_night: bool) -> bool {
    is_night && alive < max_alive
}
