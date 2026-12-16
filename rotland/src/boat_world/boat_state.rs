use game::boats::hold::HoldConfig;
use game::boats::{
    Boat, BoatConfig, BoatControls, BoatKind, MOTOR_BOAT_ID, MotorConfig, MotorState, float_y,
    is_river, restore_motor, step,
};
use game::items::Inventory;
use glam::{Vec2, Vec3};
use serde_json::Value;
use world::LakeLayout;

use super::motor_spots::{found_now, ground_y, island_beach_spot};

/// All boats in the world: the rowing boats first (dock order), then the motor boat if the lake has an island.
pub struct BoatWorld {
    pub boats: Vec<Boat>,
    pub(super) cfg: BoatConfig,
    /// `--boat=trip` test route is running: the rower is steered to the far shore (R49-06b).
    pub trip: bool,
    /// The motor boat's own state. A wreck (not repaired) when there is no motor record.
    pub motor: MotorState,
    pub(super) motor_cfg: MotorConfig,
    /// Engine noise timer for the seated driver (R50-06b1).
    pub motor_noise_timer: super::motor_ride::NoiseTimer,
    /// The river stretch the river boat rows on (R50-08). None when the world has no such river.
    pub river: Option<crate::boat_river::RiverReach>,
    /// Surface height under the river boat (its float height), refreshed when it moves.
    pub river_level: f32,
    /// The motor boat's hold: its items (R61-13). Saved in the boats save under `"hold"`.
    pub hold: Inventory,
    pub(super) hold_cfg: HoldConfig,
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
            motor_noise_timer: super::motor_ride::NoiseTimer::default(),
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

    /// Every boat (rowing, river and motor, found or not) with its id and x, z position. For `near`.
    pub fn all_spots(&self) -> Vec<(String, Vec2)> {
        self.boats.iter().map(|b| (b.id.clone(), b.pos)).collect()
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
