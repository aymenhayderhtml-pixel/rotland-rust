//! Read-only views and small setters on squad members.

use glam::Vec3;

use super::super::types::CompanionDraw;
use super::super::utility::CompanionIntent;
use super::CompanionSquad;

impl CompanionSquad {
    /// Writes living (non-downed) teammate positions that zombies may target into `out`.
    pub fn targets(&self, out: &mut Vec<(String, Vec3)>) {
        out.clear();
        for m in &self.members {
            if !m.downed {
                out.push((m.id.clone(), m.position));
            }
        }
    }

    /// R59: sets the Hold point (runtime only) for a teammate.
    pub fn hold_here(&mut self, id: &str, at: Vec3) {
        if let Some(member) = self.members.iter_mut().find(|m| m.id == id) {
            member.hold_point = Some(at);
        }
    }

    /// Iterator of draw snapshots for all hired teammates.
    pub fn draws(&self) -> impl Iterator<Item = CompanionDraw> + '_ {
        self.members.iter().map(|m| CompanionDraw {
            id: m.id.clone(),
            name: m.name.clone(),
            position: m.position,
            yaw: m.yaw,
            anim: m.anim,
            health_fraction: if m.max_health > 0.0 {
                (m.health / m.max_health).clamp(0.0, 1.0)
            } else {
                0.0
            },
        })
    }

    /// Collects active navmesh polylines of moving companions for F1 debug display.
    pub fn active_nav_paths(&self, out: &mut Vec<Vec<Vec3>>) {
        for m in &self.members {
            if !m.downed
                && let Some(poly) = m.nav_path.active_polyline(m.position)
            {
                out.push(poly);
            }
        }
    }

    /// Active floating speech bubbles `(head_pos, text, alpha)` for living companions.
    pub fn active_bubbles(&self) -> impl Iterator<Item = (Vec3, &str, f32)> + '_ {
        self.members
            .iter()
            .filter(|m| !m.downed && m.bubble.is_saying())
            .map(|m| (m.position + Vec3::Y * 2.0, m.bubble.text.as_str(), m.bubble.alpha()))
    }

    /// Current tactical intention of a companion (R91).
    pub fn member_intent(&self, id: &str) -> Option<CompanionIntent> {
        self.members.iter().find(|m| m.id == id).map(|m| m.intent)
    }

    /// Current `(mag_ammo, reserve_ammo)` of a companion (R91).
    pub fn member_ammo(&self, id: &str) -> Option<(u32, u32)> {
        self.members
            .iter()
            .find(|m| m.id == id)
            .map(|m| (m.mag_ammo, m.reserve_ammo))
    }

    /// Remaining medkits of a companion (R91).
    pub fn member_medkits(&self, id: &str) -> Option<u32> {
        self.members.iter().find(|m| m.id == id).map(|m| m.medkits)
    }

    /// Sets a companion's magazine and reserve ammo (useful for tests or resupply).
    pub fn set_member_ammo(&mut self, id: &str, mag: u32, reserve: u32) {
        if let Some(m) = self.members.iter_mut().find(|m| m.id == id) {
            m.mag_ammo = mag.min(self.ai_cfg.mag_size);
            m.reserve_ammo = reserve;
        }
    }

    /// Sets a companion's medkit count (useful for tests or resupply).
    pub fn set_member_medkits(&mut self, id: &str, medkits: u32) {
        if let Some(m) = self.members.iter_mut().find(|m| m.id == id) {
            m.medkits = medkits;
        }
    }
}
