use glam::{Mat4, Quat, Vec3};
use physics::PhysicsWorld;

use game_core::items::Inventory;
use crate::vehicles::armor::{ArmorEffects, ArmorKind, VehicleArmor, VehicleArmorConfig};
use crate::vehicles::body::{CarBody, HUB_REST};
use crate::vehicles::config::VehicleConfigData;
use crate::vehicles::controls::{CarControls, CarInput};
use crate::vehicles::fuel::CarFuel;
use crate::vehicles::health::CarHealth;
use crate::vehicles::parts::{PartKind, PartRepair, PartStatus};
use crate::vehicles::zombie_damage::CarDamageBox;

mod step;

/// Radius of the wheel `.glb` the renderer draws (the 4x4's chunky off-road tyre).
pub const VISUAL_WHEEL_RADIUS: f32 = 0.34;
pub const NOISE_INTERVAL: f32 = 0.5;
/// Distance from the car centre to the rear hitch point where a trailer hooks on.
// new: DECISIONS 2026-12-10 (rear wheels sit at z 1.26, the bumper about 0.94 m behind them)
pub const REAR_HITCH_M: f32 = 2.2;

/// Visual draw state of a car for the engine renderer.
#[derive(Clone, Debug, PartialEq)]
pub struct CarDrawState {
    pub id: String,
    pub colour: String,
    pub model_name: String,
    pub world_matrix: Mat4,
    pub wheel_matrices: [Mat4; 4],
    /// Driver door swing, 0.0 shut .. 1.0 fully open.
    pub door_open: f32,
    /// Rear tailgate swing, 0.0 shut .. 1.0 fully open.
    pub trunk_open: f32,
    pub lights_on: bool,
    pub braking: bool,
    pub reversing: bool,
    pub engine_on: bool,
    pub engine_rpm: f32,
    pub health_fraction: f32,
    pub is_wrecked: bool,
    /// Fitted armor models with where they sit in the world (V2).
    pub armor_parts: Vec<(String, Mat4)>,
}

/// Events produced by a car step.
#[derive(Clone, Debug, Default)]
pub struct CarStepEvents {
    pub noise_made: Option<(Vec3, f32)>,
    pub honk: bool,
    pub engine_rpm: f32,
    /// How hard the car hit something (0 = no crash, up to 1.0).
    pub crash_intensity: f32,
    /// True when a flip recovery was applied this step.
    pub flip_recovered: bool,
}

/// A drivable car entity (port of scripts/Vehicles/Car.cs).
#[derive(Clone, Debug)]
pub struct Car {
    pub id: String,
    pub colour: String,
    pub body: CarBody,
    pub tank: CarFuel,
    pub condition: CarHealth,
    pub trunk: Inventory,
    pub controls: CarControls,
    pub lights_on: bool,
    pub spin: [f32; 4],
    pub driven: bool,
    pub driver_id: Option<u64>,
    /// Driver door swing, 0.0 shut .. 1.0 open (animated towards `door_hold_timer`).
    pub door_open: f32,
    /// Seconds left keeping the door open (set when the driver gets in or out).
    door_hold_timer: f32,
    /// Rear tailgate swing, 0.0 shut .. 1.0 open.
    pub trunk_open: f32,
    /// Whether the tailgate should swing open (the trunk screen being open).
    pub trunk_target_open: bool,
    /// Lights: braking this frame (driven + brake input, opposing throttle, or handbrake at speed).
    pub braking: bool,
    /// Lights: reversing under power (moving backward, or throttle into reverse).
    pub reversing: bool,
    /// Engine is running (driven, fuel left, not wrecked).
    pub engine_on: bool,
    /// Engine load, smoothed toward the step's rpm event (0 when the engine is off).
    pub engine_rpm: f32,
    noise_timer: f32,
    manual_lights: Option<bool>,
    /// Stripped for parts: a wreck that gave everything it had (V3).
    pub salvaged: bool,
    /// Seconds of a stall left (engine part too weak).
    stall_left: f32,
    /// Countdown to the next stall roll.
    stall_timer: f32,
    /// Cheap roll state for the stall chance (not saved).
    stall_roll: u32,
    /// Bolt-on armor fitted at the vehicle bay (V10 W6 V2).
    pub armor: VehicleArmor,
    /// Hull HP before armor plates, from `data/vehicles.json`.
    base_health: f32,
    /// Fuel tank before the extra tank armor, from `data/vehicles.json`.
    base_tank_litres: f32,
    /// Trunk slots before the roof rack armor, from `data/vehicles.json`.
    base_trunk_slots: usize,
    /// Trunk carry weight before the roof rack armor, from `data/vehicles.json`.
    base_trunk_weight: f32,
}

impl Car {
    pub fn new(id: impl Into<String>, colour: impl Into<String>, cfg: &VehicleConfigData) -> Self {
        let trunk = Inventory::with_capacity(cfg.trunk_slots, cfg.trunk_max_weight);
        let id = id.into();
        let tag = car_tag(&id);
        let body = CarBody { self_tag: tag, ..CarBody::new(Vec3::ZERO, Quat::IDENTITY) };
        Self {
            id,
            colour: colour.into(),
            body,
            tank: CarFuel::new(cfg.tank_litres),
            condition: CarHealth::new(cfg.health),
            trunk,
            controls: CarControls::default(),
            lights_on: false,
            spin: [0.0; 4],
            driven: false,
            driver_id: None,
            door_open: 0.0,
            door_hold_timer: 0.0,
            trunk_open: 0.0,
            trunk_target_open: false,
            braking: false,
            reversing: false,
            engine_on: false,
            engine_rpm: 0.0,
            noise_timer: 0.0,
            manual_lights: None,
            salvaged: false,
            stall_left: 0.0,
            stall_timer: 0.0,
            stall_roll: tag as u32,
            armor: VehicleArmor::new(),
            base_health: cfg.health,
            base_tank_litres: cfg.tank_litres,
            base_trunk_slots: cfg.trunk_slots,
            base_trunk_weight: cfg.trunk_max_weight,
        }
    }

    pub fn is_driven(&self) -> bool {
        self.driven
    }

    /// The car's forward direction flattened onto the ground plane.
    pub fn flat_forward(&self) -> Vec3 {
        let fwd = self.body.rotation * -Vec3::Z;
        Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero()
    }

    /// The car's heading on the ground plane (the player's yaw convention: forward is `(-sin, -cos)`).
    pub fn flat_yaw(&self) -> f32 {
        let f = self.flat_forward();
        (-f.x).atan2(-f.z)
    }

    /// The rear hitch point a car trailer couples to.
    pub fn rear_hitch(&self) -> Vec3 {
        self.body.position - self.flat_forward() * REAR_HITCH_M
    }

    pub fn set_driven(&mut self, driven: bool) {
        // Getting in or out swings the driver door open for a moment
        if self.driven != driven {
            self.door_hold_timer = 0.65;
        }
        self.driven = driven;
        if !driven {
            self.driver_id = None;
            self.controls.clear();
            self.controls.handbrake = true;
        }
    }

    pub fn is_engine_on(&self) -> bool {
        self.driven
            && !self.tank.is_empty()
            && !self.condition.is_wrecked()
            && self.condition.can_start()
    }

    pub fn speed_kmh(&self) -> f32 {
        self.body.speed_kmh()
    }

    pub fn forward_speed(&self) -> f32 {
        self.body.forward_speed()
    }

    pub fn damage_box(&self, cfg: &VehicleConfigData) -> CarDamageBox {
        CarDamageBox::new(
            &self.id,
            self.body.position,
            self.body.rotation,
            cfg.car_half_size(),
            self.condition.is_wrecked(),
        )
    }

    pub fn compression(&self, wheel: usize) -> f32 {
        self.body.compression[wheel.min(3)]
    }

    pub fn is_grounded(&self) -> bool {
        self.body.grounded
    }

    pub fn exit_left_local(&self) -> Vec3 {
        Vec3::new(-2.05, 0.00, -0.30)
    }

    /// True when this car is a wreck that has not been stripped for parts (V3).
    pub fn can_salvage(&self) -> bool {
        self.condition.is_wrecked() && !self.salvaged
    }

    /// Marks a wreck as stripped so it gives no more parts.
    pub fn mark_salvaged(&mut self) {
        self.salvaged = true;
    }

    /// One row per part for the hood inspect panel.
    pub fn part_statuses(&self) -> Vec<PartStatus> {
        self.condition.part_statuses()
    }

    /// Uses a part item from the bag on one part.
    pub fn use_part_item(&mut self, kind: PartKind, inventory: &mut Inventory) -> Option<PartRepair> {
        self.condition.use_part_item(kind, inventory)
    }

    /// The armor's combined effects (ram, grabs, storage, fuel, hull, speed).
    pub fn armor_effects(&self) -> ArmorEffects {
        self.armor.effects()
    }

    /// Fits one armor piece from the bag at the vehicle bay. Returns true when it was fitted.
    pub fn fit_armor(&mut self, kind: ArmorKind, inventory: &mut Inventory) -> bool {
        if !self
            .armor
            .fit_item(kind, inventory, VehicleArmorConfig::shared())
        {
            return false;
        }
        self.sync_armor();
        true
    }

    /// Applies the armor's hull, fuel and trunk numbers. Idempotent, so it is safe on every load.
    fn sync_armor(&mut self) {
        let fx = self.armor.effects();
        self.condition.set_max(fx.max_hp(self.base_health));
        self.tank.set_capacity(fx.fuel_capacity(self.base_tank_litres));
        let want_slots = self.base_trunk_slots + fx.trunk_slots;
        let have_slots = self.trunk.slot_count();
        if want_slots > have_slots {
            self.trunk.grow_slots(want_slots - have_slots);
        } else if want_slots < have_slots {
            self.trunk.shrink_empty_slots(have_slots - want_slots);
        }
        self.trunk
            .set_max_weight(self.base_trunk_weight + fx.trunk_weight_kg);
    }

    /// Advance car logic and physics for one step.
    pub fn step(
        &mut self,
        dt: f32,
        input: Option<&CarInput>,
        is_night: bool,
        cfg: &VehicleConfigData,
        physics: &PhysicsWorld,
    ) -> CarStepEvents {
        let mut events = CarStepEvents::default();

        self.apply_controls(input, cfg, &mut events);
        self.apply_part_stall(dt);

        let effects = self.condition.drive_effects();
        let armor = self.armor.effects();
        let engine_on = self.is_engine_on();
        if engine_on {
            self.burn_fuel(dt, cfg, effects.fuel_leak_lps);
        }

        if effects.is_impaired() || armor.top_speed_mul < 0.999 || armor.accel_mul < 0.999 {
            // Worn parts and heavy armor scale the drive: a weak engine is slower, flats grip less.
            let mut tuned = cfg.clone();
            tuned.top_speed_kmh *= effects.top_speed_mul * armor.top_speed_mul;
            tuned.engine_force *= effects.accel_mul * armor.accel_mul;
            tuned.reverse_force *= effects.accel_mul * armor.accel_mul;
            tuned.grip_mu *= effects.grip_mul;
            self.body.update(dt, &self.controls, engine_on, &tuned, physics);
        } else {
            self.body.update(dt, &self.controls, engine_on, cfg, physics);
        }

        self.apply_crash(cfg, &mut events);

        let fwd_speed = self.update_drive_state(dt, engine_on);

        self.update_doors(dt, fwd_speed);

        if engine_on {
            self.update_engine_noise(dt, cfg, &mut events);
        }

        self.engine_on = engine_on;
        let rpm_target = if engine_on { events.engine_rpm } else { 0.0 };
        self.engine_rpm += (rpm_target - self.engine_rpm) * (dt * 8.0).min(1.0);

        self.lights_on = match self.manual_lights {
            Some(manual) => manual,
            None => engine_on && is_night,
        };

        events
    }

    fn burn_fuel(&mut self, dt: f32, cfg: &VehicleConfigData, leak_lps: f32) {
        let metres = self.forward_speed().abs() * dt;
        let load = self.controls.throttle.abs();
        let per_metre = cfg.litres_per_metre_cruise
            + (cfg.litres_per_metre_full_throttle - cfg.litres_per_metre_cruise) * load;
        self.tank.burn(metres * per_metre + leak_lps.max(0.0) * dt);
    }

    /// A weak engine cuts the throttle now and then (V3).
    fn apply_part_stall(&mut self, dt: f32) {
        if self.stall_left > 0.0 {
            self.stall_left = (self.stall_left - dt).max(0.0);
            self.controls.throttle = 0.0;
            return;
        }
        let chance = self.condition.drive_effects().stall_chance_per_sec;
        if chance <= 0.0 || !self.driven {
            self.stall_timer = 0.0;
            return;
        }
        self.stall_timer -= dt;
        if self.stall_timer <= 0.0 {
            self.stall_timer = 1.0;
            self.stall_roll = self.stall_roll.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let roll = (self.stall_roll >> 8) as f32 / 16_777_216.0;
            if roll < chance {
                self.stall_left = 1.0;
                self.controls.throttle = 0.0;
            }
        }
    }

    pub fn to_record(&self) -> serde_json::Value {
        let p = self.body.position;
        let q = self.body.rotation;
        let trunk_save = serde_json::to_value(self.trunk.save()).unwrap_or(serde_json::json!({"stacks": []}));
        serde_json::json!({
            "id": self.id,
            "colour": self.colour,
            "x": p.x,
            "y": p.y,
            "z": p.z,
            "qx": q.x,
            "qy": q.y,
            "qz": q.z,
            "qw": q.w,
            "fuel": self.tank.litres(),
            "health": self.condition.current(),
            "trunk": trunk_save,
            "parts": self.condition.parts_to_save(),
            "salvaged": self.salvaged,
            "armor": self.armor.to_save(),
        })
    }

    pub fn apply_record(&mut self, record: &serde_json::Value) {
        if let Some(x) = record.get("x").and_then(|v| v.as_f64())
            && let Some(y) = record.get("y").and_then(|v| v.as_f64())
            && let Some(z) = record.get("z").and_then(|v| v.as_f64())
        {
            self.body.position = Vec3::new(x as f32, y as f32, z as f32);
        }
        let qx = record.get("qx").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let qy = record.get("qy").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let qz = record.get("qz").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        let qw = record.get("qw").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32;
        self.body.rotation = Quat::from_xyzw(qx, qy, qz, qw).normalize();
        self.body.linear_velocity = Vec3::ZERO;
        self.body.angular_velocity = Vec3::ZERO;

        // Armor first: it changes the hull, tank and trunk sizes the saved values load into.
        if let Some(armor) = record.get("armor") {
            self.armor.from_save(armor);
        }
        self.sync_armor();

        if let Some(fuel) = record.get("fuel").and_then(|v| v.as_f64()) {
            self.tank.set(fuel as f32);
        }
        if let Some(health) = record.get("health").and_then(|v| v.as_f64()) {
            self.condition.set(health as f32);
        }
        if let Some(trunk_val) = record.get("trunk")
            && let Ok(save_data) = serde_json::from_value(trunk_val.clone())
        {
            self.trunk.load_save(&save_data);
        }
        if let Some(parts) = record.get("parts") {
            self.condition.parts_from_save(parts);
        }
        self.salvaged = record.get("salvaged").and_then(|v| v.as_bool()).unwrap_or(false);
    }

    pub fn draw_state(&self) -> CarDrawState {
        let world_matrix = Mat4::from_rotation_translation(self.body.rotation, self.body.position);
        let mut wheel_matrices = [Mat4::IDENTITY; 4];

        for i in 0..4 {
            let hub = HUB_REST[i];
            let steer = if i <= 1 { self.body.steer_angle } else { 0.0 };
            let is_right = i == 1 || i == 3;
            // At rest the body sits `-compression` under the ground plane, so a wheel centred at
            // VISUAL_WHEEL_RADIUS + compression touches the ground exactly (and follows bumps).
            let local_trans = Mat4::from_translation(Vec3::new(
                hub.x,
                VISUAL_WHEEL_RADIUS + self.body.compression[i],
                hub.z,
            ));
            // The wheel's outer face points -X; mirror the right-hand wheels so it faces +X
            let side_flip = if is_right {
                Mat4::from_rotation_y(std::f32::consts::PI)
            } else {
                Mat4::IDENTITY
            };
            // Forward is -Z, so a forward roll turns the wheel by -spin around +X
            let local_rot = Mat4::from_rotation_y(steer)
                * Mat4::from_rotation_x(-self.spin[i])
                * side_flip;
            wheel_matrices[i] = world_matrix * (local_trans * local_rot);
        }

        // Fitted armor pieces ride on the car body (V2).
        let armor_cfg = VehicleArmorConfig::shared();
        let armor_parts: Vec<(String, Mat4)> = self
            .armor
            .fitted()
            .map(|kind| {
                let up = armor_cfg.upgrade(kind);
                let offset = Vec3::new(up.offset[0], up.offset[1], up.offset[2]);
                (up.model, world_matrix * Mat4::from_translation(offset))
            })
            .collect();

        CarDrawState {
            id: self.id.clone(),
            colour: self.colour.clone(),
            model_name: format!("car_hatchback_{}", self.colour),
            world_matrix,
            wheel_matrices,
            door_open: self.door_open,
            trunk_open: self.trunk_open,
            lights_on: self.lights_on,
            braking: self.braking,
            reversing: self.reversing,
            engine_on: self.engine_on,
            engine_rpm: self.engine_rpm,
            health_fraction: self.condition.fraction(),
            is_wrecked: self.condition.is_wrecked(),
            armor_parts,
        }
    }
}

/// The physics tag of a car's parked box: a stable non-zero hash of its id (FNV-1a).
pub fn car_tag(id: &str) -> u128 {
    let mut h: u128 = 0x6c62272e07bb014262b821756295c58d;
    for b in id.bytes() {
        h ^= b as u128;
        h = h.wrapping_mul(0x0000000001000000000000000000013B);
    }
    h | 1
}
