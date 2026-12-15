use std::collections::HashMap;
use std::sync::Arc;

use crate::skills::def::SkillDef;
use crate::skills::perks::{PerkDef, PerkRegistry};
use crate::skills::registry::SkillRegistry;

/// Current level and partial XP inside the level for one skill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkillProgress {
    pub level: u32,
    pub xp: f32,
}

impl Default for SkillProgress {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0.0,
        }
    }
}

/// The player's skill progression, perks, book XP boosts, and stat bonuses.
/// Saved under the save id "skills".
#[derive(Clone, Debug)]
pub struct SkillSystem {
    registry: Arc<SkillRegistry>,
    perks: Arc<PerkRegistry>,
    skills: HashMap<String, SkillProgress>,
    picked_perks: HashMap<String, HashMap<u32, String>>,
    xp_boosts: HashMap<String, f32>,
    /// Temporary XP multiplier on every add (the Rested comfort buff, V10 S4); 1.0 off.
    xp_multiplier: f32,
    /// Permanent legacy boon XP bonus as a fraction (0.05 = +5%); 0.0 off.
    legacy_xp_bonus: f32,
}

impl SkillSystem {
    pub const SAVE_ID: &'static str = "skills";

    /// Creates a fresh skill system with all skills at level 1 and 0 XP.
    pub fn new(registry: Arc<SkillRegistry>) -> Self {
        Self::with_perks(registry, PerkRegistry::shared())
    }

    /// Creates a skill system with an explicit perk registry (useful in unit tests).
    pub fn with_perks(registry: Arc<SkillRegistry>, perks: Arc<PerkRegistry>) -> Self {
        let mut skills = HashMap::new();
        for def in registry.all() {
            skills.insert(def.id.clone(), SkillProgress::default());
        }
        Self {
            registry,
            perks,
            skills,
            picked_perks: HashMap::new(),
            xp_boosts: HashMap::new(),
            xp_multiplier: 1.0,
            legacy_xp_bonus: 0.0,
        }
    }

    /// Loads SkillRegistry and PerkRegistry from repo and initializes all skills.
    pub fn from_repo() -> Result<Self, Box<dyn std::error::Error>> {
        let registry = SkillRegistry::from_repo()?;
        let perks = PerkRegistry::from_repo()
            .map(Arc::new)
            .unwrap_or_else(|_| PerkRegistry::shared());
        Ok(Self::with_perks(Arc::new(registry), perks))
    }

    pub fn registry(&self) -> &SkillRegistry {
        &self.registry
    }

    /// Perk definitions and XP reward tuning.
    pub fn perks(&self) -> &PerkRegistry {
        &self.perks
    }

    /// Returns the perk id chosen for `(skill_id, tier_level)`, if any.
    pub fn picked_perk(&self, skill_id: &str, tier_level: u32) -> Option<&str> {
        self.picked_perks
            .get(skill_id)
            .and_then(|tiers| tiers.get(&tier_level))
            .map(String::as_str)
    }

    /// True if `perk_id` is unlocked, unpicked at `tier_level`, and valid for `skill_id`.
    pub fn can_pick_perk(&self, skill_id: &str, tier_level: u32, perk_id: &str) -> bool {
        self.registry.contains(skill_id)
            && self.get_level(skill_id) >= tier_level
            && self.picked_perk(skill_id, tier_level).is_none()
            && self.perks.get_perk(skill_id, tier_level, perk_id).is_some()
    }

    /// Picks `perk_id` at milestone `tier_level` for `skill_id`.
    pub fn pick_perk(
        &mut self,
        skill_id: &str,
        tier_level: u32,
        perk_id: &str,
    ) -> Result<&PerkDef, String> {
        if !self.registry.contains(skill_id) {
            return Err(format!("Unknown skill '{skill_id}'"));
        }
        if self.get_level(skill_id) < tier_level {
            return Err(format!("Requires level {tier_level}"));
        }
        if self.picked_perk(skill_id, tier_level).is_some() {
            return Err(format!("Level {tier_level} perk already chosen"));
        }
        if self.perks.get_perk(skill_id, tier_level, perk_id).is_none() {
            return Err(format!("Invalid perk '{perk_id}' for {skill_id} level {tier_level}"));
        }
        self.picked_perks
            .entry(skill_id.to_string())
            .or_default()
            .insert(tier_level, perk_id.to_string());
        self.perks
            .get_perk(skill_id, tier_level, perk_id)
            .ok_or_else(|| "Perk lookup failed".to_string())
    }

    /// Number of unlocked perk tiers for `skill_id` that still need a choice.
    pub fn pending_perk_count(&self, skill_id: &str) -> usize {
        let level = self.get_level(skill_id);
        self.perks
            .tiers_for(skill_id)
            .iter()
            .filter(|t| level >= t.level && self.picked_perk(skill_id, t.level).is_none())
            .count()
    }

    /// Total number of unpicked unlocked perks across all skills.
    pub fn total_pending_perks(&self) -> usize {
        self.registry
            .all()
            .iter()
            .map(|d| self.pending_perk_count(&d.id))
            .sum()
    }

    /// Permanent XP multiplier bonus from skill books for `skill_id` (e.g. 0.25 = +25% XP).
    pub fn xp_boost(&self, skill_id: &str) -> f32 {
        self.xp_boosts.get(skill_id).copied().unwrap_or(0.0)
    }

    /// Applies a skill book's permanent XP boost to `skill_id`, up to the configured cap.
    pub fn apply_skill_book(&mut self, skill_id: &str, boost: f32) -> Result<f32, String> {
        if !self.registry.contains(skill_id) {
            return Err(format!("Unknown skill '{skill_id}'"));
        }
        if !boost.is_finite() || boost <= 0.0 {
            return Err("Invalid skill book boost".to_string());
        }
        let max_boost = self.perks.xp_rewards().max_book_xp_boost.max(0.0);
        let current = self.xp_boost(skill_id);
        if current >= max_boost - 1e-5 {
            return Err("Already at maximum XP boost for this skill".to_string());
        }
        let next = (current + boost).min(max_boost);
        self.xp_boosts.insert(skill_id.to_string(), next);
        Ok(next)
    }

    /// Temporary XP multiplier applied to every add (the Rested comfort buff). 1.0 turns it off.
    pub fn set_xp_multiplier(&mut self, multiplier: f32) {
        self.xp_multiplier = if multiplier.is_finite() { multiplier.max(0.0) } else { 1.0 };
    }

    /// The temporary XP multiplier in force (1.0 when nothing is active).
    pub fn xp_multiplier(&self) -> f32 {
        self.xp_multiplier
    }

    /// Sets the permanent legacy XP bonus as a fraction (0.05 = +5%).
    pub fn set_legacy_xp_bonus(&mut self, bonus: f32) {
        self.legacy_xp_bonus = if bonus.is_finite() { bonus.max(0.0) } else { 0.0 };
    }

    /// The permanent legacy XP bonus in force (0.0 when none).
    pub fn legacy_xp_bonus(&self) -> f32 {
        self.legacy_xp_bonus
    }

    /// Current level of a skill (starts at 1). Returns 1 if unknown.
    // Godot: SkillSystem.cs GetLevel
    pub fn get_level(&self, id: &str) -> u32 {
        self.skills.get(id).map_or(1, |p| p.level)
    }

    /// XP earned inside the current level. Returns 0.0 if unknown.
    // Godot: SkillSystem.cs GetXp
    pub fn get_xp(&self, id: &str) -> f32 {
        self.skills.get(id).map_or(0.0, |p| p.xp)
    }

    /// XP still needed to reach the next level. Returns 0 at or above max level.
    // Godot: SkillSystem.cs GetXpToNext
    pub fn get_xp_to_next(&self, id: &str) -> u32 {
        let Some(def) = self.registry.get(id) else {
            return 0;
        };
        let level = self.get_level(id);
        if level >= def.max_level {
            0
        } else {
            def.xp_to_next(level)
        }
    }

    /// Sum over all skills of (bonus per level) * (level - 1), plus all chosen perk bonuses.
    /// Zero when every skill is at level 1 and no perks are picked.
    // Godot: SkillSystem.cs GetBonus
    pub fn get_bonus(&self, stat: &str) -> f32 {
        let mut total = 0.0;
        for def in self.registry.all() {
            if let Some(&per_level) = def.bonus_per_level.get(stat) {
                let level = self.get_level(&def.id);
                if level > 1 {
                    total += per_level * ((level - 1) as f32);
                }
            }
        }
        for (skill_id, tiers) in &self.picked_perks {
            for (&tier_level, perk_id) in tiers {
                if let Some(perk) = self.perks.get_perk(skill_id, tier_level, perk_id)
                    && let Some(&bonus) = perk.bonuses.get(stat)
                {
                    total += bonus;
                }
            }
        }
        total
    }

    /// Adds XP (scaled by any active skill-book XP boost) and handles level-ups.
    /// Excess XP beyond max level is discarded. Returns (granted_xp, list_of_new_levels).
    // Godot: SkillSystem.cs AddXp
    pub fn add_xp(&mut self, id: &str, amount: f32) -> (f32, Vec<u32>) {
        if amount <= 0.0 || !amount.is_finite() {
            return (0.0, Vec::new());
        }
        let Some(def) = self.registry.get(id).cloned() else {
            return (0.0, Vec::new());
        };

        let boosted = amount * (1.0 + self.xp_boost(id) + self.legacy_xp_bonus) * self.xp_multiplier;
        let progress = self.skills.entry(id.to_string()).or_default();
        let left_to_max = Self::xp_left_to_max(&def, progress);
        let granted = boosted.min(left_to_max);
        if granted <= 0.0 {
            return (0.0, Vec::new());
        }

        progress.xp += granted;
        let mut new_levels = Vec::new();

        while progress.level < def.max_level && progress.xp >= def.xp_to_next(progress.level) as f32 {
            progress.xp -= def.xp_to_next(progress.level) as f32;
            progress.level += 1;
            new_levels.push(progress.level);
        }

        if progress.level >= def.max_level {
            progress.xp = 0.0;
        }

        (granted, new_levels)
    }

    /// XP from current progress to max level.
    // Godot: SkillSystem.cs XpLeftToMax
    fn xp_left_to_max(def: &SkillDef, progress: &SkillProgress) -> f32 {
        let mut left = -progress.xp;
        for level in progress.level..def.max_level {
            left += def.xp_to_next(level) as f32;
        }
        left
    }

    /// Saves each skill as `{ "level": int, "xp": float }`, plus optional `_perks` and `_xp_boosts`.
    // Godot: SkillSystem.cs Save
    pub fn to_save(&self) -> serde_json::Value {
        let mut map = serde_json::Map::new();
        for (id, progress) in &self.skills {
            map.insert(
                id.clone(),
                serde_json::json!({
                    "level": progress.level,
                    "xp": progress.xp,
                }),
            );
        }
        if !self.picked_perks.is_empty() {
            let mut perks_map = serde_json::Map::new();
            for (skill_id, tiers) in &self.picked_perks {
                let mut tier_map = serde_json::Map::new();
                for (tier, perk_id) in tiers {
                    tier_map.insert(tier.to_string(), serde_json::json!(perk_id));
                }
                if !tier_map.is_empty() {
                    perks_map.insert(skill_id.clone(), serde_json::Value::Object(tier_map));
                }
            }
            if !perks_map.is_empty() {
                map.insert("_perks".to_string(), serde_json::Value::Object(perks_map));
            }
        }
        if self.legacy_xp_bonus > 0.0 {
            map.insert("_legacy_xp_bonus".to_string(), serde_json::json!(self.legacy_xp_bonus));
        }
        if !self.xp_boosts.is_empty() {
            let mut boosts_map = serde_json::Map::new();
            for (skill_id, boost) in &self.xp_boosts {
                if *boost > 0.0 {
                    boosts_map.insert(skill_id.clone(), serde_json::json!(boost));
                }
            }
            if !boosts_map.is_empty() {
                map.insert("_xp_boosts".to_string(), serde_json::Value::Object(boosts_map));
            }
        }
        serde_json::Value::Object(map)
    }

    /// Loads saved skills, perks, and book XP boosts. Unknown ids are ignored and values clamped.
    // Godot: SkillSystem.cs Load
    pub fn from_save(&mut self, data: &serde_json::Value) {
        let Some(obj) = data.as_object() else {
            return;
        };

        for (key, val) in obj {
            let Some(def) = self.registry.get(key) else {
                continue;
            };
            let Some(fields) = val.as_object() else {
                continue;
            };

            let level_val = fields
                .get("level")
                .and_then(|v| v.as_u64())
                .map_or(1, |v| v as u32);
            let xp_val = fields
                .get("xp")
                .and_then(|v| v.as_f64())
                .map_or(0.0, |v| v as f32);

            let clamped_level = level_val.clamp(1, def.max_level);
            let clamped_xp = if clamped_level >= def.max_level || !xp_val.is_finite() {
                0.0
            } else {
                xp_val.clamp(0.0, def.xp_to_next(clamped_level) as f32)
            };

            let progress = self.skills.entry(key.clone()).or_default();
            progress.level = clamped_level;
            progress.xp = clamped_xp;
        }

        self.picked_perks.clear();
        if let Some(perks_obj) = obj.get("_perks").and_then(|v| v.as_object()) {
            for (skill_id, tiers_val) in perks_obj {
                let Some(tiers_obj) = tiers_val.as_object() else {
                    continue;
                };
                if !self.registry.contains(skill_id) {
                    continue;
                }
                let level = self.get_level(skill_id);
                for (tier_str, perk_val) in tiers_obj {
                    let Ok(tier_level) = tier_str.parse::<u32>() else {
                        continue;
                    };
                    let Some(perk_id) = perk_val.as_str() else {
                        continue;
                    };
                    if level >= tier_level
                        && self.perks.get_perk(skill_id, tier_level, perk_id).is_some()
                    {
                        self.picked_perks
                            .entry(skill_id.clone())
                            .or_default()
                            .insert(tier_level, perk_id.to_string());
                    }
                }
            }
        }

        self.legacy_xp_bonus = obj
            .get("_legacy_xp_bonus")
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0);

        self.xp_boosts.clear();
        if let Some(boosts_obj) = obj.get("_xp_boosts").and_then(|v| v.as_object()) {
            let max_boost = self.perks.xp_rewards().max_book_xp_boost.max(0.0);
            for (skill_id, boost_val) in boosts_obj {
                if !self.registry.contains(skill_id) {
                    continue;
                }
                if let Some(b) = boost_val.as_f64() {
                    let b = b as f32;
                    if b.is_finite() && b > 0.0 {
                        self.xp_boosts.insert(skill_id.clone(), b.min(max_boost));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_xp_bonus_scales_gains_and_saves() {
        let mut plain = SkillSystem::from_repo().expect("skills load");
        let mut boosted = SkillSystem::from_repo().expect("skills load");
        boosted.set_legacy_xp_bonus(0.05);
        let (a, _) = plain.add_xp("combat", 10.0);
        let (b, _) = boosted.add_xp("combat", 10.0);
        assert!((b - a * 1.05).abs() < 1e-3, "5% legacy bonus");

        let mut back = SkillSystem::from_repo().expect("skills load");
        back.from_save(&boosted.to_save());
        assert!((back.legacy_xp_bonus() - 0.05).abs() < 1e-5);

        let mut old = SkillSystem::from_repo().expect("skills load");
        old.set_legacy_xp_bonus(0.05);
        old.from_save(&serde_json::json!({}));
        assert_eq!(old.legacy_xp_bonus(), 0.0, "old saves without the key clear it");
    }
}
