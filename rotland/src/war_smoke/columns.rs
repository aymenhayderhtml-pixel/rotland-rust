//! Pure logic selecting which territories emit distant smoke columns and how strong they are.

use std::collections::HashMap;

use game::region::{RegionConfig, RegionEvent, RegionState};

use super::config::SmokeConfig;

/// One active smoke column at a territory centre.
#[derive(Debug, Clone, PartialEq)]
pub struct SmokeColumn {
    pub id: String,
    pub center: [f32; 2],
    /// Visual strength in `(0, 1]`: 1.0 right after an event, fading over `fade_days`.
    pub strength: f32,
    /// True when triggered only by high threat (`threat >= threat_threshold`, "fighting there").
    pub thin: bool,
}

/// Records the latest day a territory suffered fall, owner change, or raid.
pub fn record_event(event_days: &mut HashMap<String, i32>, day: i32, ev: &RegionEvent) {
    let territory = match ev {
        RegionEvent::OwnerChanged { territory, .. }
        | RegionEvent::Overrun { territory }
        | RegionEvent::Raided { territory, .. } => territory,
        _ => return,
    };
    let entry = event_days.entry(territory.clone()).or_insert(day);
    if day > *entry {
        *entry = day;
    }
}

/// Drops event timestamps that have completely faded out (or lie in the future after a load).
pub fn prune_old(event_days: &mut HashMap<String, i32>, now_day: i32, fade_days: f32) {
    event_days.retain(|_, ev_day| {
        if now_day < *ev_day || fade_days <= 0.0 {
            return false;
        }
        ((now_day - *ev_day) as f32) < fade_days
    });
}

/// Computes all active smoke columns and their strengths from region state and recent events.
pub fn active_columns(
    cfg: &RegionConfig,
    state: &RegionState,
    event_days: &HashMap<String, i32>,
    smoke: &SmokeConfig,
) -> Vec<SmokeColumn> {
    let mut out = Vec::new();
    for def in &cfg.territories {
        let event_strength = if smoke.fade_days > 0.0
            && let Some(&ev_day) = event_days.get(&def.id)
            && state.day >= ev_day
        {
            let age = (state.day - ev_day) as f32;
            (1.0 - age / smoke.fade_days).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let threat_strength = if let Some(t) = state.get(&def.id)
            && t.threat >= smoke.threat_threshold
        {
            smoke.threat_strength.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let strength = event_strength.max(threat_strength);
        if strength > 0.0 {
            out.push(SmokeColumn {
                id: def.id.clone(),
                center: def.center,
                strength,
                thin: event_strength <= 0.0,
            });
        }
    }
    out.sort_by(|a, b| b.strength.total_cmp(&a.strength).then_with(|| a.id.cmp(&b.id)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_REGION: &str = r#"{
        "territories": [
            {"id":"halden","name":"Halden","center":[900,900],"radius":170,"kind":"town","startOwner":"free_traders","population":50},
            {"id":"ashford","name":"Ashford","center":[1500,0],"radius":620,"kind":"city","startOwner":"zombies","population":0},
            {"id":"lakeside","name":"Lake Village","center":[-1500,0],"radius":320,"kind":"village","startOwner":"none","population":14}
        ],
        "neighbours": [["halden","ashford"]]
    }"#;

    fn sample_region() -> (RegionConfig, RegionState) {
        let cfg = RegionConfig::from_json(TEST_REGION).expect("test region json");
        let state = RegionState::new(&cfg, 7);
        (cfg, state)
    }

    #[test]
    fn owner_changed_overrun_raided_record_and_ignore_other_events() {
        let mut days = HashMap::new();
        record_event(
            &mut days,
            3,
            &RegionEvent::Overrun { territory: "halden".into() },
        );
        record_event(
            &mut days,
            4,
            &RegionEvent::OwnerChanged {
                territory: "ashford".into(),
                from: "zombies".into(),
                to: "player".into(),
            },
        );
        record_event(
            &mut days,
            5,
            &RegionEvent::Raided {
                faction: "scrap_raiders".into(),
                territory: "lakeside".into(),
                food_lost: 12.0,
            },
        );
        record_event(
            &mut days,
            6,
            &RegionEvent::HordeMoved {
                from: "ashford".into(),
                to: "halden".into(),
                size: 10.0,
            },
        );
        assert_eq!(days.get("halden"), Some(&3));
        assert_eq!(days.get("ashford"), Some(&4));
        assert_eq!(days.get("lakeside"), Some(&5));
        assert_eq!(days.len(), 3);
    }

    #[test]
    fn event_smoke_fades_out_over_fade_days() {
        let (cfg, mut state) = sample_region();
        let smoke = SmokeConfig { fade_days: 4.0, ..Default::default() };
        let mut days = HashMap::new();
        record_event(&mut days, 10, &RegionEvent::Overrun { territory: "halden".into() });

        state.day = 10;
        let cols = active_columns(&cfg, &state, &days, &smoke);
        assert_eq!(cols.len(), 1);
        assert!((cols[0].strength - 1.0).abs() < 1e-5);
        assert!(!cols[0].thin);

        state.day = 12;
        let cols = active_columns(&cfg, &state, &days, &smoke);
        assert_eq!(cols.len(), 1);
        assert!((cols[0].strength - 0.5).abs() < 1e-5);

        state.day = 14;
        assert!(active_columns(&cfg, &state, &days, &smoke).is_empty());
        prune_old(&mut days, state.day, smoke.fade_days);
        assert!(days.is_empty());
    }

    #[test]
    fn high_threat_adds_thin_column_and_below_threshold_does_not() {
        let (cfg, mut state) = sample_region();
        let smoke = SmokeConfig::default();
        let days = HashMap::new();

        state.territories[0].threat = 0.79;
        state.territories[1].threat = 0.80;
        state.day = 5;

        let cols = active_columns(&cfg, &state, &days, &smoke);
        assert_eq!(cols.len(), 1);
        assert_eq!(cols[0].id, "ashford");
        assert!(cols[0].thin);
        assert!((cols[0].strength - smoke.threat_strength).abs() < 1e-5);
    }

    #[test]
    fn recent_event_keeps_full_column_over_thin_threat() {
        let (cfg, mut state) = sample_region();
        let smoke = SmokeConfig { fade_days: 4.0, ..Default::default() };
        let mut days = HashMap::new();
        record_event(&mut days, 5, &RegionEvent::Raided {
            faction: "scrap_raiders".into(),
            territory: "halden".into(),
            food_lost: 5.0,
        });
        state.territories[0].threat = 0.95;
        state.day = 5;

        let cols = active_columns(&cfg, &state, &days, &smoke);
        assert_eq!(cols.len(), 1);
        assert!(!cols[0].thin);
        assert!((cols[0].strength - 1.0).abs() < 1e-5);
    }

    #[test]
    fn multiple_events_keep_latest_day() {
        let mut days = HashMap::new();
        record_event(&mut days, 5, &RegionEvent::Raided {
            faction: "f".into(),
            territory: "halden".into(),
            food_lost: 1.0,
        });
        record_event(&mut days, 2, &RegionEvent::Overrun { territory: "halden".into() });
        assert_eq!(days.get("halden"), Some(&5));
        record_event(&mut days, 7, &RegionEvent::Overrun { territory: "halden".into() });
        assert_eq!(days.get("halden"), Some(&7));
    }
}
