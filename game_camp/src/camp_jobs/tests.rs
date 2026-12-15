//! Tests for the camp jobs: assignment caps and the per-hour effects.

use glam::Vec3;
use game_core::items::Inventory;

use super::*;

fn config() -> CampJobsConfigData {
    CampJobsConfigData::from_repo().expect("data/camp_jobs.json")
}

fn state() -> CampJobsState {
    CampJobsState::new(config())
}

fn storage() -> Inventory {
    Inventory::with_capacity(24, 1000.0)
}

#[test]
fn data_file_loads_and_has_every_job() {
    let cfg = config();
    for kind in JobKind::ALL {
        let job = cfg.job(kind);
        assert!(!job.name.is_empty(), "{} needs a name", kind.id());
        assert!(job.max_workers >= 1, "{} needs workers", kind.id());
    }
    assert_eq!(JobKind::ALL.len(), 5);
    assert_eq!(JobKind::from_id("guard"), Some(JobKind::Guard));
    assert_eq!(JobKind::from_id("nope"), None);
}

#[test]
fn missing_job_falls_back() {
    let jobs = CampJobsState::new(CampJobsConfigData::default());
    assert_eq!(jobs.job_def(JobKind::Haul).spot, JobKind::Haul.fallback_spot());
    assert_eq!(jobs.job_def(JobKind::Farm).max_workers, 2);
}

#[test]
fn assign_enforces_max_workers() {
    let mut jobs = state();
    let max = jobs.job_def(JobKind::Guard).max_workers;
    for worker in 0..max {
        jobs.assign(worker, Some(JobKind::Guard)).expect("free slot");
    }
    assert!(jobs.assign(max, Some(JobKind::Guard)).is_err());
    jobs.assign(0, None).expect("clear");
    assert!(jobs.assign(max, Some(JobKind::Guard)).is_ok());
}

#[test]
fn assign_replaces_existing_job() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Farm)).expect("farm");
    jobs.assign(0, Some(JobKind::Smelt)).expect("smelt");
    assert_eq!(jobs.worker_count(JobKind::Farm), 0);
    assert_eq!(jobs.worker_count(JobKind::Smelt), 1);
    assert_eq!(jobs.job_of(0), Some(JobKind::Smelt));
}

#[test]
fn each_hour_pays_once() {
    let mut jobs = state();
    let mut bag = storage();
    let mut wall = 100.0;
    assert!(jobs.tick_hour(5, &mut bag, &mut wall, 120.0).is_some());
    assert!(jobs.tick_hour(5, &mut bag, &mut wall, 120.0).is_none());
    assert!(jobs.tick_hour(6, &mut bag, &mut wall, 120.0).is_some());
}

#[test]
fn morale_speed_scales_the_hourly_payout() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Farm)).expect("farm");
    let per = jobs.config().farm_yield_per_hour;
    let mut bag = storage();
    let mut wall = 0.0;
    // One farmer at half morale speed pays half the hour.
    let fx = jobs.tick_hour_scaled(1, &mut bag, &mut wall, 0.0, &[0.5]).expect("hour");
    assert!((fx.farm_bonus - 0.5 * per).abs() < 1e-6);
    // No speed list means full speed, like the old tick_hour.
    let fx = jobs.tick_hour_scaled(2, &mut bag, &mut wall, 0.0, &[]).expect("hour");
    assert!((fx.farm_bonus - per).abs() < 1e-6);
}

#[test]
fn farm_bonus_grows_per_farmer_hour() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Farm)).expect("farm");
    jobs.assign(1, Some(JobKind::Farm)).expect("farm");
    let per = jobs.config().farm_yield_per_hour;
    let mut bag = storage();
    let mut wall = 0.0;
    let fx = jobs.tick_hour(1, &mut bag, &mut wall, 0.0).expect("hour");
    assert!((fx.farm_bonus - 2.0 * per).abs() < 1e-6);
    jobs.tick_hour(2, &mut bag, &mut wall, 0.0).expect("hour");
    assert!((jobs.farm_bonus() - 4.0 * per).abs() < 1e-6);
}

#[test]
fn smelt_turns_hauled_ore_into_ingots() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Haul)).expect("haul");
    jobs.assign(1, Some(JobKind::Smelt)).expect("smelt");
    let mut bag = storage();
    bag.add(CampJobsState::ORE_ITEM, 20);
    let mut wall = 0.0;

    let mut ingots = 0;
    for hour in 0..6 {
        let fx = jobs.tick_hour(hour, &mut bag, &mut wall, 0.0).expect("hour");
        ingots += fx.ingots;
    }
    assert!(ingots > 0, "smelters should make ingots");
    assert_eq!(bag.count(CampJobsState::INGOT_ITEM), ingots);
    assert!(bag.count(CampJobsState::ORE_ITEM) < 20, "ore is used up");
    assert_eq!(jobs.ingots_total(), ingots);
}

#[test]
fn smelt_needs_hauled_ore() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Smelt)).expect("smelt");
    let mut bag = storage();
    bag.add(CampJobsState::ORE_ITEM, 10);
    let mut wall = 0.0;
    let fx = jobs.tick_hour(1, &mut bag, &mut wall, 0.0).expect("hour");
    assert_eq!(fx.ingots, 0, "no hauler means no ore at the furnace");
    assert_eq!(bag.count(CampJobsState::ORE_ITEM), 10);
}

#[test]
fn repair_heals_walls_up_to_max() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Repair)).expect("repair");
    let per = jobs.config().repair_hp_per_hour;
    let mut bag = storage();

    let mut wall = 100.0;
    let fx = jobs.tick_hour(1, &mut bag, &mut wall, 200.0).expect("hour");
    assert!((fx.wall_healed - per).abs() < 1e-3);
    assert!((wall - (100.0 + per)).abs() < 1e-3);

    let mut nearly_full = 100.0;
    jobs.tick_hour(2, &mut bag, &mut nearly_full, 105.0).expect("hour");
    assert_eq!(nearly_full, 105.0, "repair stops at max wall HP");

    let mut broken = 0.0;
    jobs.tick_hour(3, &mut bag, &mut broken, 200.0).expect("hour");
    assert!(broken > 0.0, "a breached wall can be repaired back up");
}

#[test]
fn guard_hours_add_up() {
    let mut jobs = state();
    jobs.assign(0, Some(JobKind::Guard)).expect("guard");
    let mut bag = storage();
    let mut wall = 0.0;
    jobs.tick_hour(1, &mut bag, &mut wall, 0.0).expect("hour");
    jobs.tick_hour(2, &mut bag, &mut wall, 0.0).expect("hour");
    assert_eq!(jobs.guard_hours(), 2);
}

#[test]
fn spot_rotates_with_camp_yaw() {
    let jobs = state();
    let [x, z] = jobs.job_def(JobKind::Guard).spot;
    let flat = jobs.spot(JobKind::Guard, Vec3::ZERO, 0.0);
    assert!((flat.x - x).abs() < 1e-5 && (flat.z - z).abs() < 1e-5);

    let turned = jobs.spot(JobKind::Guard, Vec3::ZERO, std::f32::consts::FRAC_PI_2);
    assert!((turned.x - z).abs() < 1e-5);
    assert!((turned.z + x).abs() < 1e-5);
}

#[test]
fn validated_config_rejects_unknown_jobs() {
    let mut cfg = config();
    cfg.jobs.clear();
    assert!(cfg.validate().is_err());
}
