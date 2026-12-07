//! Utility scoring for smart companion tactical intentions (S7).

use crate::guild::recruits::{RecruitOrder, RecruitRole};

use super::ai_config::{CompanionAiConfig, UtilityWeights};

/// High-level tactical intention chosen by utility scoring and executed by the behavior tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompanionIntent {
    Protect,
    Retreat,
    Heal,
    Reload,
    TakeCover,
    CombatOrOrder,
}

/// Snapshot of inputs used to score a companion's tactical options.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UtilityInput {
    pub role: RecruitRole,
    pub order: RecruitOrder,
    pub hp_fraction: f32,
    pub mag_ammo: u32,
    pub mag_size: u32,
    pub reserve_ammo: u32,
    pub medkits: u32,
    pub nearest_zombie_dist_m: Option<f32>,
    pub nearest_zombie_to_player_dist_m: Option<f32>,
    pub player_hp_fraction: f32,
    pub has_cover_nearby: bool,
    pub in_cover: bool,
    pub current_intent: CompanionIntent,
    pub is_reloading: bool,
    pub is_healing: bool,
}

/// Scores for all six tactical intentions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UtilityScores {
    pub protect: f32,
    pub retreat: f32,
    pub heal: f32,
    pub reload: f32,
    pub take_cover: f32,
    pub combat_or_order: f32,
}

impl UtilityScores {
    /// Returns the highest-scoring intention.
    pub fn best(self) -> CompanionIntent {
        let candidates = [
            (CompanionIntent::Retreat, self.retreat),
            (CompanionIntent::Protect, self.protect),
            (CompanionIntent::Heal, self.heal),
            (CompanionIntent::Reload, self.reload),
            (CompanionIntent::TakeCover, self.take_cover),
            (CompanionIntent::CombatOrOrder, self.combat_or_order),
        ];
        let mut best_intent = CompanionIntent::CombatOrOrder;
        let mut best_score = f32::NEG_INFINITY;
        for (intent, score) in candidates {
            if score > best_score {
                best_score = score;
                best_intent = intent;
            }
        }
        best_intent
    }
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

/// Inputs shared by every intention's scoring helper.
#[derive(Clone, Copy)]
struct ScoreInputs<'a> {
    input: &'a UtilityInput,
    cfg: &'a CompanionAiConfig,
    w: &'a UtilityWeights,
    m: &'a UtilityWeights,
    stays_put: bool,
}

/// Computes normalized utility scores for all intentions and selects the best one.
pub fn evaluate_utility(input: &UtilityInput, cfg: &CompanionAiConfig) -> (CompanionIntent, UtilityScores) {
    let w = &cfg.utility_weights;
    let m = cfg.role_multipliers.for_role(input.role);
    let stays_put = input.order == RecruitOrder::Stay;
    let s = ScoreInputs { input, cfg, w, m, stays_put };

    let retreat_raw = retreat_score(&s);
    let protect_raw = protect_score(&s);
    let heal_raw = heal_score(&s);
    let reload_raw = reload_score(&s);
    let cover_raw = cover_score(&s);
    let combat_raw = combat_score(&s);

    let bonus = |intent: CompanionIntent, base: f32| -> f32 {
        if base > 0.0 && input.current_intent == intent {
            base + cfg.hysteresis_bonus
        } else {
            base
        }
    };

    let scores = UtilityScores {
        retreat: bonus(CompanionIntent::Retreat, retreat_raw),
        protect: bonus(CompanionIntent::Protect, protect_raw),
        heal: bonus(CompanionIntent::Heal, heal_raw),
        reload: bonus(CompanionIntent::Reload, reload_raw),
        take_cover: bonus(CompanionIntent::TakeCover, cover_raw),
        combat_or_order: combat_raw,
    };

    (scores.best(), scores)
}

// 1. Retreat: low HP + close danger (never retreats if ordered to Stay in camp).
fn retreat_score(s: &ScoreInputs<'_>) -> f32 {
    let ScoreInputs { input, cfg, w, m, stays_put } = *s;
    if stays_put {
        0.0
    } else if let Some(d) = input.nearest_zombie_dist_m
        && input.hp_fraction <= cfg.retreat_threshold_fraction
        && d <= cfg.retreat_danger_radius_m
    {
        let hp_urgency = clamp01(1.0 - input.hp_fraction / cfg.retreat_threshold_fraction.max(0.01));
        let dist_urgency = clamp01(1.0 - d / cfg.retreat_danger_radius_m.max(0.1));
        (0.55 + 0.45 * (0.5 * hp_urgency + 0.5 * dist_urgency)) * w.retreat * m.retreat
    } else {
        0.0
    }
}

// 2. Protect: player is threatened by a nearby zombie or is low on HP while a threat is near.
fn protect_score(s: &ScoreInputs<'_>) -> f32 {
    let ScoreInputs { input, cfg, w, m, stays_put } = *s;
    if stays_put || input.order == RecruitOrder::Guard {
        0.0
    } else if let Some(pd) = input.nearest_zombie_to_player_dist_m
        && pd <= cfg.protect_player_radius_m
    {
        let prox = clamp01(1.0 - pd / cfg.protect_player_radius_m.max(0.1));
        let player_hurt = if input.player_hp_fraction <= cfg.protect_player_low_hp_fraction {
            0.35
        } else {
            0.0
        };
        (0.5 + 0.5 * prox + player_hurt).min(1.0) * w.protect * m.protect
    } else {
        0.0
    }
}

// 3. Heal: injured, has medkits, and either safe distance or already in cover/healing.
fn heal_score(s: &ScoreInputs<'_>) -> f32 {
    let ScoreInputs { input, cfg, w, m, .. } = *s;
    let safe_for_heal = input.nearest_zombie_dist_m.is_none_or(|d| d >= cfg.heal_safe_distance_m)
        || input.in_cover;
    if input.is_healing && input.hp_fraction < 0.98 {
        w.heal * m.heal + cfg.hysteresis_bonus
    } else if input.medkits > 0
        && input.hp_fraction <= cfg.heal_threshold_fraction
        && safe_for_heal
    {
        let urgency = clamp01(1.0 - input.hp_fraction / cfg.heal_threshold_fraction.max(0.01));
        (0.55 + 0.45 * urgency) * w.heal * m.heal
    } else {
        0.0
    }
}

// 4. Reload: magazine empty or low when safe, and reserve ammo available.
fn reload_score(s: &ScoreInputs<'_>) -> f32 {
    let ScoreInputs { input, cfg, w, m, .. } = *s;
    let mag_frac = if input.mag_size > 0 {
        input.mag_ammo as f32 / input.mag_size as f32
    } else {
        1.0
    };
    if input.is_reloading && input.mag_ammo < input.mag_size {
        w.reload * m.reload + cfg.hysteresis_bonus
    } else if input.reserve_ammo > 0 && input.mag_ammo == 0 {
        w.reload * m.reload
    } else if input.reserve_ammo > 0
        && mag_frac <= cfg.low_ammo_fraction
        && input.nearest_zombie_dist_m.is_none_or(|d| d >= cfg.heal_safe_distance_m)
    {
        0.75 * w.reload * m.reload
    } else {
        0.0
    }
}

// 5. TakeCover: under threat, cover nearby, and either reloading/healing/low HP or ranged combat.
fn cover_score(s: &ScoreInputs<'_>) -> f32 {
    let ScoreInputs { input, w, m, stays_put, .. } = *s;
    let under_threat = input.nearest_zombie_dist_m.is_some();
    let wants_cover = input.hp_fraction < 0.7 || input.mag_ammo == 0 || input.is_reloading || input.is_healing;
    if !stays_put && under_threat && input.has_cover_nearby && wants_cover && !input.in_cover {
        w.cover * m.cover
    } else {
        0.0
    }
}

// 6. CombatOrOrder: baseline score.
fn combat_score(s: &ScoreInputs<'_>) -> f32 {
    let ScoreInputs { input, w, m, .. } = *s;
    let under_threat = input.nearest_zombie_dist_m.is_some();
    if under_threat {
        w.combat * m.combat
    } else {
        0.25 * w.combat * m.combat
    }
}
