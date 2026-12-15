//! Camp member roster with morale, traits and bed (V10 N3).

use serde::{Deserialize, Serialize};

use super::config::MoraleConfig;
use super::rules;

/// Save key of the morale roster (`systems.extra["camp_morale"]`).
pub const MORALE_SAVE_ID: &str = "camp_morale";

/// One camp member's morale state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampMember {
    pub id: String,
    pub profession: String,
    pub traits: Vec<String>,
    pub morale: f32,
    #[serde(default)]
    pub has_bed: bool,
}

/// What happened in camp during one night.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct NightReport {
    /// Different kinds of food eaten in camp.
    pub food_kinds: u32,
    /// Comfort was good (see the comfort system).
    pub comfort: bool,
    /// Beds in camp. The first members in the roster get them.
    pub beds: u32,
    /// Someone went hungry.
    pub hungry: bool,
    /// Night attack: raided (false when the camp held).
    pub raided: bool,
    /// Night attack was won.
    pub won: bool,
    /// Members lost for good this night (each one hurts the rest).
    pub deaths: u32,
}

/// A camp member downed in a night attack, waiting for help before the death roll (V10 P3 RG).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownedMember {
    pub id: String,
    /// Seconds left to help them before the death roll.
    pub seconds_left: f32,
}

/// The camp roster. Saved under "camp_morale".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CampMorale {
    pub members: Vec<CampMember>,
    /// Members downed in a night attack and not helped yet (V10 P3 RG).
    #[serde(default)]
    pub downed: Vec<DownedMember>,
    /// Members who died for good after being downed; hidden from camp across reloads.
    #[serde(default)]
    pub dead: Vec<String>,
    /// Seconds since the last member was downed in a breached attack (not saved).
    #[serde(skip)]
    pub siege_timer: f32,
}

impl CampMorale {
    /// Adds a member at the start morale.
    pub fn add_member(&mut self, cfg: &MoraleConfig, id: &str, profession: &str, traits: Vec<String>) {
        self.members.push(CampMember {
            id: id.to_string(),
            profession: profession.to_string(),
            traits,
            morale: cfg.start,
            has_bed: false,
        });
    }

    /// The member with this id.
    pub fn member(&self, id: &str) -> Option<&CampMember> {
        self.members.iter().find(|m| m.id == id)
    }

    /// True when this member died for good after being downed.
    pub fn is_dead(&self, id: &str) -> bool {
        self.dead.iter().any(|d| d == id)
    }

    /// Removes a member from the roster. Returns true if one was removed.
    pub fn remove(&mut self, id: &str) -> bool {
        let before = self.members.len();
        self.members.retain(|m| m.id != id);
        self.members.len() != before
    }

    /// Applies one night: morale moves, beds are handed out, and unhappy members
    /// may leave. `roll` gives numbers in 0..1 and is asked only for members
    /// under the leave line. Returns the ids of members who left camp.
    pub fn end_night(
        &mut self,
        cfg: &MoraleConfig,
        report: &NightReport,
        mut roll: impl FnMut() -> f32,
    ) -> Vec<String> {
        for (i, m) in self.members.iter_mut().enumerate() {
            m.has_bed = (i as u32) < report.beds;
            let delta = rules::nightly_delta(m, cfg, report);
            m.morale = (m.morale + delta).clamp(0.0, cfg.max);
        }
        let mut leavers = Vec::new();
        for m in &self.members {
            if rules::leaves_camp(m, cfg, &mut roll) {
                leavers.push(m.id.clone());
            }
        }
        self.members.retain(|m| !leavers.contains(&m.id));
        leavers
    }

    /// A member was downed in a night attack. Unless `helped`, they may die for good.
    /// `roll` is 0..1. Returns true when the member died and left the roster.
    pub fn resolve_downed(&mut self, cfg: &MoraleConfig, id: &str, helped: bool, roll: f32) -> bool {
        if helped {
            return false;
        }
        let Some(m) = self.member(id) else {
            return false;
        };
        if roll < rules::downed_death_chance(m, cfg) {
            let removed = self.remove(id);
            if removed && !self.dead.iter().any(|d| d == id) {
                self.dead.push(id.to_string());
            }
            return removed;
        }
        false
    }
}
