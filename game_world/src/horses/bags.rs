//! Saddlebags on the tamed horse (R61-02): their size, when they can be opened, and their save value.
//! Pure logic. The numbers come from `data/horse_care.json` (through `CareConfig`).

use game_core::items::{Inventory, InventorySaveData};
use serde_json::Value;

use super::care::{CareConfig, HorseCare};

/// Size of the saddlebags.
#[derive(Clone, Debug, PartialEq)]
pub struct SaddlebagConfig {
    pub slots: usize,
    pub max_weight: f32,
}

impl SaddlebagConfig {
    /// Reads the saddlebag numbers from the horse care config.
    pub fn from_care(cfg: &CareConfig) -> SaddlebagConfig {
        SaddlebagConfig {
            slots: cfg.saddlebag_slots,
            max_weight: cfg.saddlebag_max_weight,
        }
    }
}

/// The saddlebags open only on a saddled horse that is standing still.
/// `horse_stopped` is computed by the caller from the horse speed and the stopped limit in
/// `data/horse_ride.json` (`mount` rule).
pub fn can_open(care: &HorseCare, horse_stopped: bool) -> bool {
    care.saddled && horse_stopped
}

/// The save value of the saddlebag contents (the same shape as a bag save).
pub fn bags_to_save(bags: &Inventory) -> Value {
    serde_json::to_value(bags.save()).unwrap_or(Value::Null)
}

/// Reads the saddlebag save value. `None` for a missing key or `null` (an old save).
pub fn bags_from_save(v: Option<&Value>) -> Option<InventorySaveData> {
    match v {
        None | Some(Value::Null) => None,
        Some(value) => serde_json::from_value(value.clone()).ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_save_bags_can_open_only_when_saddled_and_stopped() {
        let saddled = HorseCare {
            saddled: true,
            ..HorseCare::default()
        };
        let bare = HorseCare::default();
        assert!(can_open(&saddled, true));
        assert!(!can_open(&bare, true));
        assert!(!can_open(&saddled, false));
        assert!(!can_open(&bare, false));
    }

    #[test]
    fn storage_save_bags_from_save_reads_none_and_null_as_missing() {
        assert!(bags_from_save(None).is_none());
        assert!(bags_from_save(Some(&Value::Null)).is_none());
    }
}
