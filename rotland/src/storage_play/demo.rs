use glam::{Vec2, Vec3};
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::storage::StorageTarget;

use crate::app::state::{ActorsState, UiState};
use crate::app::test_flags::StorageDemo;

use super::rules::{CLOSE_DIST_M, open_screen};

/// Id of the saddled test horse of `--storage=saddlebags` (a test id, not a wild uid).
const STORAGE_TEST_HORSE_ID: u64 = 4_000_000_001;
/// Id of the parked test car of `--storage=car` when no car is near (a test id).
const STORAGE_TEST_CAR_ID: &str = "storage_demo_car";
/// The test items put into the saddlebags and the boat hold. All three are light enough for both.
pub(super) const DEMO_ITEMS: [&str; 3] = ["bandage", "canned_beans", "wood"];
/// How far in front of the player the demo horse, boat and car are placed.
// new: DECISIONS 2026-12-05 (test demo: 2 m east of the player, inside the 3.5 m close rule)
const DEMO_OFFSET_M: f32 = 2.0;

/// The column heading of the storage's contents. No storage (the car trunk default) reads "In the trunk".
pub fn list_label(target: Option<&StorageTarget>) -> &'static str {
    match target {
        None | Some(StorageTarget::Car(_)) => "In the trunk",
        Some(StorageTarget::Horse) => "In the saddlebags",
        Some(StorageTarget::Boat(_)) => "In the boat hold",
        Some(StorageTarget::Cart(_)) => "In the cart",
        Some(StorageTarget::Raft(_)) => "In the raft hold",
    }
}

/// Where the `--storage=car` test car is parked: beside the player, in reach of the trunk screen.
pub fn demo_car_spot(player: Vec3) -> Vec3 {
    Vec3::new(player.x + DEMO_OFFSET_M, player.y + 1.0, player.z)
}

/// `--storage=car|saddlebags|hold` (R61-08 pictures, test only): opens the trunk screen on a storage.
/// Car: the first parked car within reach, or a test car parked 2 m east. Saddlebags: a saddled
/// tamed horse 2 m east of the player, with three items in its bags. Hold: a repaired motor boat
/// 2 m east, with three items in its hold.
pub fn apply_storage_demo(demo: Option<&StorageDemo>, actors: &mut ActorsState, ui: &mut UiState) {
    let Some(demo) = demo else {
        return;
    };
    let player = actors.player;
    match demo {
        StorageDemo::Car => {
            let Some(cars) = actors.cars.as_mut() else {
                log::warn!("--storage=car: no car system");
                return;
            };
            let near = cars
                .live_cars()
                .find(|c| !c.is_driven() && c.body.position.distance(player) < CLOSE_DIST_M)
                .map(|c| c.id.clone());
            let id = match near {
                Some(id) => id,
                None => {
                    let cfg = cars.config.clone();
                    let at = demo_car_spot(player);
                    let fuel = cfg.camp_fuel_frac * cfg.tank_litres;
                    cars.spawn_car(STORAGE_TEST_CAR_ID, &cfg.camp_colour, at, 0.0, fuel, cfg.health);
                    STORAGE_TEST_CAR_ID.to_string()
                }
            };
            log::info!("--storage=car: trunk of {id} open");
            open_screen(id, &mut actors.open_trunk, &mut ui.hub);
        }
        StorageDemo::Saddlebags => {
            let Some(view) = actors.horses.as_mut() else {
                log::warn!("--storage=saddlebags: no horse system");
                return;
            };
            let sim = &mut view.sim;
            sim.care.saddled = true;
            sim.tamed = Some(TamedHorse {
                id: STORAGE_TEST_HORSE_ID,
                wild_uid: None,
                coat: HorseCoat::Bay,
                name: "Bay horse".to_string(),
                mode: HorseMode::Stay,
                position: Vec3::new(player.x + DEMO_OFFSET_M, player.y, player.z),
                yaw: 0.0,
                clip: "idle".to_string(),
                speed: 0.0,
            });
            sim.tamed_draw_clip = "idle".to_string();
            for id in DEMO_ITEMS {
                sim.bags.add(id, 1);
            }
            log::info!("--storage=saddlebags: saddled horse 2 m east, three items in the bags");
            open_screen(StorageTarget::Horse.key(), &mut actors.open_trunk, &mut ui.hub);
        }
        StorageDemo::Hold => {
            let Some(bw) = actors.boats.as_mut() else {
                log::warn!("--storage=hold: no boat system");
                return;
            };
            // The motor boat, repaired, floats 2 m east of the player with three items in the hold
            let yaw = bw.motor_boat().map_or(0.0, |b| b.yaw);
            bw.motor.repaired = true;
            bw.motor.health = bw.motor_cfg().max_health;
            bw.place_motor_boat(Vec2::new(player.x + DEMO_OFFSET_M, player.z), yaw);
            for id in DEMO_ITEMS {
                bw.hold.add(id, 1);
            }
            log::info!("--storage=hold: motor boat 2 m east, three items in the hold");
            open_screen(StorageTarget::Boat(game::boats::MOTOR_BOAT_ID.to_string()).key(), &mut actors.open_trunk, &mut ui.hub);
        }
    }
}
