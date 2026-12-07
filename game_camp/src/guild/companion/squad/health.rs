//! Damage, downing, morning recovery and revive for squad teammates.

use glam::Vec3;

use super::super::geometry::camp_slot_offset;
use super::super::tuning::*;
use super::super::types::{CompanionAnim, CompanionEvent};
use super::super::utility::CompanionIntent;
use super::CompanionSquad;

impl CompanionSquad {
    /// Inflicts damage scaled by the teammate's role multiplier; downs the teammate at 0 health.
    pub fn damage(&mut self, id: &str, amount: f32, events: &mut Vec<CompanionEvent>) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        let Some(member) = self.members.iter_mut().find(|m| m.id == id) else {
            return;
        };
        if member.downed {
            return;
        }
        let effective = amount * self.cfg.damage_taken_mult(member.role);
        if effective <= 0.0 {
            return;
        }
        member.in_combat_timer = COMBAT_HEAL_DELAY;
        if effective >= member.health {
            member.health = 0.0;
            member.downed = true;
            member.anim = CompanionAnim::Downed;
            member.target_id = None;
            member.flee_target_id = None;
            events.push(CompanionEvent::Downed {
                companion: member.id.clone(),
            });
        } else {
            member.health -= effective;
        }
    }

    /// Recovers all downed teammates at their camp slots with `recoverHealthFraction` health.
    pub fn on_morning(&mut self, camp: Vec3, events: &mut Vec<CompanionEvent>) {
        let frac = self.cfg.recover_health_fraction.clamp(0.0, 1.0);
        for (slot, member) in self.members.iter_mut().enumerate() {
            if !member.downed {
                continue;
            }
            member.downed = false;
            member.health = (member.max_health * frac).clamp(1.0, member.max_health);
            let offset = camp_slot_offset(slot);
            member.position = Vec3::new(camp.x + offset.x, camp.y, camp.z + offset.y);
            member.anim = CompanionAnim::Idle;
            member.target_id = None;
            member.flee_target_id = None;
            member.cornered_blocked = false;
            member.attack_timer = 0.0;
            member.in_combat_timer = 0.0;
            member.mag_ammo = self.ai_cfg.mag_size;
            member.reserve_ammo = self.ai_cfg.initial_reserve_ammo;
            member.medkits = self.ai_cfg.initial_medkits;
            member.reload_timer = 0.0;
            member.heal_timer = 0.0;
            member.intent = CompanionIntent::CombatOrOrder;
            member.cover_spot = None;
            member.in_cover = false;
            events.push(CompanionEvent::Recovered {
                companion: member.id.clone(),
            });
        }
    }

    /// R59: a recruit revives a downed teammate in place at `recoverHealthFraction` health.
    /// Returns false when the id is unknown or the teammate is not downed.
    pub fn revive(&mut self, id: &str, events: &mut Vec<CompanionEvent>) -> bool {
        let frac = self.cfg.recover_health_fraction.clamp(0.0, 1.0);
        let Some(member) = self.members.iter_mut().find(|m| m.id == id) else {
            return false;
        };
        if !member.downed {
            return false;
        }
        member.downed = false;
        member.health = (member.max_health * frac).clamp(1.0, member.max_health);
        member.anim = CompanionAnim::Idle;
        member.target_id = None;
        member.flee_target_id = None;
        member.cornered_blocked = false;
        member.attack_timer = 0.0;
        member.in_combat_timer = 0.0;
        events.push(CompanionEvent::Revived {
            companion: member.id.clone(),
        });
        true
    }

    /// Health to store back on the recruit, always at least 1 so it never becomes Dead.
    pub fn saved_health(&self, id: &str) -> Option<u32> {
        let m = self.members.iter().find(|m| m.id == id)?;
        let max_u32 = m.max_health.round().max(1.0) as u32;
        let hp = m.health.round() as u32;
        Some(hp.clamp(1, max_u32))
    }

    /// Sets a teammate's runtime health directly (e.g. from healing items or save restore).
    pub fn set_health(&mut self, id: &str, health: u32) {
        let Some(member) = self.members.iter_mut().find(|m| m.id == id) else {
            return;
        };
        let hp = (health as f32).clamp(0.0, member.max_health);
        member.health = hp;
        if hp <= 0.0 {
            member.downed = true;
            member.anim = CompanionAnim::Downed;
            member.target_id = None;
            member.flee_target_id = None;
        } else if member.downed {
            member.downed = false;
            member.anim = CompanionAnim::Idle;
        }
    }
}
