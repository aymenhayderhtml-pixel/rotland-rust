//! Player medical conditions: bleeding, fracture, infection and food poisoning.

use serde::{Deserialize, Serialize};

use super::config::MedicalConfig;

/// A medical condition the player can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConditionKind {
    Bleeding,
    Fracture,
    Infection,
    FoodPoisoning,
}

impl ConditionKind {
    /// Full name for toasts and the bag screen.
    pub fn label(self) -> &'static str {
        match self {
            Self::Bleeding => "Bleeding",
            Self::Fracture => "Fracture",
            Self::Infection => "Infection",
            Self::FoodPoisoning => "Food poisoning",
        }
    }

    /// Short name for the HUD chips.
    pub fn short(self) -> &'static str {
        match self {
            Self::Bleeding => "BLEED",
            Self::Fracture => "FRACTURE",
            Self::Infection => "INFECT",
            Self::FoodPoisoning => "POISON",
        }
    }

    /// Chip colour (red, orange, green, purple).
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Bleeding => [220, 60, 60],
            Self::Fracture => [230, 160, 60],
            Self::Infection => [120, 200, 90],
            Self::FoodPoisoning => [170, 110, 210],
        }
    }

    /// First-person line shown when the condition starts.
    pub fn started_message(self) -> &'static str {
        match self {
            Self::Bleeding => "You are bleeding",
            Self::Fracture => "Fractured: you move slower",
            Self::Infection => "An infection set in",
            Self::FoodPoisoning => "Food poisoning",
        }
    }
}

/// Something that happened to the player's medical state.
#[derive(Clone, Debug, PartialEq)]
pub enum MedicalEvent {
    /// A condition just started (or got worse from nothing).
    Started(ConditionKind),
}

impl MedicalEvent {
    /// Short line for the HUD toast.
    pub fn message(&self) -> String {
        match self {
            Self::Started(kind) => kind.started_message().to_string(),
        }
    }
}

/// One frame of medical upkeep.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MedicalTick {
    /// Health to remove this frame (bleeding).
    pub hp_drain: f32,
    /// A vomit this frame: (hunger, thirst) to take away.
    pub vomit: Option<(f32, f32)>,
}

/// One condition shown on the HUD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActiveCondition {
    pub kind: ConditionKind,
    /// 0..1, drives the little severity bar.
    pub severity: f32,
}

/// What one cure item did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CureOutcome {
    /// Conditions cleared by the item.
    pub treated: Vec<ConditionKind>,
    /// True when the item eased fracture pain.
    pub pain_relief: bool,
}

impl CureOutcome {
    /// True when the item changed nothing.
    pub fn is_empty(&self) -> bool {
        self.treated.is_empty() && !self.pain_relief
    }

    /// Names for the toast, e.g. "Bleeding, Pain".
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = self.treated.iter().map(|k| k.label().to_string()).collect();
        if self.pain_relief {
            parts.push("Pain".to_string());
        }
        parts.join(", ")
    }
}

/// Saved medical conditions and their severity (save key `medical`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MedicalState {
    bleeding: f32,
    fracture: f32,
    infection: f32,
    food_poisoning_secs: f32,
    vomit_timer: f32,
    pain_relief_secs: f32,
    /// xorshift state for the bite / fall / food rolls.
    rng: u64,
}

impl MedicalState {
    /// A healthy state with a deterministic roll seed.
    pub fn new(seed: u64) -> Self {
        Self {
            rng: seed | 1,
            ..Self::default()
        }
    }

    /// Drops every condition (respawn).
    pub fn clear(&mut self) {
        self.bleeding = 0.0;
        self.fracture = 0.0;
        self.infection = 0.0;
        self.food_poisoning_secs = 0.0;
        self.vomit_timer = 0.0;
        self.pain_relief_secs = 0.0;
    }

    pub fn bleeding(&self) -> f32 {
        self.bleeding
    }

    pub fn fracture(&self) -> f32 {
        self.fracture
    }

    pub fn infection(&self) -> f32 {
        self.infection
    }

    pub fn food_poisoning_secs(&self) -> f32 {
        self.food_poisoning_secs
    }

    /// True when the condition is present.
    pub fn has_condition(&self, kind: ConditionKind) -> bool {
        match kind {
            ConditionKind::Bleeding => self.bleeding > 0.0,
            ConditionKind::Fracture => self.fracture > 0.0,
            ConditionKind::Infection => self.infection > 0.0,
            ConditionKind::FoodPoisoning => self.food_poisoning_secs > 0.0,
        }
    }

    /// Severity 0..1 of one condition (seconds left for food poisoning).
    pub fn severity(&self, kind: ConditionKind) -> f32 {
        match kind {
            ConditionKind::Bleeding => self.bleeding,
            ConditionKind::Fracture => self.fracture,
            ConditionKind::Infection => self.infection,
            ConditionKind::FoodPoisoning => self.food_poisoning_secs,
        }
    }

    /// The conditions to show on the HUD, worst first.
    pub fn active(&self, cfg: &MedicalConfig) -> Vec<ActiveCondition> {
        let mut out = Vec::new();
        for kind in [
            ConditionKind::Bleeding,
            ConditionKind::Fracture,
            ConditionKind::Infection,
            ConditionKind::FoodPoisoning,
        ] {
            if !self.has_condition(kind) {
                continue;
            }
            let severity = match kind {
                ConditionKind::FoodPoisoning => (self.food_poisoning_secs
                    / cfg.food_poisoning.duration_sec.max(1.0))
                .clamp(0.0, 1.0),
                _ => self.severity(kind).clamp(0.0, 1.0),
            };
            out.push(ActiveCondition { kind, severity });
        }
        out.sort_by(|a, b| b.severity.total_cmp(&a.severity));
        out
    }

    /// Walk speed multiplier from a fracture (1.0 while painkillers last).
    pub fn move_speed_multiplier(&self, cfg: &MedicalConfig) -> f32 {
        if self.fracture <= 0.0 || self.pain_relief_secs > 0.0 {
            return 1.0;
        }
        let slow = (1.0 - cfg.fracture.move_speed_multiplier) * self.fracture;
        (1.0 - slow).clamp(0.1, 1.0)
    }

    /// Maximum health multiplier from an infection.
    pub fn max_health_multiplier(&self, cfg: &MedicalConfig) -> f32 {
        (1.0 - cfg.infection.max_hp_drop_fraction * self.infection).clamp(0.0, 1.0)
    }

    /// A zombie bite may start bleeding and/or an infection.
    pub fn on_zombie_hit(&mut self, damage: f32, cfg: &MedicalConfig) -> Vec<MedicalEvent> {
        let mut events = Vec::new();
        if damage <= 0.0 {
            return events;
        }
        if self.roll() < cfg.bleeding.bite_chance {
            let was = self.bleeding;
            let add = cfg.bleeding.bite_severity + damage * cfg.bleeding.severity_per_damage;
            self.bleeding = (self.bleeding + add).min(1.0);
            if was <= 0.0 {
                events.push(MedicalEvent::Started(ConditionKind::Bleeding));
            }
        }
        if self.roll() < cfg.infection.bite_chance {
            let was = self.infection;
            let add = cfg.infection.bite_severity + damage * cfg.infection.severity_per_damage;
            self.infection = (self.infection + add).min(1.0);
            if was <= 0.0 {
                events.push(MedicalEvent::Started(ConditionKind::Infection));
            }
        }
        events
    }

    /// A hard landing may break a bone.
    pub fn on_fall(&mut self, impact_speed: f32, cfg: &MedicalConfig) -> Vec<MedicalEvent> {
        let mut events = Vec::new();
        let f = &cfg.fracture;
        if impact_speed < f.min_impact_speed {
            return events;
        }
        let span = (f.full_impact_speed - f.min_impact_speed).max(1.0);
        let t = ((impact_speed - f.min_impact_speed) / span).clamp(0.0, 1.0);
        if self.roll() < f.fall_chance * t {
            let was = self.fracture;
            self.fracture = self.fracture.max(f.severity_floor.max(t));
            if was <= 0.0 {
                events.push(MedicalEvent::Started(ConditionKind::Fracture));
            }
        }
        events
    }

    /// Raw or spoiled food may cause food poisoning.
    pub fn on_food(&mut self, item_id: &str, cfg: &MedicalConfig) -> Vec<MedicalEvent> {
        let fp = &cfg.food_poisoning;
        let chance = if fp.is_spoiled(item_id) {
            fp.spoiled_chance
        } else if fp.is_raw(item_id) {
            fp.raw_chance
        } else {
            return Vec::new();
        };
        if self.roll() >= chance {
            return Vec::new();
        }
        self.food_poisoning_secs = self.food_poisoning_secs.max(fp.duration_sec);
        self.vomit_timer = self.vomit_timer.max(fp.vomit_interval_sec);
        vec![MedicalEvent::Started(ConditionKind::FoodPoisoning)]
    }

    /// Per-frame upkeep: bleeding drains health, infection grows, poisoning vomits.
    pub fn update(&mut self, dt: f32, cfg: &MedicalConfig) -> MedicalTick {
        let mut tick = MedicalTick::default();
        if dt <= 0.0 || !dt.is_finite() {
            return tick;
        }
        tick.hp_drain = cfg.bleeding.hp_drain_per_sec * self.bleeding * dt;
        if self.infection > 0.0 {
            self.infection = (self.infection + cfg.infection.growth_per_sec * dt).min(1.0);
        }
        self.pain_relief_secs = (self.pain_relief_secs - dt).max(0.0);
        if self.food_poisoning_secs > 0.0 {
            self.food_poisoning_secs = (self.food_poisoning_secs - dt).max(0.0);
            self.vomit_timer -= dt;
            if self.vomit_timer <= 0.0 {
                let fp = &cfg.food_poisoning;
                self.vomit_timer = fp.vomit_interval_sec.max(0.1);
                tick.vomit = Some((fp.vomit_hunger, fp.vomit_thirst));
            }
            if self.food_poisoning_secs <= 0.0 {
                self.vomit_timer = 0.0;
            }
        }
        tick
    }

    /// Whether a cure item would change anything right now.
    pub fn cure_would_help(&self, item_id: &str, cfg: &MedicalConfig) -> bool {
        let Some(cure) = cfg.cure_for(item_id) else {
            return false;
        };
        cure.treats.iter().any(|kind| self.has_condition(*kind))
            || (cure.pain_relief_sec > 0.0 && self.fracture > 0.0)
    }

    /// Applies a cure item's effect (the caller removes the item).
    pub fn apply_cure(&mut self, item_id: &str, cfg: &MedicalConfig) -> CureOutcome {
        let Some(cure) = cfg.cure_for(item_id) else {
            return CureOutcome::default();
        };
        let mut out = CureOutcome::default();
        for kind in &cure.treats {
            if self.has_condition(*kind) {
                self.clear_condition(*kind);
                out.treated.push(*kind);
            }
        }
        if cure.pain_relief_sec > 0.0 && self.fracture > 0.0 {
            self.pain_relief_secs = self.pain_relief_secs.max(cure.pain_relief_sec);
            out.pain_relief = true;
        }
        out
    }

    fn clear_condition(&mut self, kind: ConditionKind) {
        match kind {
            ConditionKind::Bleeding => self.bleeding = 0.0,
            ConditionKind::Fracture => self.fracture = 0.0,
            ConditionKind::Infection => self.infection = 0.0,
            ConditionKind::FoodPoisoning => {
                self.food_poisoning_secs = 0.0;
                self.vomit_timer = 0.0;
            }
        }
    }

    /// Deterministic 0..1 roll (xorshift64*).
    fn roll(&mut self) -> f32 {
        if self.rng == 0 {
            self.rng = 0x9E37_79B9_7F4A_7C15;
        }
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        let v = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((v >> 40) as f32) / ((1u64 << 24) as f32)
    }
}
