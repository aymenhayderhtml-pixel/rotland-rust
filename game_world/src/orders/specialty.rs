//! Dog training: XP, level, and the specialty gained at level 5.
//!
//! Tracker marks nearby zombies on the compass, Guard bites farther and faster,
//! Packhound carries more.

use glam::Vec3;

use super::config::OrdersConfig;

/// What a trained dog is especially good at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DogSpecialty {
    /// Below the specialty level.
    #[default]
    None,
    /// Shows nearby zombies on the compass.
    Tracker,
    /// Longer, faster bites (pins runners).
    Guard,
    /// Carries more in its pack.
    Packhound,
}

impl DogSpecialty {
    /// The three specialties, in the order a dog is assigned one.
    pub const ALL: [Self; 3] = [Self::Tracker, Self::Guard, Self::Packhound];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Untrained",
            Self::Tracker => "Tracker",
            Self::Guard => "Guard",
            Self::Packhound => "Packhound",
        }
    }

    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "tracker" => Self::Tracker,
            "guard" => Self::Guard,
            "packhound" => Self::Packhound,
            _ => Self::None,
        }
    }

    /// The specialty a dog gets at `level`: none below `dogSpecialtyLevel`, else one of the
    /// three picked by `seed` (the dog id), so the same dog always gets the same one.
    pub fn at_level(level: u32, seed: u64, cfg: &OrdersConfig) -> Self {
        if level < cfg.dog_specialty_level {
            return Self::None;
        }
        Self::ALL[(seed % Self::ALL.len() as u64) as usize]
    }

    /// Tracker: radius of the zombie marks on the compass, or None for other specialties.
    pub fn tracker_radius_m(self, cfg: &OrdersConfig) -> Option<f32> {
        match self {
            Self::Tracker => Some(cfg.dog_tracker_radius_m),
            _ => None,
        }
    }

    /// Guard: extra bite reach in metres.
    pub fn guard_bite_range_bonus_m(self, cfg: &OrdersConfig) -> f32 {
        match self {
            Self::Guard => cfg.dog_guard_range_bonus_m,
            _ => 0.0,
        }
    }

    /// Guard: bite cooldown multiplier (below 1 bites faster).
    pub fn guard_bite_cooldown_factor(self, cfg: &OrdersConfig) -> f32 {
        match self {
            Self::Guard => cfg.dog_guard_cooldown_factor,
            _ => 1.0,
        }
    }

    /// Packhound: extra pack weight in kg.
    pub fn pack_weight_bonus(self, cfg: &OrdersConfig) -> f32 {
        match self {
            Self::Packhound => cfg.dog_pack_weight_bonus,
            _ => 0.0,
        }
    }
}

/// A dog's training: XP, level and specialty. Saved with the dog.
#[derive(Clone, Debug, PartialEq)]
pub struct DogProgress {
    xp: u32,
    level: u32,
    specialty: DogSpecialty,
}

impl Default for DogProgress {
    fn default() -> Self {
        Self::new()
    }
}

impl DogProgress {
    pub fn new() -> Self {
        Self {
            xp: 0,
            level: 1,
            specialty: DogSpecialty::None,
        }
    }

    pub fn xp(&self) -> u32 {
        self.xp
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn specialty(&self) -> DogSpecialty {
        self.specialty
    }

    /// Adds XP. Returns the new specialty when this unlocks one.
    pub fn add_xp(&mut self, amount: u32, seed: u64, cfg: &OrdersConfig) -> Option<DogSpecialty> {
        if amount == 0 || cfg.dog_xp_per_level == 0 {
            return None;
        }
        self.xp = self.xp.saturating_add(amount);
        let level = 1 + self.xp / cfg.dog_xp_per_level;
        self.level = self.level.max(level);
        if self.specialty == DogSpecialty::None && self.level >= cfg.dog_specialty_level {
            let specialty = DogSpecialty::at_level(self.level, seed, cfg);
            self.specialty = specialty;
            return Some(specialty);
        }
        None
    }

    /// Sets the specialty directly (a future choice menu or a save).
    pub fn set_specialty(&mut self, specialty: DogSpecialty) {
        self.specialty = specialty;
    }

    /// XP still needed for the next level.
    pub fn xp_to_next(&self, cfg: &OrdersConfig) -> u32 {
        let per = cfg.dog_xp_per_level.max(1);
        per - self.xp % per
    }

    /// Save shape: `{"xp", "level", "specialty"}`.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "xp": self.xp,
            "level": self.level,
            "specialty": self.specialty.label(),
        })
    }

    /// Reads the save shape, tolerating missing or old fields.
    pub fn from_json(value: Option<&serde_json::Value>) -> Self {
        let mut out = Self::new();
        let Some(v) = value else { return out };
        out.xp = v.get("xp").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
        out.level = v
            .get("level")
            .and_then(|x| x.as_u64())
            .unwrap_or(1)
            .max(1) as u32;
        out.set_specialty(DogSpecialty::from_str_loose(
            v.get("specialty").and_then(|x| x.as_str()).unwrap_or("none"),
        ));
        out
    }
}

/// Live zombies within `radius` of the player, nearest first, at most `max` marks.
pub fn tracker_marks(
    player: Vec3,
    zombies: &[(u64, Vec3, bool)],
    radius: f32,
    max: usize,
) -> Vec<(u64, Vec3)> {
    let mut found: Vec<(u64, Vec3, f32)> = Vec::new();
    for &(id, pos, dead) in zombies {
        if dead || !pos.is_finite() {
            continue;
        }
        let d = Vec3::new(pos.x - player.x, 0.0, pos.z - player.z).length();
        if d <= radius {
            found.push((id, pos, d));
        }
    }
    found.sort_by(|a, b| a.2.total_cmp(&b.2));
    found.truncate(max);
    found.into_iter().map(|(id, pos, _)| (id, pos)).collect()
}
