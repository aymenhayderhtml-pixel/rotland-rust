//! Teammate runtime bodies and the squad controller: sync with guild, damage, morning, saving.

use bonsai_bt::BT;
use glam::Vec3;

use super::ai_config::CompanionAiConfig;
use super::bt::{CompanionBtAction, CompanionBtBlackboard};
use super::config::CompanionConfig;
use super::lines::{CompanionLinesConfig, DialogSpeakerState};
use super::types::CompanionAnim;
use super::utility::CompanionIntent;
use crate::camp::CampChatBubble;
use crate::guild::recruits::{RecruitOrder, RecruitRole, RecruitState};

mod health;
mod query;
mod sync;

#[derive(Clone, Debug)]
pub(super) struct MemberBody {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) role: RecruitRole,
    pub(super) level: u32,
    pub(super) order: RecruitOrder,
    pub(super) position: Vec3,
    pub(super) yaw: f32,
    pub(super) health: f32,
    pub(super) max_health: f32,
    pub(super) downed: bool,
    pub(super) anim: CompanionAnim,
    pub(super) target_id: Option<u32>,
    pub(super) flee_target_id: Option<u32>,
    pub(super) cornered_blocked: bool,
    pub(super) attack_timer: f32,
    pub(super) retarget_timer: f32,
    pub(super) in_combat_timer: f32,
    pub(super) patrol_step: usize,
    pub(super) patrol_pause: f32,
    /// R59: runtime hold point for the Hold order (not saved); `None` means the camp slot.
    pub(super) hold_point: Option<Vec3>,
    pub(super) nav_path: game_core::nav::NavPathFollower,
    // R91: S7 smart tactical state + S8 context speech bubble.
    pub(super) mag_ammo: u32,
    pub(super) reserve_ammo: u32,
    pub(super) medkits: u32,
    pub(super) reload_timer: f32,
    pub(super) heal_timer: f32,
    pub(super) intent: CompanionIntent,
    pub(super) cover_spot: Option<Vec3>,
    pub(super) in_cover: bool,
    pub(super) bt: BT<CompanionBtAction, CompanionBtBlackboard>,
    pub(super) bubble: CampChatBubble,
    pub(super) speaker: DialogSpeakerState,
}

/// Runtime controller holding one body per hired guild teammate.
#[derive(Clone, Debug)]
pub struct CompanionSquad {
    pub(super) cfg: CompanionConfig,
    pub(super) ai_cfg: CompanionAiConfig,
    pub(super) lines_cfg: CompanionLinesConfig,
    pub(super) global_speech_cooldown: f32,
    pub(super) members: Vec<MemberBody>,
    /// Reusable snapshot of `(position, downed)` for separation checks without per-tick allocation.
    pub(super) positions_scratch: Vec<(Vec3, bool)>,
    /// One-shot world spawn positions for newly recruited teammates (e.g. rescued survivors).
    pub(super) spawn_overrides: Vec<(String, Vec3)>,
    /// R58: while Some, Guard-order teammates stand at this point (the camp gate) instead of patrolling.
    pub(super) guard_anchor: Option<Vec3>,
}

fn order_from_state(state: RecruitState) -> RecruitOrder {
    match state {
        RecruitState::FollowingPlayer => RecruitOrder::Follow,
        RecruitState::GuardingCamp => RecruitOrder::Guard,
        RecruitState::HoldingPost => RecruitOrder::Hold,
        RecruitState::StayingBack => RecruitOrder::StayBack,
        RecruitState::IdleAtCamp | RecruitState::Dead => RecruitOrder::Stay,
    }
}
