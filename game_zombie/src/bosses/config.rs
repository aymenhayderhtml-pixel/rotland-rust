//! Boss zombie numbers, read from `data/bosses.json` (V10 Z4).

use std::error::Error;
use std::path::Path;

use serde::Deserialize;

/// How a boss takes hits. Multipliers apply to the damage of one hit.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct BossArmor {
    /// Normal (non armor-piercing) hit from the front.
    pub plain_front_mult: f32,
    /// Normal hit from behind the boss.
    pub back_mult: f32,
    /// Armor-piercing round, from any side.
    pub ap_mult: f32,
}

impl Default for BossArmor {
    fn default() -> Self {
        Self { plain_front_mult: 1.0, back_mult: 1.0, ap_mult: 1.0 }
    }
}

/// One health phase. The phase is the last one whose `below_frac` is at least the health fraction.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct BossPhase {
    pub below_frac: f32,
    pub speed_mult: f32,
    pub damage_mult: f32,
    /// Ability names active in this phase: "charge", "stomp", "scream", "heal", "burrow".
    pub abilities: Vec<String>,
}

impl Default for BossPhase {
    fn default() -> Self {
        Self { below_frac: 1.0, speed_mult: 1.0, damage_mult: 1.0, abilities: Vec::new() }
    }
}

/// Ability tuning numbers. Every field has a default so each boss only sets what it uses.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct BossAbilities {
    pub charge_min_m: f32,
    pub charge_max_m: f32,
    pub charge_speed: f32,
    pub charge_damage: f32,
    pub charge_cooldown_s: f32,
    pub stomp_radius_m: f32,
    pub stomp_damage: f32,
    pub burrow_seconds: f32,
    pub scream_cooldown_s: f32,
    pub scream_call_count: u32,
    pub scream_radius_m: f32,
    pub heal_radius_m: f32,
    pub heal_per_s: f32,
}

impl Default for BossAbilities {
    fn default() -> Self {
        Self {
            charge_min_m: 6.0,
            charge_max_m: 20.0,
            charge_speed: 8.0,
            charge_damage: 40.0,
            charge_cooldown_s: 8.0,
            stomp_radius_m: 4.0,
            stomp_damage: 25.0,
            burrow_seconds: 2.5,
            scream_cooldown_s: 12.0,
            scream_call_count: 6,
            scream_radius_m: 40.0,
            heal_radius_m: 12.0,
            heal_per_s: 8.0,
        }
    }
}

/// One boss: where it lives, what it looks like, and its phases.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct BossDef {
    pub id: String,
    /// The place it guards: "stadium", "mine", "hospital" or "bunker".
    pub place: String,
    pub name: String,
    /// zombies.json type whose model and stats it reuses.
    pub base_kind: String,
    pub scale: f32,
    pub tint: [f32; 3],
    pub max_health: f32,
    #[serde(default)]
    pub armor: BossArmor,
    pub phases: Vec<BossPhase>,
    #[serde(default)]
    pub ability: BossAbilities,
    pub unique_item: String,
    pub journal_id: String,
}

/// The whole of `data/bosses.json`.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct BossConfig {
    pub bosses: Vec<BossDef>,
}

impl BossConfig {
    /// Parses and validates the JSON text.
    pub fn from_json(text: &str) -> Result<Self, Box<dyn Error>> {
        let cfg: Self = serde_json::from_str(text)?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/bosses.json` from a file path.
    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        Self::from_json(&std::fs::read_to_string(path)?)
    }

    /// Loads `data/bosses.json` from the repo.
    pub fn load_default() -> Result<Self, Box<dyn Error>> {
        Self::load(&paths::repo_path("data/bosses.json"))
    }

    /// The boss guarding `place`, if any.
    pub fn for_place(&self, place: &str) -> Option<&BossDef> {
        self.bosses.iter().find(|b| b.place == place)
    }

    /// The boss with this id, if any.
    pub fn by_id(&self, id: &str) -> Option<&BossDef> {
        self.bosses.iter().find(|b| b.id == id)
    }

    /// Checks ids are unique, health is positive, and phases start at 1.0 and fall in order.
    pub fn validate(&self) -> Result<(), String> {
        for (i, b) in self.bosses.iter().enumerate() {
            if self.bosses[..i].iter().any(|o| o.id == b.id) {
                return Err(format!("duplicate boss id {}", b.id));
            }
            if b.max_health <= 0.0 {
                return Err(format!("boss {} needs max_health > 0", b.id));
            }
            let first = b.phases.first().ok_or_else(|| format!("boss {} has no phases", b.id))?;
            if (first.below_frac - 1.0).abs() > 1e-6 {
                return Err(format!("boss {} first phase must have below_frac 1.0", b.id));
            }
            if b.phases.windows(2).any(|w| w[1].below_frac >= w[0].below_frac) {
                return Err(format!("boss {} phases must fall in order", b.id));
            }
        }
        Ok(())
    }
}
