//! The rideable motorbike (V1): data, state, one step, drawing and save.
//!
//! The bike borrows the car's building blocks (fuel tank, health, input, camera and seated
//! rider pose) but has its own two-wheel motion math in `motion.rs`.

use glam::{Mat4, Vec3};
use serde::Deserialize;

use game_core::items::Inventory;
use crate::vehicles::fuel::CarFuel;
use crate::vehicles::health::CarHealth;
use crate::vehicles::parts::{PartKind, PartRepair, PartStatus};

mod motion;
mod mount;

pub use mount::{BikeMount, SEAT_LIFT_M, mount_progress, mount_position, mount_rider_world, mount_yaw};

pub use motion::{
    BikeInput, BikeMotion, BikeMotionConfig, BikeMotionStep, crash_hard, fall_off_damage,
    step_motion,
};

/// One paint job from `data/motorbike.json` `paintJobs`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PaintJob {
    pub id: String,
    pub name: String,
    pub model: String,
    pub bike_modding_level: u32,
}

/// The wheel and wreck models of `data/motorbike.json` `models`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BikeModels {
    pub wheel_front: String,
    pub wheel_rear: String,
    pub wreck: String,
}

impl Default for BikeModels {
    fn default() -> Self {
        Self {
            wheel_front: "motorbike_wheel_front".into(),
            wheel_rear: "motorbike_wheel_rear".into(),
            wreck: "motorbike_wreck".into(),
        }
    }
}

/// Where the starter bikes appear (`data/motorbike.json` `spawn`, V1).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BikeSpawn {
    /// How many bikes a new game places (2-3).
    pub count: usize,
    /// Offset from a settlement centre in the settlement's own axes (x right, z forward).
    pub offset: [f32; 2],
    /// Space between two bikes spawned at the same settlement.
    pub spacing_m: f32,
    /// Share of the tank they start with.
    pub fuel_fraction: f32,
    /// Paint job ids, one per bike (wraps when there are fewer).
    pub paints: Vec<String>,
}

impl Default for BikeSpawn {
    fn default() -> Self {
        Self {
            count: 3,
            offset: [6.0, -14.0],
            spacing_m: 2.4,
            fuel_fraction: 0.6,
            paints: vec!["black_gold".into(), "rust_camo".into(), "hazard".into()],
        }
    }
}

/// Extra motion numbers (`data/motorbike.json` `motion`, V1).
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BikeMotionData {
    /// Slow backup speed.
    pub reverse_speed_kmh: f32,
    /// Engine braking + rolling drag with no throttle.
    pub coast_mps2: f32,
    /// How fast the handlebars turn to the input.
    pub steer_rate: f32,
    /// Radius of the wheel model (visual roll).
    pub wheel_radius_m: f32,
}

impl Default for BikeMotionData {
    fn default() -> Self {
        Self {
            reverse_speed_kmh: 9.0,
            coast_mps2: 3.0,
            steer_rate: 4.0,
            wheel_radius_m: 0.33,
        }
    }
}

/// Everything in `data/motorbike.json` the game reads.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BikeConfig {
    pub mass: f32,
    pub top_speed_kmh: f32,
    pub acceleration_mps2: f32,
    pub brake_mps2: f32,
    pub lean_max_deg: f32,
    pub lean_rate_deg_per_sec: f32,
    pub turn_rate_deg_per_sec: f32,
    pub wheelie_torque: f32,
    pub crash_speed_kmh: f32,
    pub health: f32,
    pub fuel_litres: f32,
    pub fuel_per_km: f32,
    pub rider_seat_height: f32,
    #[serde(default)]
    pub models: BikeModels,
    #[serde(default)]
    pub paint_jobs: Vec<PaintJob>,
    #[serde(default)]
    pub spawn: BikeSpawn,
    #[serde(default)]
    pub motion: BikeMotionData,
    /// Seconds the rider takes to climb on (`data/motorbike.json` `mountSec`).
    #[serde(default = "default_mount_sec")]
    pub mount_sec: f32,
    /// How high the rider lifts over the bike while climbing on (`mountArcM`).
    #[serde(default = "default_mount_arc_m")]
    pub mount_arc_m: f32,
}

fn default_mount_sec() -> f32 {
    0.8 // data: motorbike.json mountSec
}

fn default_mount_arc_m() -> f32 {
    0.5 // data: motorbike.json mountArcM
}

impl BikeConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("motorbike.json: {e}"))
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/motorbike.json");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// The motion numbers, converted to metres and radians.
    pub fn motion_config(&self) -> BikeMotionConfig {
        let top_mps = self.top_speed_kmh / 3.6;
        BikeMotionConfig {
            top_speed_mps: top_mps,
            reverse_speed_mps: self.motion.reverse_speed_kmh / 3.6,
            accel_mps2: self.acceleration_mps2,
            brake_mps2: self.brake_mps2,
            coast_mps2: self.motion.coast_mps2,
            turn_rate_rad: self.turn_rate_deg_per_sec.to_radians(),
            steer_rate: self.motion.steer_rate,
            lean_max_rad: self.lean_max_deg.to_radians(),
            lean_rate: self.lean_rate_deg_per_sec.to_radians(),
            lean_speed_ref: (top_mps * 0.45).max(1.0),
            wheel_radius: self.motion.wheel_radius_m,
            crash_speed_kmh: self.crash_speed_kmh,
        }
    }

    /// The pack model of a paint job id (the default livery when unknown).
    pub fn paint_model(&self, paint: &str) -> &str {
        self.paint_jobs
            .iter()
            .find(|p| p.id == paint)
            .map(|p| p.model.as_str())
            .unwrap_or("motorbike_black_gold")
    }

    /// The paint job for bike number `i` of the spawn list.
    pub fn spawn_paint(&self, i: usize) -> &str {
        if self.spawn.paints.is_empty() {
            return "black_gold";
        }
        &self.spawn.paints[i % self.spawn.paints.len()]
    }
}

/// What one bike step produced.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BikeStepEvents {
    pub engine_on: bool,
    pub out_of_fuel: bool,
    pub moved_m: f32,
    pub speed_kmh: f32,
}

/// The visual draw state of one motorbike for the renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct BikeDrawState {
    pub id: String,
    pub model_name: String,
    pub world_matrix: Mat4,
    pub wheel_front: Mat4,
    pub wheel_rear: Mat4,
    pub driven: bool,
    pub is_wrecked: bool,
}

/// One motorbike in the world.
#[derive(Clone, Debug)]
pub struct Bike {
    pub id: String,
    pub paint: String,
    pub motion: BikeMotion,
    pub tank: CarFuel,
    pub condition: CarHealth,
    pub driven: bool,
    /// Thrown off after a hard hit; getting on again stands it back up.
    pub crashed: bool,
}

impl Bike {
    pub fn new(id: impl Into<String>, paint: impl Into<String>, cfg: &BikeConfig) -> Self {
        Self {
            id: id.into(),
            paint: paint.into(),
            motion: BikeMotion::default(),
            tank: CarFuel::new(cfg.fuel_litres),
            condition: CarHealth::new(cfg.health),
            driven: false,
            crashed: false,
        }
    }

    pub fn position(&self) -> Vec3 {
        self.motion.position
    }

    pub fn yaw(&self) -> f32 {
        self.motion.yaw
    }

    pub fn forward(&self) -> Vec3 {
        self.motion.forward()
    }

    pub fn speed(&self) -> f32 {
        self.motion.speed
    }

    pub fn speed_kmh(&self) -> f32 {
        self.motion.speed_kmh()
    }

    pub fn is_driven(&self) -> bool {
        self.driven
    }

    pub fn set_driven(&mut self, driven: bool) {
        self.driven = driven;
        if driven {
            self.crashed = false;
        } else {
            self.motion.steer = 0.0;
            self.motion.lean = 0.0;
        }
    }

    /// One step: the motion math, then fuel burned in litres per metre.
    pub fn step(
        &mut self,
        dt: f32,
        input: Option<&BikeInput>,
        ground_y: f32,
        cfg: &BikeConfig,
    ) -> BikeStepEvents {
        let mut events = BikeStepEvents::default();
        if self.condition.is_wrecked() || self.crashed {
            self.motion.speed = 0.0;
            return events;
        }
        let mut motion_cfg = cfg.motion_config();
        let effects = self.condition.drive_effects();
        // Worn parts: a weak engine is slower, flat tires steer worse, the tank leaks.
        motion_cfg.top_speed_mps *= effects.top_speed_mul;
        motion_cfg.accel_mps2 *= effects.accel_mul;
        motion_cfg.turn_rate_rad *= effects.grip_mul;
        let controls = input.copied().unwrap_or_default();
        let engine_on = self.driven && !self.tank.is_empty() && effects.can_start;
        // No rider or no fuel: no throttle, only the brakes
        let effective = if engine_on {
            controls
        } else {
            BikeInput {
                throttle: 0.0,
                brake: controls.brake.max(if self.driven { 0.0 } else { 1.0 }),
                steer: controls.steer,
            }
        };
        let before = self.motion.position;
        step_motion(&mut self.motion, &effective, &motion_cfg, ground_y, dt);
        // Flat distance: the height snapping to the ground is not travel
        let moved = self.motion.position - before;
        events.moved_m = moved.x.hypot(moved.z);
        if engine_on {
            let load = 1.0 + controls.throttle.max(0.0) * 0.5;
            self.tank.burn(
                events.moved_m * cfg.fuel_per_km / 1000.0 * load + effects.fuel_leak_lps * dt,
            );
        }
        events.engine_on = engine_on;
        events.out_of_fuel = self.driven && self.tank.is_empty();
        events.speed_kmh = self.speed_kmh();
        events
    }

    /// A soft hit: the bike loses most of its speed but stays up.
    pub fn bump(&mut self) {
        self.motion.speed *= 0.2;
    }

    /// A hard hit: damage, the bike stops and the rider is off (V1 crash = fall off).
    /// Returns the impact speed in km/h.
    pub fn crash(&mut self, cfg: &BikeConfig) -> f32 {
        let impact = self.speed_kmh();
        self.condition
            .damage(fall_off_damage(impact, &cfg.motion_config()));
        self.motion.speed = 0.0;
        self.motion.lean = 0.0;
        self.motion.steer = 0.0;
        self.driven = false;
        self.crashed = true;
        impact
    }

    /// Where the rider stands after getting off: the left side, on the ground.
    pub fn exit_spot(&self, ground: impl Fn(f32, f32) -> f32) -> Vec3 {
        let left = Vec3::new(-self.motion.yaw.cos(), 0.0, self.motion.yaw.sin());
        let spot = self.motion.position + left * 0.9;
        Vec3::new(spot.x, ground(spot.x, spot.z) + 0.05, spot.z)
    }

    /// One row per part for the inspect panel.
    pub fn part_statuses(&self) -> Vec<PartStatus> {
        self.condition.part_statuses()
    }

    /// Uses a part item from the bag on one part.
    pub fn use_part_item(&mut self, kind: PartKind, inventory: &mut Inventory) -> Option<PartRepair> {
        self.condition.use_part_item(kind, inventory)
    }

    pub fn draw_state(&self, cfg: &BikeConfig) -> BikeDrawState {
        let world = Mat4::from_translation(self.motion.position)
            * Mat4::from_rotation_y(self.motion.yaw)
            * Mat4::from_rotation_z(-self.motion.lean);
        let spin = Mat4::from_rotation_x(-self.motion.wheel_spin);
        let wheel_front = world
            * Mat4::from_translation(Vec3::new(0.0, 0.33, -0.72))
            * Mat4::from_rotation_y(-self.motion.steer * 0.5)
            * spin;
        let wheel_rear = world * Mat4::from_translation(Vec3::new(0.0, 0.34, 0.72)) * spin;
        BikeDrawState {
            id: self.id.clone(),
            model_name: cfg.paint_model(&self.paint).to_string(),
            world_matrix: world,
            wheel_front,
            wheel_rear,
            driven: self.driven,
            is_wrecked: self.condition.is_wrecked(),
        }
    }

    /// The rider's world matrix on the bike (root at the footpegs, like the car's seat).
    pub fn rider_world(&self) -> Mat4 {
        let world = Mat4::from_translation(self.motion.position)
            * Mat4::from_rotation_y(self.motion.yaw)
            * Mat4::from_rotation_z(-self.motion.lean);
        world * Mat4::from_translation(Vec3::new(0.0, 0.36, 0.16))
    }

    pub fn to_record(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "paint": self.paint,
            "x": self.motion.position.x,
            "y": self.motion.position.y,
            "z": self.motion.position.z,
            "yaw": self.motion.yaw,
            "fuel": self.tank.litres(),
            "health": self.condition.current(),
            "parts": self.condition.parts_to_save(),
        })
    }

    pub fn apply_record(&mut self, record: &serde_json::Value) {
        let num = |key: &str| record.get(key).and_then(|v| v.as_f64()).map(|v| v as f32);
        if let (Some(x), Some(z)) = (num("x"), num("z")) {
            let y = num("y").unwrap_or(0.0);
            self.motion.position = Vec3::new(x, y, z);
        }
        self.motion.yaw = num("yaw").unwrap_or(0.0);
        if let Some(fuel) = num("fuel") {
            self.tank.set(fuel);
        }
        if let Some(health) = num("health") {
            self.condition.set(health);
        }
        if let Some(paint) = record.get("paint").and_then(|v| v.as_str()) {
            self.paint = paint.to_string();
        }
        if let Some(parts) = record.get("parts") {
            self.condition.parts_from_save(parts);
        }
    }
}
