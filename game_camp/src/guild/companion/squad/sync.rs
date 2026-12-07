//! Building the squad and keeping it in step with the guild roster.

use glam::Vec3;

use super::super::ai_config::CompanionAiConfig;
use super::super::bt::build_companion_bt;
use super::super::config::CompanionConfig;
use super::super::geometry::camp_slot_offset;
use super::super::lines::{CompanionLinesConfig, DialogSpeakerState};
use super::super::tuning::*;
use super::super::types::CompanionAnim;
use super::super::utility::CompanionIntent;
use super::{order_from_state, CompanionSquad, MemberBody};
use crate::camp::CampChatBubble;
use crate::guild::recruits::{GuildRecruit, RecruitOrder, RecruitState};

impl CompanionSquad {
    /// Creates an empty companion squad with the given configuration.
    pub fn new(cfg: CompanionConfig) -> Self {
        let ai_cfg = CompanionAiConfig::from_repo().unwrap_or_default();
        let lines_cfg = CompanionLinesConfig::from_repo().unwrap_or_default();
        Self::with_ai_configs(cfg, ai_cfg, lines_cfg)
    }

    /// Creates an empty companion squad with explicit AI and dialog configs (useful for deterministic tests).
    pub fn with_ai_configs(
        cfg: CompanionConfig,
        ai_cfg: CompanionAiConfig,
        lines_cfg: CompanionLinesConfig,
    ) -> Self {
        Self {
            cfg,
            ai_cfg,
            lines_cfg,
            global_speech_cooldown: 0.0,
            members: Vec::new(),
            positions_scratch: Vec::new(),
            spawn_overrides: Vec::new(),
            guard_anchor: None,
        }
    }

    /// R58: while Some, Guard-order teammates stand at this point (the camp gate) instead of patrolling.
    pub fn set_guard_anchor(&mut self, anchor: Option<Vec3>) {
        self.guard_anchor = anchor;
    }

    /// R58: while Some, Guard-order teammates stand at this point (the camp gate) instead of patrolling.
    pub fn guard_anchor(&self) -> Option<Vec3> {
        self.guard_anchor
    }

    /// R59: the tuning this squad runs with (ranges and timers from `companions.json`).
    pub fn config(&self) -> &CompanionConfig {
        &self.cfg
    }

    /// R59-07: the standing order a recruit state stands for (the same mapping `sync` uses).
    pub fn order_of_state(state: RecruitState) -> RecruitOrder {
        order_from_state(state)
    }

    /// Records an initial world position for a newly recruited teammate so the next `sync`
    /// spawns them at `position` instead of a camp slot.
    pub fn set_spawn_position(&mut self, id: &str, position: Vec3) {
        if let Some(entry) = self.spawn_overrides.iter_mut().find(|(k, _)| k == id) {
            entry.1 = position;
        } else {
            self.spawn_overrides.push((id.to_string(), position));
        }
    }

    fn take_spawn_override(&mut self, id: &str) -> Option<Vec3> {
        let idx = self.spawn_overrides.iter().position(|(k, _)| k == id)?;
        Some(self.spawn_overrides.swap_remove(idx).1) // new: DECISIONS 2026-11-25
    }

    /// Adds bodies for newly hired teammates, removes dismissed ones, and applies new orders.
    pub fn sync(&mut self, hired: &[GuildRecruit], camp: Vec3) {
        self.members
            .retain(|m| hired.iter().any(|r| r.id == m.id));

        for (slot, recruit) in hired.iter().enumerate() {
            let order = order_from_state(recruit.state);
            let max_hp = recruit.max_health.max(1) as f32;

            if let Some(existing) = self.members.iter_mut().find(|m| m.id == recruit.id) {
                existing.name.clone_from(&recruit.name);
                existing.role = recruit.role;
                existing.level = recruit.level;
                existing.max_health = max_hp;
                existing.health = existing.health.min(max_hp);
                if existing.order != order {
                    existing.order = order;
                    existing.target_id = None;
                    existing.flee_target_id = None;
                    existing.cornered_blocked = false;
                    existing.patrol_pause = 0.0;
                }
                self.take_spawn_override(&recruit.id);
            } else {
                let position = if let Some(pos) = self.take_spawn_override(&recruit.id) {
                    pos
                } else {
                    let offset = camp_slot_offset(slot);
                    Vec3::new(camp.x + offset.x, camp.y, camp.z + offset.y)
                };
                let hp = (recruit.health as f32).clamp(0.0, max_hp);
                let downed = hp <= 0.0;
                let stagger = ((slot % STAGGER_SLOTS) as f32 / STAGGER_SLOTS as f32)
                    * self.cfg.retarget_seconds.max(0.0);
                self.members.push(MemberBody {
                    id: recruit.id.clone(),
                    name: recruit.name.clone(),
                    role: recruit.role,
                    level: recruit.level,
                    order,
                    position,
                    yaw: 0.0,
                    health: hp,
                    max_health: max_hp,
                    downed,
                    anim: if downed {
                        CompanionAnim::Downed
                    } else {
                        CompanionAnim::Idle
                    },
                    target_id: None,
                    flee_target_id: None,
                    cornered_blocked: false,
                    attack_timer: 0.0,
                    retarget_timer: stagger,
                    in_combat_timer: 0.0,
                    patrol_step: slot % PATROL_WAYPOINTS,
                    patrol_pause: 0.0,
                    hold_point: None,
                    nav_path: game_core::nav::NavPathFollower::default(),
                    mag_ammo: self.ai_cfg.mag_size,
                    reserve_ammo: self.ai_cfg.initial_reserve_ammo,
                    medkits: self.ai_cfg.initial_medkits,
                    reload_timer: 0.0,
                    heal_timer: 0.0,
                    intent: CompanionIntent::CombatOrOrder,
                    cover_spot: None,
                    in_cover: false,
                    bt: build_companion_bt(),
                    bubble: CampChatBubble::new(),
                    speaker: DialogSpeakerState::default(),
                });
            }
        }

        // Keep member order aligned with `hired` so formation slots stay deterministic.
        self.members.sort_by_key(|m| {
            hired
                .iter()
                .position(|r| r.id == m.id)
                .unwrap_or(usize::MAX)
        });
        self.positions_scratch
            .reserve(self.members.len().saturating_sub(self.positions_scratch.capacity()));
    }
}
