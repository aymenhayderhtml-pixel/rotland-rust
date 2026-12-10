//! Save and load of the camp member job assignments and the work totals (V10 PG).

use serde_json::{Value, json};

use super::job::JobKind;
use super::state::CampJobsState;

/// Key of the camp jobs in the save file's extra systems.
pub const SAVE_ID: &str = "camp_jobs";

/// Crop growth bonus from the farmers: 1 + per-worker bonus x farmers (0 farmers = no change).
pub fn farm_growth_boost(farmers: u32, per_worker: f32) -> f32 {
    1.0 + farmers as f32 * per_worker.max(0.0)
}

impl CampJobsState {
    /// Writes the assignments (job id per resident index, `null` = no job) and the totals.
    pub fn to_save(&self) -> Value {
        let assignments: Vec<Value> = self
            .assignments
            .iter()
            .map(|a| match a {
                Some(kind) => json!(kind.id()),
                None => Value::Null,
            })
            .collect();
        json!({
            "assignments": assignments,
            "last_hour": self.last_hour,
            "furnace_ore": self.furnace_ore,
            "smelt_remainder": self.smelt_remainder,
            "farm_bonus": self.farm_bonus,
            "repair_total": self.repair_total,
            "guard_hours": self.guard_hours,
            "ingots_total": self.ingots_total,
        })
    }

    /// Reads a save written by `to_save`. Unknown job ids become "no job".
    pub fn from_save(&mut self, data: &Value) -> Result<(), String> {
        let list = data
            .get("assignments")
            .and_then(Value::as_array)
            .ok_or("camp_jobs: no assignments list")?;
        let assignments: Vec<Option<JobKind>> = list
            .iter()
            .map(|v| v.as_str().and_then(JobKind::from_id))
            .collect();
        let num = |key: &str| data.get(key).and_then(Value::as_u64).unwrap_or(0) as u32;
        let float = |key: &str| data.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        self.assignments = assignments;
        self.last_hour = data.get("last_hour").and_then(Value::as_i64);
        self.furnace_ore = num("furnace_ore");
        self.smelt_remainder = num("smelt_remainder");
        self.guard_hours = num("guard_hours");
        self.ingots_total = num("ingots_total");
        self.farm_bonus = float("farm_bonus");
        self.repair_total = float("repair_total");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camp_jobs::CampJobsConfigData;

    #[test]
    fn boost_is_one_without_farmers() {
        assert_eq!(farm_growth_boost(0, 0.25), 1.0);
        assert!((farm_growth_boost(2, 0.25) - 1.5).abs() < 1e-6);
        assert_eq!(farm_growth_boost(2, -1.0), 1.0);
    }

    #[test]
    fn save_round_trip_keeps_jobs_and_totals() {
        let mut a = CampJobsState::new(CampJobsConfigData::default());
        a.assign(0, Some(JobKind::Guard)).unwrap();
        a.assign(2, Some(JobKind::Farm)).unwrap();
        let saved = a.to_save();

        let mut b = CampJobsState::new(CampJobsConfigData::default());
        b.from_save(&saved).unwrap();
        assert_eq!(b.job_of(0), Some(JobKind::Guard));
        assert_eq!(b.job_of(1), None);
        assert_eq!(b.job_of(2), Some(JobKind::Farm));
        assert_eq!(b.worker_count(JobKind::Guard), 1);
    }

    #[test]
    fn damaged_save_is_an_error_and_unknown_job_is_no_job() {
        let mut s = CampJobsState::new(CampJobsConfigData::default());
        assert!(s.from_save(&json!("corrupt")).is_err());
        s.from_save(&json!({"assignments": ["not_a_job", null, "haul"]})).unwrap();
        assert_eq!(s.job_of(0), None);
        assert_eq!(s.job_of(2), Some(JobKind::Haul));
    }
}
