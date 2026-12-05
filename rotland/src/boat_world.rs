//! The boats on the lake: the rowing boats and the one motor boat. Where each one is, how it moves,
//! and where the renderer and maps find it. Rules live in `game_player::boats`; this is the game-loop glue.
//! The motor boat is a normal `Boat` in `boats` (id `MOTOR_BOAT_ID`) with its own `MotorState`.

pub mod motor_repair_ui;
pub mod motor_ride;
pub mod motor_rider;
pub mod motor_hud;
pub mod motor_spots;
pub mod noise_push;
pub mod seated_water;
pub mod river_glue;
#[cfg(test)]
mod motor_ride_real_tests;
#[cfg(test)]
mod motor_ride_tests;
#[cfg(test)]
mod goal_tests;

use game::boats::hold::HoldConfig;
use game::boats::{
    Boat, BoatConfig, BoatControls, BoatKind, MOTOR_BOAT_ID, MotorConfig, MotorState, float_y,
    is_river, restore_motor, step,
};
use game::items::Inventory;
use glam::{Vec2, Vec3};
use serde_json::Value;
use world::LakeLayout;

use motor_spots::{found_now, ground_y, island_beach_spot};

/// All boats in the world: the rowing boats first (dock order), then the motor boat if the lake has an island.
pub struct BoatWorld {
    pub boats: Vec<Boat>,
    cfg: BoatConfig,
    /// `--boat=trip` test route is running: the rower is steered to the far shore (R49-06b).
    pub trip: bool,
    /// The motor boat's own state. A wreck (not repaired) when there is no motor record.
    pub motor: MotorState,
    motor_cfg: MotorConfig,
    /// Engine noise timer for the seated driver (R50-06b1).
    pub motor_noise_timer: motor_ride::NoiseTimer,
    /// The river stretch the river boat rows on (R50-08). None when the world has no such river.
    pub river: Option<crate::boat_river::RiverReach>,
    /// Surface height under the river boat (its float height), refreshed when it moves.
    pub river_level: f32,
    /// The motor boat's hold: its items (R61-13). Saved in the boats save under `"hold"`.
    pub hold: Inventory,
    hold_cfg: HoldConfig,
    /// Tap or hold E at the motor boat (a hold opens the hold, R61-13).
    pub e_hold: crate::storage_hold::HoldKey,
}

/// One boat as the renderer draws it: floor position on the water and yaw, and the model to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatDraw {
    pub pos: Vec3,
    pub yaw: f32,
    pub model: &'static str,
}

impl BoatWorld {
    /// Boats from a save value (`systems.extra["boats"]`), or the dock spots when it is missing.
    /// An old save or a new game gets the motor wreck on the island beach (when the lake has an island).
    pub fn new(lake: &LakeLayout, save_value: Option<&Value>, cfg: BoatConfig) -> Self {
        let motor_cfg = MotorConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("motor_boat.json not loaded, using defaults: {e}");
            MotorConfig::default()
        });
        let mut boats = game::boats::restore(save_value, lake, &cfg);
        let saved_motor_boat = boats
            .iter()
            .position(|b| BoatKind::of(&b.id) == BoatKind::Motor)
            .map(|i| boats.remove(i));
        let motor = restore_motor(save_value).unwrap_or_else(MotorState::wreck);
        if let Some((pos, yaw)) = island_beach_spot(lake) {
            boats.push(saved_motor_boat.unwrap_or(Boat {
                id: MOTOR_BOAT_ID.to_string(),
                pos,
                yaw,
                speed: 0.0,
            }));
        }
        let hold_cfg = crate::storage_hold::load_hold_config();
        let mut hold = Inventory::with_capacity(hold_cfg.slots, hold_cfg.max_weight);
        crate::boat_save::hold_restore(save_value, &mut hold);
        Self {
            boats,
            cfg,
            trip: false,
            motor,
            motor_cfg,
            motor_noise_timer: motor_ride::NoiseTimer::default(),
            river: None,
            river_level: 0.0,
            hold,
            hold_cfg,
            e_hold: Default::default(),
        }
    }

    /// The motor boat hold's size, reach and hold time (`data/motor_boat.json`).
    pub fn hold_cfg(&self) -> &HoldConfig {
        &self.hold_cfg
    }

    /// The tuning every rowing boat uses.
    pub fn cfg(&self) -> &BoatConfig {
        &self.cfg
    }

    /// The tuning of the motor boat.
    pub fn motor_cfg(&self) -> &MotorConfig {
        &self.motor_cfg
    }

    /// The motor boat's `Boat`, when the lake has an island.
    pub fn motor_boat(&self) -> Option<&Boat> {
        self.boats
            .iter()
            .find(|b| BoatKind::of(&b.id) == BoatKind::Motor)
    }

    /// Advances every boat by `dt`. `controls` pairs a boat index with its rowing input;
    /// a boat with no entry gets zero controls (it floats and drifts to a stop).
    pub fn step(&mut self, dt: f32, lake: &LakeLayout, controls: &[(usize, BoatControls)]) {
        for (i, boat) in self.boats.iter_mut().enumerate() {
            // The motor boat moves only while the player is seated (motor_rider): nobody aboard = no change.
            // The river boat moves in `step_river` (river_glue), with the river's rules.
            if BoatKind::of(&boat.id) != BoatKind::Rowing || is_river(&boat.id) {
                continue;
            }
            let input = controls
                .iter()
                .find(|(j, _)| *j == i)
                .map(|(_, c)| *c)
                .unwrap_or_default();
            step(boat, input, dt, lake, &self.cfg);
        }
    }

    /// Puts the motor boat at a spot (used when it is repaired: it floats beside the island).
    pub fn place_motor_boat(&mut self, pos: Vec2, yaw: f32) {
        if let Some(b) = self
            .boats
            .iter_mut()
            .find(|b| BoatKind::of(&b.id) == BoatKind::Motor)
        {
            b.pos = pos;
            b.yaw = yaw;
            b.speed = 0.0;
        }
    }

    /// Marks the motor boat found once the player is within `foundRadiusM` of it. True on that frame.
    pub fn update_found(&mut self, player: Vec2) -> bool {
        let Some(boat) = self.motor_boat() else {
            return false;
        };
        if self.motor.found || !found_now(player, boat.pos, false, &self.motor_cfg) {
            return false;
        }
        self.motor.found = true;
        true
    }

    /// Where each boat is drawn: floor height (`float_y`, or the beach under a wreck) and yaw.
    pub fn instances(&self, lake: &LakeLayout) -> Vec<BoatDraw> {
        let water = float_y(lake);
        self.boats
            .iter()
            .map(|b| {
                let (y, model) = match BoatKind::of(&b.id) {
                    BoatKind::Rowing if is_river(&b.id) => (self.river_level, "rowing_boat"),
                    BoatKind::Rowing => (water, "rowing_boat"),
                    BoatKind::Motor if self.motor.is_wrecked() => {
                        (ground_y(lake, b.pos), "motor_boat_wrecked")
                    }
                    // The repaired hull's model origin is its bottom: draw it lower (LEAD FIXES, R50-06b1)
                    BoatKind::Motor => (water - self.motor_cfg.model_origin_below_waterline_m, "motor_boat"),
                };
                BoatDraw {
                    pos: Vec3::new(b.pos.x, y, b.pos.y),
                    yaw: b.yaw,
                    model,
                }
            })
            .collect()
    }

    /// Where the big map marks the motor boat: its position once found, None before.
    pub fn motor_marker(&self) -> Option<Vec2> {
        if !self.motor.found {
            return None;
        }
        self.motor_boat().map(|b| b.pos)
    }

    /// Flat (x, z) position and yaw of each boat that the maps show: every rowing boat, and the
    /// motor boat only once it is found.
    pub fn map_marks(&self) -> Vec<(Vec2, f32)> {
        self.boats
            .iter()
            // The river boat is on its own river, not on the lake map
            .filter(|b| (BoatKind::of(&b.id) == BoatKind::Rowing && !is_river(&b.id)) || (BoatKind::of(&b.id) == BoatKind::Motor && self.motor.found))
            .map(|b| (b.pos, b.yaw))
            .collect()
    }
}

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
