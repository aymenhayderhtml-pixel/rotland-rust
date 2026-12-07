use game::boats::{distance_to_hull, RIVER_BOAT_ID};
use game::swimming::SwimmingConfig;
use glam::Vec3;
use world::LakeZone;

use crate::boat_river::{exit_point, surface_at};
use crate::boat_world::seated_water::water_for_player;

use super::*;

#[test]
fn river_boat_exit_lands_on_a_dry_bank_within_3m_at_many_points() {
    let (wgen, bw, reach) = setup();
    let cfg = reach.cfg.clone();
    let bw_cfg = *bw.cfg();
    let (start, end) = reach.stretch_arc();
    let mut s = start + 10.0;
    let mut checked = 0;
    let mut dry_count = 0;
    let mut water_count = 0;
    let mut failures = Vec::new();
    while s <= end - 10.0 {
        let (p, yaw) = downstream_at(&reach, s);
        let boat = game::boats::Boat { id: RIVER_BOAT_ID.into(), pos: p, yaw, speed: 0.0 };
        let (stand, dry) = exit_point(&boat, &wgen, &cfg, &bw_cfg);
        let d = distance_to_hull(&boat, stand, &bw_cfg);
        if dry {
            // A dry bank: not river water, within 3 m of the hull
            dry_count += 1;
            if surface_at(&wgen, stand).is_some() || d > cfg.exit_dry_within_m + 1e-3 {
                failures.push((s, dry, d));
            }
        } else {
            // Mid-river: no dry bank in reach, so the shallow water beside the boat (wading, not swimming)
            water_count += 1;
            let depth = surface_at(&wgen, stand).map(|lvl| lvl - wgen.height(stand.x, stand.y));
            if !depth.is_some_and(|dp| (0.0..1.5).contains(&dp)) {
                failures.push((s, dry, d));
            }
        }
        checked += 1;
        s += 100.0;
    }
    println!("river_boat exit: {checked} points, {dry_count} on a dry bank, {water_count} in shallow water");
    assert!(checked >= 25, "checked {checked} points");
    assert!(failures.is_empty(), "exit failures (arc, dry, dist): {failures:?}");
    let _ = bw;
}

#[test]
fn river_boat_moored_spot_can_be_entered_from_the_bank_without_swimming() {
    let (wgen, bw, reach) = setup();
    let boat = bw.boats[river_idx(&bw)].clone();
    let bw_cfg = *bw.cfg();
    let (stand, dry) = exit_point(&boat, &wgen, &reach.cfg, &bw_cfg);
    assert!(dry, "a dry bank beside the mooring spot");
    assert!(
        distance_to_hull(&boat, stand, &bw_cfg) <= bw_cfg.get_in_range_m,
        "the bank spot is in get-in range"
    );
    // Standing on it: the player is not in deep water, and seated water does not drown
    let swim = SwimmingConfig::default();
    let level = surface_at(&wgen, boat.pos).unwrap_or(0.0);
    let res = water_for_player(LakeZone::Land, false, Vec3::new(stand.x, level, stand.y), level, 100.0, false, &swim, DT);
    assert_eq!(res.drowning_damage, 0.0);
}

#[test]
fn river_boat_seated_player_is_dry_over_the_river() {
    let swim = SwimmingConfig::default();
    let pos = Vec3::new(100.0, -2.0, 100.0);
    let res = water_for_player(LakeZone::Deep, true, pos, 10.0, 0.0, false, &swim, DT);
    assert_eq!(res.drowning_damage, 0.0, "seated in the river boat: no drowning");
    assert_eq!(res.stamina_drain, 0.0, "seated: no stamina loss");
}
