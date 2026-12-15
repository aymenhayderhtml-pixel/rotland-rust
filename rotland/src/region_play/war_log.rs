//! Persistent war log and recent-burning tracker for `RegionPlay` (v3 W5-UI).

use std::collections::BTreeMap;

use game::region::RegionEvent;
use serde::{Deserialize, Serialize};

/// Maximum number of region event lines retained in the war log.
pub const MAX_ENTRIES: usize = 60; // new: DECISIONS 2026-12-15 (task W5-UI: keep last 60 region event lines)

/// Number of days a fallen or raided territory stays marked as burning.
pub const BURN_DAYS: i32 = 3; // new: DECISIONS 2026-12-15 (task W5-UI: mark territories fallen/raided in last 3 days)

const SAVE_KEY: &str = "war_log";

/// One recorded region event line with its region day.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WarLogItem {
    pub day: i32,
    pub text: String,
}

/// Rolling log of the last `MAX_ENTRIES` region event lines plus recently burning territories.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WarLog {
    entries: Vec<WarLogItem>,
    /// Territory id -> last region day it fell or was raided.
    burning: BTreeMap<String, i32>,
}

impl WarLog {
    /// Restores the war log from the existing region save object (missing key -> empty log).
    pub fn from_save(val: &serde_json::Value) -> Self {
        val.get(SAVE_KEY)
            .and_then(|v| serde_json::from_value::<Self>(v.clone()).ok())
            .unwrap_or_default()
    }

    /// Writes the war log into the existing region save object without disturbing `RegionState` keys.
    pub fn write_to_save(&self, val: &mut serde_json::Value) {
        if let Some(obj) = val.as_object_mut()
            && let Ok(encoded) = serde_json::to_value(self)
        {
            obj.insert(SAVE_KEY.to_string(), encoded);
        }
    }

    /// Appends one event line for `day`, keeping only the newest `MAX_ENTRIES` lines.
    pub fn push(&mut self, day: i32, text: String) {
        self.entries.push(WarLogItem { day, text });
        if self.entries.len() > MAX_ENTRIES {
            let excess = self.entries.len() - MAX_ENTRIES;
            self.entries.drain(..excess);
        }
    }

    /// Records burning state if `ev` means a territory fell or was raided on `day`.
    pub fn record_event(&mut self, day: i32, ev: &RegionEvent) {
        match ev {
            RegionEvent::Overrun { territory } | RegionEvent::Raided { territory, .. } => {
                self.mark_burning(territory, day);
            }
            RegionEvent::OwnerChanged { territory, to, .. } if to == "zombies" => {
                self.mark_burning(territory, day);
            }
            _ => {}
        }
    }

    fn mark_burning(&mut self, territory: &str, day: i32) {
        let slot = self.burning.entry(territory.to_string()).or_insert(day);
        if day > *slot {
            *slot = day;
        }
        self.burning
            .retain(|_, &mut d| day >= d && day - d <= BURN_DAYS);
    }

    /// Returns `true` if `territory` fell or was raided within the last `BURN_DAYS` days.
    pub fn is_burning(&self, territory: &str, now_day: i32) -> bool {
        self.burning
            .get(territory)
            .is_some_and(|&d| now_day >= d && now_day - d <= BURN_DAYS)
    }

    /// Territory ids currently burning as of `now_day`.
    pub fn burning_ids(&self, now_day: i32) -> Vec<&str> {
        self.burning
            .keys()
            .filter(|id| self.is_burning(id, now_day))
            .map(String::as_str)
            .collect()
    }

    /// Recorded entries in chronological order (oldest first, newest last).
    pub fn entries(&self) -> &[WarLogItem] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::region::{RegionConfig, RegionState};

    #[test]
    fn push_caps_at_sixty_newest_entries() {
        let mut log = WarLog::default();
        for i in 1..=75 {
            log.push(i, format!("event {i}"));
        }
        assert_eq!(log.entries().len(), MAX_ENTRIES);
        assert_eq!(log.entries().first().map(|e| e.day), Some(16));
        assert_eq!(log.entries().last().map(|e| e.day), Some(75));
    }

    #[test]
    fn burning_tracks_overrun_and_raided_for_three_days() {
        let mut log = WarLog::default();
        log.record_event(
            5,
            &RegionEvent::Overrun {
                territory: "halden".into(),
            },
        );
        log.record_event(
            6,
            &RegionEvent::Raided {
                faction: "scrap_raiders".into(),
                territory: "camp".into(),
                food_lost: 10.0,
            },
        );
        log.record_event(
            6,
            &RegionEvent::HordeMoved {
                from: "city".into(),
                to: "mall".into(),
                size: 12.0,
            },
        );

        assert!(log.is_burning("halden", 5));
        assert!(log.is_burning("halden", 8));
        assert!(!log.is_burning("halden", 9));
        assert!(log.is_burning("camp", 9));
        assert!(!log.is_burning("mall", 6));
    }

    #[test]
    fn save_roundtrip_preserves_region_state_and_loads_old_saves() {
        let cfg = RegionConfig::from_json(
            r#"{"territories":[{"id":"camp","name":"Camp","center":[0,0],"radius":100,"kind":"camp","startOwner":"player","population":20}]}"#,
        )
        .unwrap();
        let state = RegionState::new(&cfg, 7);
        let old_save = state.to_save();

        // Old saves with no war_log load cleanly with an empty log.
        let missing = WarLog::from_save(&old_save);
        assert!(missing.entries().is_empty());

        let mut log = WarLog::default();
        log.push(3, "Halden fell to the dead".into());
        log.record_event(
            3,
            &RegionEvent::Overrun {
                territory: "halden".into(),
            },
        );
        let mut combined = old_save;
        log.write_to_save(&mut combined);

        // RegionState still deserializes from the combined save value.
        let restored_state = RegionState::from_save(&cfg, &combined, 7);
        assert_eq!(restored_state, state);

        let restored_log = WarLog::from_save(&combined);
        assert_eq!(restored_log, log);
    }
}
