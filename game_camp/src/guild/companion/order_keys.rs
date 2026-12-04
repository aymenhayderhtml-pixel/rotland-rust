//! R59: pure helpers for the squad order key: cycle order, HUD text, labels and range.

use super::config::CompanionConfig;
use crate::guild::recruits::{RecruitOrder, RecruitState};

/// Next order when the squad key is pressed: Follow, Hold, Stay back, then Follow again.
/// Stay and Guard are not part of the cycle and go to Follow.
pub fn next_order(current: RecruitOrder) -> RecruitOrder {
    match current {
        RecruitOrder::Follow => RecruitOrder::Hold,
        RecruitOrder::Hold => RecruitOrder::StayBack,
        RecruitOrder::StayBack => RecruitOrder::Follow,
        RecruitOrder::Stay | RecruitOrder::Guard => RecruitOrder::Follow,
    }
}

/// Whether the squad key changes a recruit with this order (Stay and Guard are left alone).
pub fn cycles(order: RecruitOrder) -> bool {
    matches!(
        order,
        RecruitOrder::Follow | RecruitOrder::Hold | RecruitOrder::StayBack
    )
}

/// HUD message after the squad key, e.g. "Squad: Hold here (3 recruits)".
pub fn order_message(order: RecruitOrder, count: usize) -> String {
    if count == 0 {
        return "No recruit nearby".to_string();
    }
    let name = match order {
        RecruitOrder::Follow => "Follow",
        RecruitOrder::Hold => "Hold here",
        RecruitOrder::StayBack => "Stay back",
        RecruitOrder::Stay => "Stay",
        RecruitOrder::Guard => "Guard",
    };
    let noun = if count == 1 { "recruit" } else { "recruits" };
    format!("Squad: {name} ({count} {noun})")
}

/// Short label for a recruit's state, as shown in the camp and team HUD.
pub fn order_label(state: RecruitState) -> &'static str {
    match state {
        RecruitState::FollowingPlayer => "Follow",
        RecruitState::HoldingPost => "Hold",
        RecruitState::StayingBack => "Stay back",
        RecruitState::GuardingCamp => "Guard",
        RecruitState::IdleAtCamp | RecruitState::Dead => "Stay",
    }
}

/// Whether a recruit at `dist_m` metres counts as "nearby" for the squad key (`orderRangeM`).
pub fn in_order_range(dist_m: f32, cfg: &CompanionConfig) -> bool {
    dist_m.is_finite() && dist_m <= cfg.order_range_m
}
