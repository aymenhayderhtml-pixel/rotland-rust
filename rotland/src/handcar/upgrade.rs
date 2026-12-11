//! Buying the train car upgrades at a station with U, paid in scrap metal.
//! The cargo car adds storage slots at once; the armored car stops zombie boarding and the turret
//! car shoots (train_play/turret.rs, QF).

use engine::Input;
use game::items::Inventory;
use game::handcar::{CarUpgrade, CarUpgrades};
use glam::Vec2;
use winit::keyboard::KeyCode;
use world::rail::RailLine;

use super::HandcarWorld;

const BUY_KEY: KeyCode = KeyCode::KeyU;
const SCRAP: &str = "scrap_metal";
const ORDER: [CarUpgrade; 3] = [CarUpgrade::Armored, CarUpgrade::Turret, CarUpgrade::Cargo];

/// The next upgrade the train does not have yet, in the buying order.
pub fn next_upgrade(ups: &CarUpgrades) -> Option<CarUpgrade> {
    ORDER.into_iter().find(|u| !ups.owns(*u))
}

fn name(up: CarUpgrade) -> &'static str {
    match up {
        CarUpgrade::Armored => "armored",
        CarUpgrade::Turret => "gun turret",
        CarUpgrade::Cargo => "cargo",
    }
}

/// U at a station buys the next car upgrade. Sets `hc.note` with what happened.
pub fn buy_at_station(
    input: &Input,
    hc: &mut HandcarWorld,
    player_xz: Vec2,
    line: &RailLine,
    inventory: Option<&mut Inventory>,
) {
    if !input.pressed(BUY_KEY) || line.station_near(player_xz, hc.cfg.board_radius_m).is_none() {
        return;
    }
    let Some(inv) = inventory else {
        return;
    };
    let Some(up) = next_upgrade(&hc.ups) else {
        hc.note = Some(("The train has every car upgrade.".to_string(), 4.0));
        return;
    };
    let before = inv.count(SCRAP);
    let mut funds = before;
    let text = if hc.ups.buy(up, &mut funds, &hc.cfg.upgrades) {
        inv.remove(SCRAP, before - funds);
        if up == CarUpgrade::Cargo {
            inv.grow_slots(hc.cfg.upgrades.cargo_extra_slots);
        }
        format!("Bought the {} car upgrade.", name(up))
    } else {
        format!("The {} car needs {} scrap metal.", name(up), CarUpgrades::cost(up, &hc.cfg.upgrades))
    };
    hc.note = Some((text, 4.0));
}
