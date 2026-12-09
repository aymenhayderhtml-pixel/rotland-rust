//! Player-facing event messages, HUD text, and map warnings for camp nights.

use super::state::{CampNightEvent, CampNightHud, NightKind};

/// Notification text for a camp-night event, or `None` for quiet away probes.
pub fn event_message(ev: &CampNightEvent) -> Option<String> {
    match *ev {
        CampNightEvent::WarningStarted { hours_left } => {
            let n = hours_left.ceil().max(1.0) as i32;
            Some(format!(
                "Red smoke over the camp: a siege comes in {n} hours"
            ))
        }
        CampNightEvent::SpawnAttack {
            kind: NightKind::Probe,
            ..
        } => Some("Zombies are probing the camp walls".to_string()),
        CampNightEvent::SpawnAttack {
            kind: NightKind::Siege,
            ..
        } => Some("SIEGE! A horde is at the camp walls".to_string()),
        CampNightEvent::SpawnYard { .. } => {
            Some("Zombies are inside the breached camp!".to_string())
        }
        CampNightEvent::AwayResolved {
            kind: NightKind::Siege,
            wall_damage,
        } => {
            let n = wall_damage.round().max(0.0) as i32;
            Some(format!(
                "The camp held a siege while you were away: walls lost {n} HP"
            ))
        }
        CampNightEvent::AwayResolved {
            kind: NightKind::Probe,
            ..
        } => None,
        CampNightEvent::WallsBreached => {
            Some("The walls are broken! Zombies in the camp: traders closed".to_string())
        }
        CampNightEvent::YardCleared => Some("The camp is clear: traders open again".to_string()),
        CampNightEvent::AttackOver {
            kind: NightKind::Probe,
        } => Some("The probe is beaten off".to_string()),
        CampNightEvent::AttackOver {
            kind: NightKind::Siege,
        } => Some("The siege is over".to_string()),
        CampNightEvent::BloodMoonDusk => {
            Some("The sky turns red: BLOOD MOON at the camp tonight".to_string())
        }
        CampNightEvent::BloodWave { wave, .. } => {
            Some(format!("BLOOD MOON wave {wave}: they are at the walls"))
        }
        CampNightEvent::BloodMoonEnded { reward: true } => {
            Some("Dawn: the Blood Moon is over. Reward at the camp gate".to_string())
        }
        CampNightEvent::BloodMoonEnded { reward: false } => {
            Some("Dawn: the Blood Moon is over".to_string())
        }
    }
}

/// True when the event should be displayed with danger styling.
pub fn event_is_danger(ev: &CampNightEvent) -> bool {
    matches!(
        ev,
        CampNightEvent::SpawnAttack {
            kind: NightKind::Siege,
            ..
        } | CampNightEvent::SpawnYard { .. }
            | CampNightEvent::WallsBreached
            | CampNightEvent::BloodWave { .. }
    )
}

pub(super) fn build_hud(
    breach: bool,
    attack_started: Option<NightKind>,
    warning: bool,
    hours_left: f32,
    wall_hp: f32,
    wall_hp_max: f32,
) -> Option<CampNightHud> {
    let wall_fraction = if wall_hp_max > 0.0 {
        Some((wall_hp / wall_hp_max).clamp(0.0, 1.0))
    } else {
        None
    };

    if breach {
        return Some(CampNightHud {
            text: "Walls broken! Zombies in the camp: traders closed".to_string(),
            wall_fraction,
            danger: true,
        });
    }
    if let Some(kind) = attack_started {
        let text = match kind {
            NightKind::Siege => "Siege: hold the walls",
            NightKind::Probe => "Zombies at the camp walls",
        };
        return Some(CampNightHud {
            text: text.to_string(),
            wall_fraction,
            danger: true,
        });
    }
    if warning {
        let n = hours_left.ceil().max(1.0) as i32;
        return Some(CampNightHud {
            text: format!("Siege at nightfall in {n} h"),
            wall_fraction,
            danger: false,
        });
    }
    None
}

pub(super) fn build_map_warning(
    breach: bool,
    attack_started: Option<NightKind>,
    warning: bool,
    hours_left: f32,
) -> Option<String> {
    if breach {
        return Some("Camp breached!".to_string());
    }
    if matches!(attack_started, Some(NightKind::Siege)) {
        return Some("Siege now!".to_string());
    }
    if warning {
        let n = hours_left.ceil().max(1.0) as i32;
        return Some(format!("Siege in {n} h"));
    }
    None
}
