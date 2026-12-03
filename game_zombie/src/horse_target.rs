//! Zombie target rule for the owned horse (R53 danger): which one a zombie goes for, and how fast
//! a zombie hurts a horse. Pure functions only; the brain and the horse health live elsewhere.
//! Numbers come from `data/horse_targeting.json`.

use serde::{Deserialize, Serialize};

/// Config from `data/horse_targeting.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TargetConfig {
    #[serde(rename = "_why", default)]
    pub why: Option<String>,
    /// A zombie this close (planar metres) to the owned horse may go for it.
    pub aggro_range_m: f32,
    /// A zombie this close (planar metres) to the horse can hit it.
    pub hit_range_m: f32,
    /// Shortest attack cooldown used to turn a zombie hit into damage per second.
    pub min_attack_cooldown_sec: f32,
    /// Zombies ignore wild horses. Flag only in R53: no code path reads it yet.
    pub wild_horses_ignored: bool,
}

impl Default for TargetConfig {
    fn default() -> Self {
        Self {
            why: None,
            aggro_range_m: 15.0,
            hit_range_m: 2.0,
            min_attack_cooldown_sec: 0.1,
            wild_horses_ignored: true,
        }
    }
}

impl TargetConfig {
    /// Parses the config from JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    /// Loads `data/horse_targeting.json` through the repo path helper.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse_targeting.json");
        let text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        Self::from_json(&text)
    }
}

/// Who a zombie goes for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZombieTarget {
    Player,
    Horse,
}

fn planar_dist_sq(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dz = a[1] - b[1];
    dx * dx + dz * dz
}

/// `Horse` only when the horse is not in camp, it is within `aggro_range_m` of the zombie,
/// and it is strictly nearer to the zombie than the player is. Otherwise `Player`.
pub fn pick_target(
    zombie_xz: [f32; 2],
    horse_xz: [f32; 2],
    player_xz: [f32; 2],
    horse_in_camp: bool,
    cfg: &TargetConfig,
) -> ZombieTarget {
    if horse_in_camp {
        return ZombieTarget::Player;
    }
    let horse_sq = planar_dist_sq(zombie_xz, horse_xz);
    let aggro = cfg.aggro_range_m;
    if horse_sq > aggro * aggro {
        return ZombieTarget::Player;
    }
    if horse_sq < planar_dist_sq(zombie_xz, player_xz) {
        ZombieTarget::Horse
    } else {
        ZombieTarget::Player
    }
}

/// True when the zombie is within `hit_range_m` (planar) of the horse.
pub fn in_hit_reach(zombie_xz: [f32; 2], horse_xz: [f32; 2], cfg: &TargetConfig) -> bool {
    let reach = cfg.hit_range_m;
    planar_dist_sq(zombie_xz, horse_xz) <= reach * reach
}

/// Damage per second a zombie does to a horse: `attack_damage / max(attack_cooldown, min_cooldown)`.
/// The same formula the teammate pass uses. Negative damage gives 0.
pub fn horse_hit_per_second(attack_damage: f32, attack_cooldown: f32, min_cooldown: f32) -> f32 {
    if attack_damage <= 0.0 {
        return 0.0;
    }
    attack_damage / attack_cooldown.max(min_cooldown)
}
