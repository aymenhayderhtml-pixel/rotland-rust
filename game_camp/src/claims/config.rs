//! Claim rules from `data/claims.json`: how many claims, how near a claim counts,
//! how far zombies must be cleared, and the prompt texts.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Prompt and toast texts of the claim system (`prompts` in data/claims.json).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClaimPrompts {
    /// Shown when a claim flag is used outside a building.
    pub not_indoors: String,
    /// Shown when zombies are too near. `{count}` and `{radius}` are filled in.
    pub zombies_near: String,
    /// Shown when the player already has the maximum number of claims. `{max}`.
    pub full: String,
    /// Shown when the building is already claimed.
    pub already: String,
    /// Toast after claiming. `{count}` and `{max}`.
    pub claimed: String,
    /// Toast after releasing a claim.
    pub released: String,
    /// Prompt at the safehouse bed.
    pub sleep: String,
    /// Prompt at the safehouse chest.
    pub storage: String,
    /// Prompt to board up. `{boards}`, `{max}` and `{cost}`.
    pub board: String,
    /// Prompt when there is not enough wood. `{cost}` and `{wood}`.
    pub need_wood: String,
    /// Prompt while the boarding job runs. `{percent}`.
    pub boarding: String,
    /// Prompt once a claim is fully boarded. `{boards}` and `{max}`.
    pub boarded: String,
    /// Prompt to take a board off. `{boards}` and `{max}`.
    pub unboard_hint: String,
    /// Toast after taking a board off.
    pub unboarded: String,
    /// Toast after sleeping.
    pub slept: String,
    /// Shown when data/claims.json could not be read.
    pub off: String,
}

impl Default for ClaimPrompts {
    fn default() -> Self {
        Self {
            not_indoors: "Stand inside a building to claim it".into(),
            zombies_near: "Clear the zombies first ({count} within {radius} m)".into(),
            full: "You already have {max} claims".into(),
            already: "This building is already claimed".into(),
            claimed: "Safehouse claimed ({count}/{max})".into(),
            released: "Safehouse released".into(),
            sleep: "[E] Sleep and save".into(),
            storage: "[E] Open safehouse storage".into(),
            board: "[E] Board up ({boards}/{max}, {cost} wood)".into(),
            need_wood: "Need {cost} wood to board up (you have {wood})".into(),
            boarding: "Boarding up... {percent}%".into(),
            boarded: "Boarded up ({boards}/{max})".into(),
            unboard_hint: "[Shift+E] Take a board off ({boards}/{max})".into(),
            unboarded: "Took a board off".into(),
            slept: "Slept in the safehouse. Saved.".into(),
            off: "Claims off: data/claims.json did not load".into(),
        }
    }
}

/// Everything in `data/claims.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClaimsConfig {
    /// Most buildings the player may claim at once.
    pub max_claims: usize,
    /// Zombies within this distance block a claim.
    pub claim_radius_m: f32,
    /// The player counts as inside a claim within this distance of its flag.
    pub inside_radius_m: f32,
    /// Reach of the safehouse interactions (E prompts).
    pub interact_range_m: f32,
    /// The chest stands this far right of the flag.
    pub chest_offset_m: f32,
    /// The bed lies this far left of the flag.
    pub bed_offset_m: f32,
    /// Hour the clock jumps to when sleeping.
    pub sleep_hour: f32,
    /// Claim flags a new game starts with.
    pub starter_flags: u32,
    /// Prompt and toast texts.
    pub prompts: ClaimPrompts,
}

impl Default for ClaimsConfig {
    fn default() -> Self {
        Self {
            max_claims: 3,          // data: claims.json maxClaims
            claim_radius_m: 25.0,   // data: claims.json claimRadiusM
            inside_radius_m: 12.0,  // data: claims.json insideRadiusM
            interact_range_m: 3.0,  // data: claims.json interactRangeM
            chest_offset_m: 1.4,    // data: claims.json chestOffsetM
            bed_offset_m: 1.4,      // data: claims.json bedOffsetM
            sleep_hour: 7.0,        // data: claims.json sleepHour
            starter_flags: 1,       // data: claims.json starterFlags
            prompts: ClaimPrompts::default(),
        }
    }
}

impl ClaimsConfig {
    /// Reads `data/claims.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/claims.json"))
    }

    /// Reads a claims.json file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses claims.json text and checks it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("claims.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Rejects settings that would make the claim rules meaningless.
    pub fn validate(&self) -> Result<(), String> {
        if self.max_claims == 0 {
            return Err("claims: maxClaims must be above 0".into());
        }
        if !self.claim_radius_m.is_finite() || self.claim_radius_m <= 0.0 {
            return Err("claims: claimRadiusM must be above 0".into());
        }
        if !self.inside_radius_m.is_finite() || self.inside_radius_m <= 0.0 {
            return Err("claims: insideRadiusM must be above 0".into());
        }
        if !self.interact_range_m.is_finite() || self.interact_range_m <= 0.0 {
            return Err("claims: interactRangeM must be above 0".into());
        }
        if !self.chest_offset_m.is_finite() || self.chest_offset_m < 0.0 {
            return Err("claims: chestOffsetM must be 0 or more".into());
        }
        if !self.bed_offset_m.is_finite() || self.bed_offset_m < 0.0 {
            return Err("claims: bedOffsetM must be 0 or more".into());
        }
        if !self.sleep_hour.is_finite() || !(0.0..24.0).contains(&self.sleep_hour) {
            return Err("claims: sleepHour must be 0..24".into());
        }
        Ok(())
    }
}
