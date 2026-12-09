use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};

static SHARED_PERKS: OnceLock<Arc<PerkRegistry>> = OnceLock::new();

/// Tuning numbers for skill XP sources and book caps loaded from `data/perks.json`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct XpRewardsConfig {
    pub medical_item: f32,
    pub build_place: f32,
    pub build_upgrade: f32,
    pub camp_upgrade: f32,
    pub metres_per_stealth_xp: f32,
    pub stealth_kill: f32,
    pub vehicle_repair: f32,
    pub camp_job_claim: f32,
    pub recruit_hire: f32,
    pub max_book_xp_boost: f32,
}

impl Default for XpRewardsConfig {
    fn default() -> Self {
        Self {
            medical_item: 20.0,          // data: perks.json xpRewards.medicalItem
            build_place: 15.0,           // data: perks.json xpRewards.buildPlace
            build_upgrade: 25.0,         // data: perks.json xpRewards.buildUpgrade
            camp_upgrade: 40.0,          // data: perks.json xpRewards.campUpgrade
            metres_per_stealth_xp: 15.0, // data: perks.json xpRewards.metresPerStealthXp
            stealth_kill: 30.0,          // data: perks.json xpRewards.stealthKill
            vehicle_repair: 25.0,        // data: perks.json xpRewards.vehicleRepair
            camp_job_claim: 30.0,        // data: perks.json xpRewards.campJobClaim
            recruit_hire: 35.0,          // data: perks.json xpRewards.recruitHire
            max_book_xp_boost: 1.0,      // data: perks.json xpRewards.maxBookXpBoost
        }
    }
}

/// One selectable perk at a 5-level skill milestone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PerkDef {
    pub id: String,
    pub name: String,
    pub description: String,
    pub bonuses: HashMap<String, f32>,
}

/// A binary perk tier for one skill (unlocked at `level`, offering 2 choices).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PerkTier {
    pub level: u32,
    pub choices: Vec<PerkDef>,
}

/// Raw JSON layout of `data/perks.json`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct PerksFile {
    tiers: Vec<u32>,
    xp_rewards: XpRewardsConfig,
    skills: HashMap<String, Vec<PerkTier>>,
}

/// Registry of skill perk tiers and XP reward tuning loaded from `data/perks.json`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PerkRegistry {
    tiers: Vec<u32>,
    skills: HashMap<String, Vec<PerkTier>>,
    xp_rewards: XpRewardsConfig,
}

impl PerkRegistry {
    /// Process-wide cached `PerkRegistry` loaded from `data/perks.json`.
    pub fn shared() -> Arc<Self> {
        SHARED_PERKS
            .get_or_init(|| match Self::from_repo() {
                Ok(reg) => Arc::new(reg),
                Err(e) => {
                    eprintln!("failed to load data/perks.json: {e}; using empty perk registry");
                    Arc::new(Self::default())
                }
            })
            .clone()
    }

    /// Loads `data/perks.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/perks.json"))
    }

    /// Reads and validates a perks JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and validates `data/perks.json` text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: PerksFile =
            serde_json::from_str(text).map_err(|e| format!("invalid perks.json: {e}"))?;
        let mut seen_ids = HashSet::new();
        let mut skills = file.skills;
        for (skill_id, tiers) in &mut skills {
            tiers.sort_by_key(|t| t.level);
            for tier in tiers {
                if tier.level == 0 {
                    return Err(format!("skill '{skill_id}' has perk tier at level 0"));
                }
                if tier.choices.len() != 2 {
                    return Err(format!(
                        "skill '{skill_id}' level {} must have 2 perk choices, got {}",
                        tier.level,
                        tier.choices.len()
                    ));
                }
                for choice in &tier.choices {
                    if choice.id.is_empty() || choice.name.is_empty() {
                        return Err(format!(
                            "skill '{skill_id}' level {} has perk with empty id or name",
                            tier.level
                        ));
                    }
                    if !seen_ids.insert(choice.id.clone()) {
                        return Err(format!("duplicate perk id '{}'", choice.id));
                    }
                }
            }
        }
        Ok(Self {
            tiers: file.tiers,
            skills,
            xp_rewards: file.xp_rewards,
        })
    }

    /// Milestone levels defined in `data/perks.json` (e.g. `[5, 10, 15, 20]`).
    pub fn tiers(&self) -> &[u32] {
        &self.tiers
    }

    /// All perk tiers for `skill_id`, ordered by level.
    pub fn tiers_for(&self, skill_id: &str) -> &[PerkTier] {
        self.skills.get(skill_id).map_or(&[], Vec::as_slice)
    }

    /// The perk tier at `level` for `skill_id`, if any.
    pub fn tier_for(&self, skill_id: &str, level: u32) -> Option<&PerkTier> {
        self.tiers_for(skill_id).iter().find(|t| t.level == level)
    }

    /// Looks up a perk definition by skill, tier level, and perk id.
    pub fn get_perk(&self, skill_id: &str, level: u32, perk_id: &str) -> Option<&PerkDef> {
        self.tier_for(skill_id, level)?
            .choices
            .iter()
            .find(|p| p.id == perk_id)
    }

    /// XP reward tuning loaded from `data/perks.json`.
    pub fn xp_rewards(&self) -> &XpRewardsConfig {
        &self.xp_rewards
    }
}
