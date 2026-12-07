use game::boats::{Boat, BoatConfig, BoatKind, MotorState, float_y};
use glam::Vec2;

use super::boat_state::BoatWorld;
use super::motor_spots::island_beach_spot;

#[cfg(test)]
mod tests {
    use super::*;

    fn gen_world() -> world::WorldGenerator {
        world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
    }

    fn rowing(bw: &BoatWorld) -> Vec<&Boat> {
        bw.boats
            .iter()
            .filter(|b| BoatKind::of(&b.id) == BoatKind::Rowing)
            .collect()
    }

    #[test]
    fn boat_world_new_gives_one_rowing_boat_per_dock() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        assert_eq!(rowing(&bw).len(), lake.docks.len());
        assert_eq!(rowing(&bw).len(), 3);
    }

    #[test]
    fn boat_world_save_round_trip_keeps_count_and_positions() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let cfg = BoatConfig::default();
        let bw = BoatWorld::new(lake, None, cfg);
        let value = game::boats::to_json_with_motor(&bw.boats, &bw.motor);
        let back = BoatWorld::new(lake, Some(&value), cfg);
        assert_eq!(back.boats.len(), bw.boats.len());
        for (a, b) in bw.boats.iter().zip(&back.boats) {
            assert_eq!(a.id, b.id);
            assert!(a.pos.distance(b.pos) < 1e-4);
            assert!((a.yaw - b.yaw).abs() < 1e-4);
        }
    }

    #[test]
    fn boat_world_zero_controls_stay_put() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
        let before: Vec<Vec2> = bw.boats.iter().map(|b| b.pos).collect();
        for _ in 0..120 {
            bw.step(1.0 / 30.0, lake, &[]);
        }
        for (b, p) in bw.boats.iter().zip(before) {
            assert!(b.pos.distance(p) < 1e-5, "boat moved with zero controls");
            assert_eq!(b.speed, 0.0);
        }
    }

    #[test]
    fn boat_world_instances_sit_at_float_y() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        let draws = bw.instances(lake);
        assert_eq!(draws.len(), bw.boats.len());
        for (d, b) in draws.iter().zip(&bw.boats) {
            if BoatKind::of(&b.id) == BoatKind::Rowing {
                assert_eq!(d.pos.y, float_y(lake));
                assert_eq!(d.model, "rowing_boat");
            }
        }
    }

    #[test]
    fn motor_world_new_puts_the_wreck_on_the_island_beach() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        let motor = bw.motor_boat().expect("seed 42 lake has an island");
        let (spot, _) = island_beach_spot(lake).unwrap();
        assert_eq!(motor.pos, spot);
        assert!(bw.motor.is_wrecked());
        assert_eq!(bw.instances(lake).last().unwrap().model, "motor_boat_wrecked");
    }

    #[test]
    fn motor_world_lake_without_island_has_no_motor_boat() {
        let wgen = gen_world();
        let mut lake = wgen.lake().unwrap().clone();
        lake.island = None;
        let bw = BoatWorld::new(&lake, None, BoatConfig::default());
        assert!(bw.motor_boat().is_none());
        assert_eq!(rowing(&bw).len(), 3);
        assert_eq!(bw.map_marks().len(), 3);
    }

    #[test]
    fn motor_world_old_save_keeps_rowing_boats_and_adds_the_wreck() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let old = serde_json::json!({ "boats": [
            { "id": "dock0", "x": 10.5, "z": -3.25, "yaw": 0.5 },
            { "id": "dock1", "x": 20.0, "z": -4.0, "yaw": 1.0 },
            { "id": "dock2", "x": 30.0, "z": -5.0, "yaw": 1.5 }
        ]});
        let bw = BoatWorld::new(lake, Some(&old), BoatConfig::default());
        let rows = rowing(&bw);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].pos, Vec2::new(10.5, -3.25));
        assert_eq!(rows[2].yaw, 1.5);
        assert!(bw.motor.is_wrecked());
        assert!(bw.motor_boat().is_some());
    }

    #[test]
    fn motor_world_saved_motor_boat_keeps_position_and_state() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
        bw.place_motor_boat(Vec2::new(40.0, -1700.0), 0.75);
        bw.motor = MotorState { repaired: true, health: 55.0, fuel: 7.5, found: true };
        let value = game::boats::to_json_with_motor(&bw.boats, &bw.motor);
        let back = BoatWorld::new(lake, Some(&value), BoatConfig::default());
        assert_eq!(back.motor, bw.motor);
        let m = back.motor_boat().unwrap();
        assert_eq!(m.pos, Vec2::new(40.0, -1700.0));
        assert!((m.yaw - 0.75).abs() < 1e-5);
        assert_eq!(back.instances(lake).last().unwrap().model, "motor_boat");
    }

    #[test]
    fn motor_world_marker_and_map_show_the_motor_boat_only_after_found() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
        assert_eq!(bw.motor_marker(), None);
        assert_eq!(bw.map_marks().len(), 3, "the wreck is not on the map before it is found");
        let far = Vec2::new(1.0e6, 1.0e6);
        assert!(!bw.update_found(far));
        assert_eq!(bw.motor_marker(), None);
        let at = bw.motor_boat().unwrap().pos;
        assert!(bw.update_found(at), "found on the frame the player gets near");
        assert!(bw.motor.found);
        assert_eq!(bw.motor_marker(), Some(at));
        assert_eq!(bw.map_marks().len(), 4);
        assert!(!bw.update_found(at), "found only once");
    }

    #[test]
    fn motor_world_get_in_needs_a_repaired_motor_boat() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        let motor = bw.motor_boat().unwrap();
        assert!(!crate::boat_ride::get_in_allowed(motor, &bw.motor), "a wreck cannot be entered");
        let repaired = MotorState { repaired: true, ..MotorState::default() };
        assert!(crate::boat_ride::get_in_allowed(motor, &repaired), "a repaired boat can be entered");
        assert!(crate::boat_ride::get_in_allowed(&bw.boats[0], &bw.motor));
    }
}

#[cfg(test)]
mod storage_fix_tests {
    use super::*;

    fn lake() -> world::WorldGenerator {
        world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
    }

    #[test]
    fn storage_fix_boat_hold_save_round_trip() {
        let wgen = lake();
        let lake = wgen.lake().unwrap();
        let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
        assert_eq!(bw.hold_cfg().slots, 8, "the hold size comes from motor_boat.json");
        bw.hold.add("carrot", 3);
        let value = crate::boat_save::to_extra(&bw);
        let back = BoatWorld::new(lake, Some(&value), BoatConfig::default());
        assert_eq!(back.hold.count("carrot"), 3, "the hold comes back after a save");
    }

    #[test]
    fn storage_fix_boat_hold_old_save_loads_empty() {
        let wgen = lake();
        let lake = wgen.lake().unwrap();
        let old = serde_json::json!({ "boats": [] });
        let bw = BoatWorld::new(lake, Some(&old), BoatConfig::default());
        assert_eq!(bw.hold.count("carrot"), 0, "a save with no hold key gives an empty hold");
        assert_eq!(bw.hold.slot_count(), 8);
    }

    #[test]
    fn storage_fix_boat_hold_empty_writes_no_key() {
        let wgen = lake();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        let value = crate::boat_save::to_extra(&bw);
        assert!(value.get(crate::boat_save::HOLD_KEY).is_none(), "an empty hold writes no key");
    }
}
