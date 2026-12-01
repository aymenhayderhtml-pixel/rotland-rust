//! Builds the herd simulation's config from `data/horse.json` (shared values) and `data/horse_herds.json`.

use game::horse_herds::HerdStepConfig;
use game::horses::HorseConfig;

/// Herd settings from `data/horse_herds.json`, with the 13 values shared with `horse.json` copied
/// from `HorseConfig`, so one number lives in one file (R51-common LEAD FIXES 5).
pub fn herd_step_config(cfg: &HorseConfig) -> Result<HerdStepConfig, String> {
    let mut step = HerdStepConfig::from_repo()?;
    step.walk_speed_mps = cfg.walk_speed_mps;
    step.trot_speed_mps = cfg.trot_speed_mps;
    step.gallop_speed_mps = cfg.gallop_speed_mps;
    step.sprint_threshold_mps = cfg.sprint_threshold_mps;
    step.scare_sprint_range_m = cfg.scare_sprint_range_m;
    step.loud_noise_min_radius_m = cfg.loud_noise_min_radius_m;
    step.rear_range_m = cfg.rear_range_m;
    step.rear_seconds = cfg.rear_seconds;
    step.flee_seconds = cfg.flee_seconds;
    step.active_radius_m = cfg.active_radius_m;
    step.throttle_radius_m = cfg.throttle_radius_m;
    step.throttle_step_sec = cfg.throttle_step_sec;
    step.max_health = cfg.max_health;
    Ok(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shared value set to an unusual number: a forgotten copy leaves the default and fails.
    #[test]
    fn horse_world_herd_config_gets_all_13_shared_values() {
        let cfg = HorseConfig {
            walk_speed_mps: 1.11,
            trot_speed_mps: 4.22,
            gallop_speed_mps: 9.33,
            sprint_threshold_mps: 5.44,
            scare_sprint_range_m: 17.55,
            loud_noise_min_radius_m: 13.66,
            rear_range_m: 7.77,
            rear_seconds: 0.88,
            flee_seconds: 6.99,
            active_radius_m: 181.0,
            throttle_radius_m: 91.0,
            throttle_step_sec: 0.31,
            max_health: 101.0,
            ..HorseConfig::default()
        };
        let step = herd_step_config(&cfg).expect("horse_herds.json loads");
        assert_eq!(step.walk_speed_mps, 1.11);
        assert_eq!(step.trot_speed_mps, 4.22);
        assert_eq!(step.gallop_speed_mps, 9.33);
        assert_eq!(step.sprint_threshold_mps, 5.44);
        assert_eq!(step.scare_sprint_range_m, 17.55);
        assert_eq!(step.loud_noise_min_radius_m, 13.66);
        assert_eq!(step.rear_range_m, 7.77);
        assert_eq!(step.rear_seconds, 0.88);
        assert_eq!(step.flee_seconds, 6.99);
        assert_eq!(step.active_radius_m, 181.0);
        assert_eq!(step.throttle_radius_m, 91.0);
        assert_eq!(step.throttle_step_sec, 0.31);
        assert_eq!(step.max_health, 101.0);
        // A herd-only value still comes from horse_herds.json
        assert_eq!(step.min_spacing_m, 2.5);
    }
}
