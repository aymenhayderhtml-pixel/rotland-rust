//! Numbers for the armed raiders (`data/raiders.json`). Rules live in `ai` and `squad`.

use std::path::Path;

use serde::{Deserialize, Serialize};

fn one_u32() -> u32 {
    1 // data: raiders.json loot min/max
}

fn one_f32() -> f32 {
    1.0 // data: raiders.json loot chance
}

/// One possible item a dead raider drops.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LootEntry {
    pub item: String,
    #[serde(default = "one_u32")]
    pub min: u32,
    #[serde(default = "one_u32")]
    pub max: u32,
    #[serde(default = "one_f32")]
    pub chance: f32,
}

/// Every raider number. Loaded from `data/raiders.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RaiderConfig {
    /// Most raiders alive at once (dead bodies do not count).
    pub max_active: usize,
    pub group_min: usize,
    pub group_max: usize,
    /// How loosely a group stands around its spawn point.
    pub group_spread_m: f32,
    /// Average walk between road checkpoints.
    pub checkpoint_spacing_m: f32,
    /// Share of checkpoints that get a group.
    pub checkpoint_chance: f32,
    pub spawn_radius_m: f32,
    /// No group spawns closer than this to the player.
    pub min_spawn_distance_m: f32,
    pub despawn_radius_m: f32,
    /// Seconds before a wiped group may come back at the same spot.
    pub respawn_seconds: f32,
    pub roam_interval_s: f32,
    pub roam_chance: f32,
    pub roam_min_m: f32,
    pub roam_max_m: f32,
    pub patrol_radius_m: f32,
    pub patrol_speed_mps: f32,
    pub chase_speed_mps: f32,
    pub patrol_pause_min_s: f32,
    pub patrol_pause_max_s: f32,
    pub sight_range_m: f32,
    /// Full cone width they look in, degrees.
    pub sight_front_deg: f32,
    /// The stealth visibility is clamped to this before it scales sight.
    pub min_visibility: f32,
    pub alert_seconds: f32,
    pub lose_target_seconds: f32,
    pub fire_range_m: f32,
    pub preferred_range_m: f32,
    pub fire_interval_s: f32,
    pub shot_damage: f32,
    /// Chance one shot at the player hits (lower than the player's gun).
    pub hit_chance: f32,
    pub zombie_hit_chance: f32,
    pub zombie_engage_range_m: f32,
    pub zombie_bite_range_m: f32,
    pub zombie_bite_damage: f32,
    pub zombie_bite_interval_s: f32,
    pub cover_below_health_frac: f32,
    pub cover_seconds: f32,
    pub health: f32,
    /// Seconds a body stays before it is removed.
    pub body_seconds: f32,
    pub body_radius: f32,
    pub eye_height_m: f32,
    pub chest_height_m: f32,
    pub head_height_m: f32,
    pub head_radius_m: f32,
    /// Reputation faction of the raiders.
    pub scrap_raider_faction: String,
    /// Rep the other factions gain when the player kills a raider.
    pub other_rep: i32,
    pub loot: Vec<LootEntry>,
}

impl Default for RaiderConfig {
    fn default() -> Self {
        Self {
            max_active: 10,                                    // data: raiders.json maxActive
            group_min: 3,                                      // data: raiders.json groupMin
            group_max: 6,                                      // data: raiders.json groupMax
            group_spread_m: 4.0,                               // data: raiders.json groupSpreadM
            checkpoint_spacing_m: 180.0, // data: raiders.json checkpointSpacingM
            checkpoint_chance: 0.45,     // data: raiders.json checkpointChance
            spawn_radius_m: 140.0,       // data: raiders.json spawnRadiusM
            min_spawn_distance_m: 30.0,  // data: raiders.json minSpawnDistanceM
            despawn_radius_m: 190.0,     // data: raiders.json despawnRadiusM
            respawn_seconds: 240.0,      // data: raiders.json respawnSeconds
            roam_interval_s: 40.0,       // data: raiders.json roamIntervalS
            roam_chance: 0.3,            // data: raiders.json roamChance
            roam_min_m: 45.0,            // data: raiders.json roamMinM
            roam_max_m: 85.0,            // data: raiders.json roamMaxM
            patrol_radius_m: 9.0,        // data: raiders.json patrolRadiusM
            patrol_speed_mps: 1.5,       // data: raiders.json patrolSpeedMps
            chase_speed_mps: 4.0,        // data: raiders.json chaseSpeedMps
            patrol_pause_min_s: 1.0,     // data: raiders.json patrolPauseMinS
            patrol_pause_max_s: 4.0,     // data: raiders.json patrolPauseMaxS
            sight_range_m: 36.0,         // data: raiders.json sightRangeM
            sight_front_deg: 150.0,      // data: raiders.json sightFrontDeg
            min_visibility: 0.2,         // data: raiders.json minVisibility
            alert_seconds: 0.8,          // data: raiders.json alertSeconds
            lose_target_seconds: 5.0,    // data: raiders.json loseTargetSeconds
            fire_range_m: 32.0,          // data: raiders.json fireRangeM
            preferred_range_m: 14.0,     // data: raiders.json preferredRangeM
            fire_interval_s: 1.4,        // data: raiders.json fireIntervalS
            shot_damage: 7.0,            // data: raiders.json shotDamage
            hit_chance: 0.35,            // data: raiders.json hitChance
            zombie_hit_chance: 0.6,      // data: raiders.json zombieHitChance
            zombie_engage_range_m: 20.0, // data: raiders.json zombieEngageRangeM
            zombie_bite_range_m: 1.7,    // data: raiders.json zombieBiteRangeM
            zombie_bite_damage: 5.0,     // data: raiders.json zombieBiteDamage
            zombie_bite_interval_s: 1.1, // data: raiders.json zombieBiteIntervalS
            cover_below_health_frac: 0.45, // data: raiders.json coverBelowHealthFrac
            cover_seconds: 3.5,          // data: raiders.json coverSeconds
            health: 60.0,                // data: raiders.json health
            body_seconds: 25.0,          // data: raiders.json bodySeconds
            body_radius: 0.35,           // data: raiders.json bodyRadius
            eye_height_m: 1.55,          // data: raiders.json eyeHeightM
            chest_height_m: 1.2,         // data: raiders.json chestHeightM
            head_height_m: 1.65,         // data: raiders.json headHeightM
            head_radius_m: 0.16,         // data: raiders.json headRadiusM
            scrap_raider_faction: "scrap_raiders".to_string(), // data: factions.json factions
            other_rep: 2,                // data: raiders.json otherRep
            loot: vec![
                LootEntry {
                    item: "pistol_ammo".to_string(),
                    min: 2,
                    max: 6,
                    chance: 0.7,
                }, // data: raiders.json loot
                LootEntry {
                    item: "bandage".to_string(),
                    min: 1,
                    max: 2,
                    chance: 0.5,
                },
                LootEntry {
                    item: "canned_beans".to_string(),
                    min: 1,
                    max: 1,
                    chance: 0.35,
                },
                LootEntry {
                    item: "scrap_metal".to_string(),
                    min: 1,
                    max: 3,
                    chance: 0.6,
                },
                LootEntry {
                    item: "cloth".to_string(),
                    min: 1,
                    max: 2,
                    chance: 0.45,
                },
                LootEntry {
                    item: "gun_parts".to_string(),
                    min: 1,
                    max: 1,
                    chance: 0.12,
                },
                LootEntry {
                    item: "medkit".to_string(),
                    min: 1,
                    max: 1,
                    chance: 0.1,
                },
            ],
        }
    }
}

impl RaiderConfig {
    /// Loads `data/raiders.json` from the repository path.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/raiders.json");
        Self::from_path(&path)
    }

    /// Loads the config from a JSON file at `path`.
    pub fn from_path(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks JSON text.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let cfg: Self =
            serde_json::from_str(json).map_err(|e| format!("invalid raiders.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// True when every number makes sense.
    pub fn validate(&self) -> Result<(), String> {
        if self.max_active == 0 {
            return Err("maxActive must be at least 1".to_string());
        }
        if self.group_min == 0 || self.group_max < self.group_min {
            return Err("groupMin/groupMax must give at least one raider".to_string());
        }
        for (name, value) in [
            ("checkpointSpacingM", self.checkpoint_spacing_m),
            ("spawnRadiusM", self.spawn_radius_m),
            ("despawnRadiusM", self.despawn_radius_m),
            ("sightRangeM", self.sight_range_m),
            ("fireRangeM", self.fire_range_m),
            ("health", self.health),
            ("groupSpreadM", self.group_spread_m),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(format!("{name} must be positive"));
            }
        }
        if self.despawn_radius_m <= self.spawn_radius_m {
            return Err("despawnRadiusM must be larger than spawnRadiusM".to_string());
        }
        if !(0.0..=1.0).contains(&self.hit_chance) || !(0.0..=1.0).contains(&self.zombie_hit_chance)
        {
            return Err("hit chances must be 0..=1".to_string());
        }
        if !(0.0..=1.0).contains(&self.checkpoint_chance) {
            return Err("checkpointChance must be 0..=1".to_string());
        }
        if self.loot.iter().any(|l| l.item.is_empty() || l.min > l.max) {
            return Err("every loot entry needs an item and min <= max".to_string());
        }
        Ok(())
    }
}
