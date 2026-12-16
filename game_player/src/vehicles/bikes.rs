//! Every motorbike in the world (V1): spawn, enter/exit, one step per frame and save.
//!
//! There are only a few bikes (2-3), so they all stay live; no chunk streaming like the cars.

use std::collections::HashMap;

use glam::{Quat, Vec3};

use game_core::items::Inventory;

use crate::vehicles::bike::{Bike, BikeConfig, BikeDrawState, BikeInput, BikeMount};
use crate::vehicles::car::car_tag;
use crate::vehicles::controls::CarInput;

/// How far the player can be from a bike and still get on.
pub const ENTER_REACH_M: f32 = 3.0;

/// What one update produced for the ridden bike (HUD and camera).
#[derive(Clone, Debug, Default)]
pub struct BikeFrame {
    pub ridden_bike_id: Option<String>,
    pub speed_kmh: f32,
}

/// Owns every motorbike.
#[derive(Clone, Debug)]
pub struct Bikes {
    pub config: BikeConfig,
    pub seed: i32,
    live: HashMap<String, Bike>,
    pub ridden_bike_id: Option<String>,
    /// The getting-on in progress (no input until it ends).
    pub mount: Option<BikeMount>,
}

impl Bikes {
    pub fn new(config: BikeConfig) -> Self {
        Self {
            config,
            seed: 0,
            live: HashMap::new(),
            ridden_bike_id: None,
            mount: None,
        }
    }

    pub fn from_repo() -> Result<Self, String> {
        Ok(Self::new(BikeConfig::from_repo()?))
    }

    pub fn has_bike(&self, id: &str) -> bool {
        self.live.contains_key(id)
    }

    pub fn count(&self) -> usize {
        self.live.len()
    }

    pub fn get(&self, id: &str) -> Option<&Bike> {
        self.live.get(id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Bike> {
        self.live.get_mut(id)
    }

    pub fn live(&self) -> impl Iterator<Item = &Bike> {
        self.live.values()
    }

    /// Adds a bike (or replaces the one with this id) and returns it.
    pub fn spawn_bike(
        &mut self,
        id: &str,
        paint: &str,
        at: Vec3,
        yaw: f32,
        fuel: f32,
        health: f32,
    ) -> &mut Bike {
        let mut bike = Bike::new(id, paint, &self.config);
        bike.motion.position = at;
        bike.motion.yaw = yaw;
        bike.tank.set(fuel);
        bike.condition.set(health);
        self.live.insert(id.to_string(), bike);
        self.live.get_mut(id).expect("just inserted")
    }

    /// The nearest bike in reach the player faces, if any.
    pub fn nearest_in_reach(&self, player_pos: Vec3, facing: Vec3, reach: f32) -> Option<&Bike> {
        self.live
            .values()
            .filter(|b| player_pos.distance(b.position()) <= reach)
            .filter(|b| {
                let to = (b.position() - player_pos).normalize_or_zero();
                facing.dot(to) >= -0.2
            })
            .min_by(|a, b| {
                player_pos
                    .distance(a.position())
                    .total_cmp(&player_pos.distance(b.position()))
            })
    }

    /// Gets on the nearest bike in reach. Returns its id.
    pub fn try_enter(&mut self, player_pos: Vec3, facing: Vec3) -> Option<String> {
        if self.ridden_bike_id.is_some() {
            return None;
        }
        let id = self
            .nearest_in_reach(player_pos, facing, ENTER_REACH_M)
            .filter(|b| !b.condition.is_wrecked())?
            .id
            .clone();
        if let Some(bike) = self.live.get_mut(&id) {
            bike.set_driven(true);
        }
        self.ridden_bike_id = Some(id.clone());
        Some(id)
    }

    /// Starts the getting-on timer from where the player stands (`from`, facing `from_yaw`).
    pub fn start_mount(&mut self, from: Vec3, from_yaw: f32) {
        self.mount = Some(BikeMount::new(from, from_yaw, self.config.mount_sec));
    }

    /// Gets off the ridden bike; returns the id and where the rider stands.
    pub fn dismount(&mut self, ground: impl Fn(f32, f32) -> f32) -> Option<(String, Vec3)> {
        self.mount = None;
        let id = self.ridden_bike_id.clone()?;
        let spot = {
            let bike = self.live.get_mut(&id)?;
            let spot = bike.exit_spot(&ground);
            bike.set_driven(false);
            spot
        };
        self.ridden_bike_id = None;
        Some((id, spot))
    }

    /// Advances every bike by one frame; only the ridden one takes the input.
    pub fn update(
        &mut self,
        dt: f32,
        input: &CarInput,
        ground: impl Fn(f32, f32) -> f32,
    ) -> BikeFrame {
        let ridden = self.ridden_bike_id.clone();
        let mut frame = BikeFrame {
            ridden_bike_id: ridden.clone(),
            speed_kmh: 0.0,
        };
        let bike_input = BikeInput {
            throttle: input.throttle,
            brake: input.brake,
            steer: input.steer,
        };
        let cfg = &self.config;
        for (id, bike) in &mut self.live {
            let driven = ridden.as_deref() == Some(id.as_str());
            let ground_y = ground(bike.motion.position.x, bike.motion.position.z);
            let inp = if driven { Some(&bike_input) } else { None };
            bike.step(dt, inp, ground_y, cfg);
            if driven {
                frame.speed_kmh = bike.speed_kmh();
            }
        }
        frame
    }

    /// Throws the rider off the ridden bike after a hard hit; returns the standing spot and
    /// the impact speed (km/h).
    pub fn crash_ridden(&mut self, ground: impl Fn(f32, f32) -> f32) -> Option<(Vec3, f32)> {
        let id = self.ridden_bike_id.clone()?;
        let (spot, impact) = {
            let cfg = &self.config;
            let bike = self.live.get_mut(&id)?;
            let impact = bike.speed_kmh();
            let spot = bike.exit_spot(&ground);
            bike.crash(cfg);
            (spot, impact)
        };
        self.ridden_bike_id = None;
        Some((spot, impact))
    }

    /// Pours a fuel can into the bike.
    pub fn refuel(&mut self, id: &str, inventory: &mut Inventory) -> bool {
        const FUEL_CAN_LITRES: f32 = 10.0; // data: vehicles.json fuelCanLitres
        let Some(bike) = self.live.get_mut(id) else {
            return false;
        };
        if bike.condition.is_wrecked() || bike.tank.fraction() >= 1.0 {
            return false;
        }
        if inventory.remove("fuel_can", 1) {
            bike.tank.add(FUEL_CAN_LITRES);
            true
        } else {
            false
        }
    }

    /// Repairs a bike with one scrap metal from the bag (+50 HP); revives wrecks.
    pub fn repair(&mut self, id: &str, inventory: &mut Inventory) -> bool {
        let Some(bike) = self.live.get_mut(id) else {
            return false;
        };
        if bike.condition.fraction() >= 1.0 {
            return false;
        }
        if inventory.remove("scrap_metal", 1) {
            bike.condition.repair(50.0);
            true
        } else {
            false
        }
    }

    pub fn draw_states(&self) -> Vec<BikeDrawState> {
        self.live
            .values()
            .map(|b| b.draw_state(&self.config))
            .collect()
    }

    /// The ridden bike's camera target: position, rotation, speed (km/h) and physics tag.
    pub fn camera_target(&self) -> Option<(Vec3, Quat, f32, u128)> {
        let id = self.ridden_bike_id.as_deref()?;
        let bike = self.live.get(id)?;
        let rot = Quat::from_rotation_y(bike.yaw());
        Some((
            bike.position() + Vec3::Y * 0.5,
            rot,
            bike.speed_kmh(),
            car_tag(id),
        ))
    }

    pub fn to_save(&self) -> serde_json::Value {
        serde_json::json!({
            "bikes": self.live.values().map(Bike::to_record).collect::<Vec<_>>(),
        })
    }

    pub fn from_save(&mut self, data: &serde_json::Value) {
        self.ridden_bike_id = None;
        self.live.clear();
        let Some(list) = data.get("bikes").and_then(|v| v.as_array()) else {
            return;
        };
        for record in list {
            let Some(id) = record.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let paint = record
                .get("paint")
                .and_then(|v| v.as_str())
                .unwrap_or("black_gold");
            let mut bike = Bike::new(id, paint, &self.config);
            bike.apply_record(record);
            self.live.insert(id.to_string(), bike);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motorbike_data_loads() {
        let cfg = BikeConfig::from_repo().expect("data/motorbike.json must load");
        assert_eq!(cfg.top_speed_kmh, 145.0);
        assert_eq!(cfg.health, 180.0);
        assert_eq!(cfg.paint_jobs.len(), 6);
        assert_eq!(cfg.paint_model("black_gold"), "motorbike_black_gold");
        assert_eq!(cfg.paint_model("no_such_paint"), "motorbike_black_gold");
        assert!(
            (2..=3).contains(&cfg.spawn.count),
            "2-3 starter bikes, got {}",
            cfg.spawn.count
        );
        assert!(!cfg.spawn.paints.is_empty());
    }

    #[test]
    fn bike_burns_fuel_and_saves_its_place() {
        let cfg = BikeConfig::from_repo().expect("data/motorbike.json must load");
        let mut bikes = Bikes::new(cfg.clone());
        bikes.spawn_bike(
            "bike_a",
            "black_gold",
            Vec3::new(10.0, 2.0, -4.0),
            0.5,
            5.0,
            180.0,
        );
        bikes
            .try_enter(Vec3::new(10.0, 2.0, -4.0), Vec3::NEG_Z)
            .expect("gets on the bike");
        let input = CarInput {
            throttle: 1.0,
            ..Default::default()
        };
        for _ in 0..120 {
            bikes.update(1.0 / 60.0, &input, |_, _| 0.0);
        }
        let ridden = bikes.get("bike_a").expect("spawned");
        assert!(
            ridden.tank.litres() < 5.0,
            "the engine burned fuel: {}",
            ridden.tank.litres()
        );
        assert!(ridden.speed() > 0.0, "and the bike moved");
        let save = bikes.to_save();
        let mut loaded = Bikes::new(cfg);
        loaded.from_save(&save);
        let bike = loaded.get("bike_a").expect("restored");
        assert!((bike.position().x - ridden.position().x).abs() < 0.001);
        assert!((bike.position().z - ridden.position().z).abs() < 0.001);
        assert!((bike.tank.litres() - ridden.tank.litres()).abs() < 0.001);
    }

    #[test]
    fn a_hard_hit_throws_the_rider_off() {
        let cfg = BikeConfig::from_repo().expect("data/motorbike.json must load");
        let mut bikes = Bikes::new(cfg);
        bikes.spawn_bike("bike_b", "hazard", Vec3::ZERO, 0.0, 12.0, 180.0);
        bikes.try_enter(Vec3::ZERO, Vec3::NEG_Z).expect("gets on");
        if let Some(bike) = bikes.get_mut("bike_b") {
            bike.motion.speed = 80.0 / 3.6;
        }
        let (_, impact) = bikes.crash_ridden(|_, _| 0.0).expect("crashes");
        assert!(impact > 50.0, "fast enough to crash: {impact}");
        let bike = bikes.get("bike_b").expect("still there");
        assert!(bike.condition.current() < 180.0, "the crash hurt the bike");
        assert!(!bike.is_driven(), "the rider is off");
        assert!(bikes.ridden_bike_id.is_none());
    }
}
