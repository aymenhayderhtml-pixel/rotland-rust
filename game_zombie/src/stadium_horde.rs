//! Stadium horde timetable (R45): a pure count of virtual members that sit on the pitch by day,
//! leave through the four gates at night and walk back in at dawn. No randomness here.
//! Numbers come from `data/stadium_horde.json`.

use serde::{Deserialize, Serialize};

/// Hours in the game day (the clock runs 0..24).
const DAY_HOURS: f32 = 24.0; // new: DECISIONS 2026-11-28

/// Config from `data/stadium_horde.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StadiumHordeConfig {
    #[serde(rename = "_why", default)]
    pub why: Option<String>,
    /// Virtual members in the horde.
    pub total: usize,
    /// Hour the horde is back on the pitch for the day.
    pub inside_hour: f32,
    /// Hour the horde starts leaving through the gates.
    pub leave_start_hour: f32,
    /// Hour the last member is out.
    pub outside_hour: f32,
    /// Hour the horde starts walking back in.
    pub return_start_hour: f32,
    /// Members within this many metres of the player become real zombies.
    pub active_radius_m: f32,
    /// Real zombies beyond this many metres may be removed (unless chasing).
    pub despawn_radius_m: f32,
    /// Outside members walk to a point this many metres from their gate.
    pub roam_radius_m: f32,
    /// A walker this close to its roam point picks a new one.
    pub roam_arrive_m: f32,
}

impl StadiumHordeConfig {
    /// Parses and checks the config. Returns a readable error when a rule is broken.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/stadium_horde.json` through the repo path helper.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/stadium_horde.json");
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        if self.total < 1 {
            return Err("stadium horde total must be at least 1".into());
        }
        for (name, hour) in [
            ("insideHour", self.inside_hour),
            ("leaveStartHour", self.leave_start_hour),
            ("outsideHour", self.outside_hour),
            ("returnStartHour", self.return_start_hour),
        ] {
            if !(0.0..DAY_HOURS).contains(&hour) {
                return Err(format!("{name} must be in [0, 24), got {hour}"));
            }
        }
        if !(self.inside_hour < self.leave_start_hour && self.leave_start_hour < self.outside_hour) {
            return Err("stadium horde hours must run inside < leaveStart < outside".into());
        }
        if self.return_start_hour >= self.inside_hour {
            return Err("stadium horde returnStart must be before inside".into());
        }
        if self.active_radius_m <= 0.0 {
            return Err("stadium horde activeRadiusM must be above 0".into());
        }
        if self.despawn_radius_m < self.active_radius_m {
            return Err("stadium horde despawnRadiusM must be at least activeRadiusM".into());
        }
        Ok(())
    }
}

/// Where the horde is in its day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HordePhase {
    Inside,
    Leaving,
    Outside,
    Returning,
}

/// How many virtual members are on the pitch and how many are out on the streets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HordeSplit {
    pub inside: usize,
    pub outside: usize,
}

/// Wraps an hour into `[0, 24)`.
fn wrap_hour(hour: f32) -> f32 {
    hour.rem_euclid(DAY_HOURS)
}

/// Phase of the horde at `hour` (game clock, wraps past 24).
pub fn phase_at(hour: f32, cfg: &StadiumHordeConfig) -> HordePhase {
    let h = wrap_hour(hour);
    if h >= cfg.leave_start_hour && h < cfg.outside_hour {
        HordePhase::Leaving
    } else if h >= cfg.outside_hour || h < cfg.return_start_hour {
        HordePhase::Outside
    } else if h >= cfg.return_start_hour && h < cfg.inside_hour {
        HordePhase::Returning
    } else {
        HordePhase::Inside
    }
}

/// Splits `total` into inside and outside counts at `hour`. Always `inside + outside == total`.
pub fn split_counts(hour: f32, cfg: &StadiumHordeConfig) -> HordeSplit {
    let h = wrap_hour(hour);
    let total = cfg.total;
    let outside = match phase_at(hour, cfg) {
        HordePhase::Inside => 0,
        HordePhase::Outside => total,
        HordePhase::Leaving => {
            let t = (h - cfg.leave_start_hour) / (cfg.outside_hour - cfg.leave_start_hour);
            clamp_count((total as f32 * t).round(), total)
        }
        HordePhase::Returning => {
            let t = (h - cfg.return_start_hour) / (cfg.inside_hour - cfg.return_start_hour);
            let inside = clamp_count((total as f32 * t).round(), total);
            total - inside
        }
    };
    HordeSplit {
        inside: total - outside,
        outside,
    }
}

/// Clamps a rounded count to `0..=total`.
fn clamp_count(value: f32, total: usize) -> usize {
    (value.max(0.0) as usize).min(total)
}

/// Gate index (0..gates) for a member. Members are dealt to gates in turn. With no gates, 0.
pub fn gate_for_member(member: usize, gates: usize) -> usize {
    if gates == 0 { 0 } else { member % gates }
}

/// True when a member this far from the player should become a real zombie.
pub fn wants_real(dist_m: f32, cfg: &StadiumHordeConfig) -> bool {
    dist_m <= cfg.active_radius_m
}

/// Next roam point for an outside member: `roam_radius_m` out from `gate`, away from the stadium
/// `centre`, turned by `unit` (0..1) across a half circle of +-90 degrees.
pub fn roam_point(gate: glam::Vec2, centre: glam::Vec2, unit: f32, cfg: &StadiumHordeConfig) -> glam::Vec2 {
    let out = (gate - centre).normalize_or_zero();
    let out = if out == glam::Vec2::ZERO { glam::Vec2::Y } else { out };
    let base = out.y.atan2(out.x);
    let angle = base + (unit.clamp(0.0, 1.0) * 2.0 - 1.0) * std::f32::consts::FRAC_PI_2;
    gate + glam::Vec2::new(angle.cos(), angle.sin()) * cfg.roam_radius_m
}

/// True when a real horde zombie may be removed: never while it is chasing.
pub fn may_despawn(dist_m: f32, chasing: bool, cfg: &StadiumHordeConfig) -> bool {
    !chasing && dist_m > cfg.despawn_radius_m
}
