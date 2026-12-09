//! The motor boat's keys, decided here and applied by the caller: E repairs the wreck, T repairs a
//! damaged repaired boat, F pours a fuel can in (the car's keys). Items leave the bag only when the
//! repair or the pour really happens. Prompts show have/need for each item.

use game::boats::{MotorConfig, MotorState, distance_to_hull, repair_cost, try_repair};
use game::items::Inventory;
use glam::Vec2;

use super::BoatWorld;
use super::motor_spots::island_float_spot;

/// The keys pressed this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotorKeys {
    /// E: repairs the wreck.
    pub interact: bool,
    /// T: repairs a damaged, repaired boat.
    pub repair: bool,
    /// F: pours a fuel can in.
    pub fuel: bool,
}

/// What the caller does after one frame of the motor boat keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotorOutcome {
    /// The prompt for the bottom of the screen, when the player stands beside the motor boat.
    pub prompt: Option<String>,
    /// A toast to show (a repair or a pour happened).
    pub toast: Option<String>,
    /// The bag changed: the caller refreshes the hotbar.
    pub bag_changed: bool,
    /// True if a repair succeeded this frame.
    pub repaired: bool,
    /// Distance from the player to the motor boat's hull (infinity when there is no motor boat).
    pub distance: f32,
}

/// `"<title>: scrap metal 2/4, car parts 0/1"`: each item with have and need.
pub fn prompt_text(title: &str, lines: &[(String, u32, u32)]) -> String {
    let parts: Vec<String> = lines
        .iter()
        .map(|(name, have, need)| format!("{name} {have}/{need}"))
        .collect();
    format!("{title}: {}", parts.join(", "))
}

/// Pours one fuel can into the boat when the tank has room. `Some(litres)` means one can is used;
/// `None` means no can is used (no can, or the tank is full).
pub fn pour_result(state: &mut MotorState, cans: u32, cfg: &MotorConfig) -> Option<f32> {
    if cans == 0 || state.fuel >= cfg.tank_litres {
        return None;
    }
    let added = state.add_fuel(cfg.fuel_can_litres, cfg);
    (added > 0.0).then_some(added)
}

/// Handles the motor boat's keys for one frame. `names` gives each item's display name.
pub fn motor_interact(
    bw: &mut BoatWorld,
    inv: &mut Inventory,
    names: &dyn Fn(&str) -> String,
    lake: &world::LakeLayout,
    xz: Vec2,
    keys: MotorKeys,
) -> MotorOutcome {
    let mut out = MotorOutcome {
        distance: f32::INFINITY,
        ..MotorOutcome::default()
    };
    let Some(boat) = bw.motor_boat().cloned() else {
        return out;
    };
    let rowing_cfg = *bw.cfg();
    out.distance = distance_to_hull(&boat, xz, &rowing_cfg);
    if out.distance > rowing_cfg.get_in_range_m {
        return out;
    }
    let mcfg = bw.motor_cfg().clone();
    let mut prompts = Vec::new();
    if bw.motor.is_wrecked() {
        let lines: Vec<(String, u32, u32)> = repair_cost(&bw.motor, &mcfg)
            .into_iter()
            .map(|(item, need)| (names(&item), inv.count(&item), need))
            .collect();
        prompts.push(format!("[E] {}", prompt_text("Repair motor boat", &lines)));
        if keys.interact {
            repair_with_bag(bw, inv, lake, &mcfg, &mut out);
        }
    } else {
        if bw.motor.health < mcfg.max_health {
            let have: Vec<String> = mcfg
                .repair_items
                .iter()
                .map(|r| format!("{} {}", names(&r.item), inv.count(&r.item)))
                .collect();
            prompts.push(format!(
                "[T] Repair motor boat (health {:.0}/{:.0}): {}",
                bw.motor.health,
                mcfg.max_health,
                have.join(", ")
            ));
            if keys.repair {
                repair_with_bag(bw, inv, lake, &mcfg, &mut out);
            }
        }
        if bw.motor.fuel < mcfg.tank_litres {
            let cans = inv.count("fuel_can");
            let line = prompt_text("Fuel motor boat", &[(names("fuel_can"), cans, 1)]);
            prompts.push(if cans > 0 {
                format!("[F] {line}")
            } else {
                line
            });
            if keys.fuel
                && let Some(litres) = pour_result(&mut bw.motor, cans, &mcfg)
            {
                inv.remove("fuel_can", 1);
                out.bag_changed = true;
                out.toast = Some(format!("Poured in {litres:.0} litres"));
            }
        }
    }
    if !prompts.is_empty() {
        out.prompt = Some(prompts.join("   "));
    }
    out
}

/// Repairs with the items in the bag (all of the wreck list, or one damaged-boat item). Removes
/// exactly the items the repair used.
fn repair_with_bag(
    bw: &mut BoatWorld,
    inv: &mut Inventory,
    lake: &world::LakeLayout,
    mcfg: &MotorConfig,
    out: &mut MotorOutcome,
) {
    let was_wrecked = bw.motor.is_wrecked();
    let Some(items) = try_repair(&mut bw.motor, &|id| inv.count(id), mcfg) else {
        return;
    };
    for (item, n) in items {
        inv.remove(&item, n);
    }
    // A repaired wreck floats beside the island
    if was_wrecked && let Some((pos, yaw)) = island_float_spot(lake, &mcfg.hull) {
        bw.place_motor_boat(pos, yaw);
    }
    out.bag_changed = true;
    out.repaired = true;
    out.toast = Some(if was_wrecked {
        "Motor boat repaired".to_string()
    } else {
        format!("Motor boat repaired (health {:.0})", bw.motor.health)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::boats::BoatConfig;

    fn cfg() -> MotorConfig {
        MotorConfig::from_repo().unwrap_or_default()
    }

    /// A new world on seed 42 (the lake has the island); the generator must outlive the world.
    fn lake_world() -> world::WorldGenerator {
        world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
    }

    #[test]
    fn motor_world_prompt_text_is_exact() {
        let lines = vec![
            ("scrap metal".to_string(), 2, 4),
            ("car parts".to_string(), 0, 1),
            ("battery".to_string(), 1, 1),
        ];
        assert_eq!(
            prompt_text("Repair motor boat", &lines),
            "Repair motor boat: scrap metal 2/4, car parts 0/1, battery 1/1"
        );
    }

    #[test]
    fn motor_world_fuel_prompt_text_is_exact() {
        let lines = vec![("fuel can".to_string(), 0, 1)];
        assert_eq!(prompt_text("Fuel motor boat", &lines), "Fuel motor boat: fuel can 0/1");
    }

    #[test]
    fn motor_world_pour_uses_one_can_only_with_room() {
        let cfg = cfg();
        let mut full = MotorState {
            repaired: true,
            health: 100.0,
            fuel: cfg.tank_litres,
            found: true,
        };
        assert_eq!(pour_result(&mut full, 3, &cfg), None, "a full tank must not use a can");
        assert_eq!(full.fuel, cfg.tank_litres);
        let mut empty = MotorState {
            repaired: true,
            health: 100.0,
            fuel: 0.0,
            found: true,
        };
        assert_eq!(pour_result(&mut empty, 0, &cfg), None, "no can, no pour");
        let got = pour_result(&mut empty, 1, &cfg).expect("one can with room");
        assert!((got - cfg.fuel_can_litres).abs() < 1e-4);
    }

    #[test]
    fn motor_world_repair_removes_exactly_the_listed_items() {
        let wgen = lake_world();
        let mut bw = BoatWorld::new(wgen.lake().unwrap(), None, BoatConfig::default());
        // Stand beside the wreck: the hull centre is the motor boat's position
        let spot = bw.motor_boat().unwrap().pos;
        let names = |id: &str| id.replace('_', " ");
        let mut inv = Inventory::new();
        inv.add("scrap_metal", 4);
        inv.add("car_parts", 1);
        let none = motor_interact(&mut bw, &mut inv, &names, wgen.lake().unwrap(), spot, MotorKeys::default());
        assert!(none.prompt.as_deref().unwrap_or("").starts_with("[E] Repair motor boat"));
        assert!(!bw.motor.repaired);
        // Missing battery: nothing removed, nothing repaired
        let short = motor_interact(
            &mut bw,
            &mut inv,
            &names,
            wgen.lake().unwrap(),
            spot,
            MotorKeys { interact: true, ..MotorKeys::default() },
        );
        assert!(!short.bag_changed);
        assert!(!bw.motor.repaired);
        assert_eq!(inv.count("scrap_metal"), 4);
        inv.add("battery", 1);
        let done = motor_interact(
            &mut bw,
            &mut inv,
            &names,
            wgen.lake().unwrap(),
            spot,
            MotorKeys { interact: true, ..MotorKeys::default() },
        );
        assert!(done.bag_changed);
        assert!(bw.motor.repaired);
        assert_eq!(inv.count("scrap_metal"), 0);
        assert_eq!(inv.count("car_parts"), 0);
        assert_eq!(inv.count("battery"), 0);
    }

    #[test]
    fn motor_world_far_from_motor_boat_no_prompt() {
        let wgen = lake_world();
        let mut bw = BoatWorld::new(wgen.lake().unwrap(), None, BoatConfig::default());
        let mut inv = Inventory::new();
        let names = |id: &str| id.to_string();
        let far = Vec2::new(1.0e6, 1.0e6);
        let out = motor_interact(&mut bw, &mut inv, &names, wgen.lake().unwrap(), far, MotorKeys::default());
        assert_eq!(out.prompt, None);
    }
}
