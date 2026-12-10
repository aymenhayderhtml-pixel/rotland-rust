use game::carts::Carts;
use game::storage::StorageTarget;
use game::{Cars, Inventory};
use glam::Vec2;
use glam::Vec3;

use crate::boat_world::BoatWorld;
use crate::horse_tame_play::flat_dist;
use crate::horse_view::HorseSim;
use crate::{hub_ui, trunk_play};

/// The storage screen closes when the player is farther than this (the car trunk rule, frame_camp.rs).
// new: DECISIONS 2026-12-05 (R61 saddlebags and hold reuse the car trunk's 3.5 m close rule)
pub const CLOSE_DIST_M: f32 = 3.5;

/// What the close rule looks at, measured this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StorageFacts {
    /// Distance from the player to the car, the horse, or the boat (infinite when there is none).
    pub player_dist_m: f32,
    pub horse_saddled: bool,
    pub horse_stopped: bool,
    pub riding: bool,
    pub car_gone: bool,
    /// V10 W5 V4: the cart is gone (never spawned or removed).
    pub cart_gone: bool,
}

impl Default for StorageFacts {
    fn default() -> Self {
        Self {
            player_dist_m: f32::INFINITY,
            horse_saddled: false,
            horse_stopped: false,
            riding: false,
            car_gone: false,
            cart_gone: false,
        }
    }
}

/// The close rule per storage. Car: the car is gone or driven, or the player walked off.
/// Horse: no saddled and stopped horse in reach. Boat: walked off, or the player is riding.
pub fn should_close(target: &StorageTarget, facts: StorageFacts) -> bool {
    let far = facts.player_dist_m > CLOSE_DIST_M;
    match target {
        StorageTarget::Car(_) => facts.car_gone || far,
        StorageTarget::Horse => !facts.horse_saddled || !facts.horse_stopped || far,
        StorageTarget::Boat(_) => far || facts.riding,
        StorageTarget::Cart(_) => facts.cart_gone || far || facts.riding,
    }
}

/// Reads the facts the close rule needs for one open storage.
pub fn close_facts(
    target: &StorageTarget,
    player: Vec3,
    riding: bool,
    cars: Option<&Cars>,
    horse: Option<&HorseSim>,
    boats: Option<&BoatWorld>,
    carts: Option<&Carts>,
) -> StorageFacts {
    let mut facts = StorageFacts {
        riding,
        ..StorageFacts::default()
    };
    match target {
        StorageTarget::Car(id) => match cars.and_then(|c| c.get(id)) {
            Some(car) => {
                facts.player_dist_m = car.body.position.distance(player);
                facts.car_gone = car.is_driven();
            }
            None => facts.car_gone = true,
        },
        StorageTarget::Horse => {
            if let Some(h) = horse {
                facts.horse_saddled = h.care.saddled;
                if let Some(t) = h.tamed.as_ref() {
                    facts.player_dist_m = flat_dist(t.position, player);
                    facts.horse_stopped = t.speed <= h.ride_cfg.mount_max_speed_mps;
                }
            }
        }
        StorageTarget::Boat(_) => {
            // The hold is measured from the motor boat's hull (flat distance); no boat = closed
            let boat = boats.and_then(|bw| bw.motor_boat());
            facts.player_dist_m = boat.map_or(f32::INFINITY, |b| b.pos.distance(Vec2::new(player.x, player.z)));
        }
        StorageTarget::Cart(id) => match carts.and_then(|c| c.get(id)) {
            Some(cart) => facts.player_dist_m = cart.pos.distance(Vec2::new(player.x, player.z)),
            None => facts.cart_gone = true,
        },
    }
    facts
}

/// The E prompt for opening a storage.
pub fn open_prompt(target: &StorageTarget) -> &'static str {
    match target {
        StorageTarget::Car(_) => trunk_play::OPEN_TRUNK_PROMPT,
        StorageTarget::Horse => "[E] Open saddlebags",
        StorageTarget::Boat(_) => "[E] Open boat hold",
        StorageTarget::Cart(_) => "[E] Open cart",
    }
}

/// The store the trunk screen moves items into. `None` when that storage is not there.
pub fn store_mut<'a>(
    target: &StorageTarget,
    cars: Option<&'a mut Cars>,
    horse: Option<&'a mut HorseSim>,
    boats: Option<&'a mut BoatWorld>,
    carts: Option<&'a mut Carts>,
) -> Option<&'a mut Inventory> {
    match target {
        StorageTarget::Car(id) => cars?.get_mut(id).map(|c| &mut c.trunk),
        StorageTarget::Horse => horse.map(|h| &mut h.bags),
        StorageTarget::Boat(_) => boats.map(|b| &mut b.hold),
        StorageTarget::Cart(id) => carts?.get_mut(id).map(|c| &mut c.inventory),
    }
}

/// The store for reading (the screen's list). Same rule as `store_mut`.
pub fn store_ref<'a>(
    target: &StorageTarget,
    cars: Option<&'a Cars>,
    horse: Option<&'a HorseSim>,
    boats: Option<&'a BoatWorld>,
    carts: Option<&'a Carts>,
) -> Option<&'a Inventory> {
    match target {
        StorageTarget::Car(id) => cars?.get(id).map(|c| &c.trunk),
        StorageTarget::Horse => horse.map(|h| &h.bags),
        StorageTarget::Boat(_) => boats.map(|b| &b.hold),
        StorageTarget::Cart(id) => carts?.get(id).map(|c| &c.inventory),
    }
}

/// Opens the trunk screen on a storage key (the same state the car E press sets).
pub fn open_screen(key: String, open_trunk: &mut Option<String>, hub: &mut Option<hub_ui::HubUiState>) {
    *open_trunk = Some(key);
    *hub = Some(hub_ui::HubUiState::new(hub_ui::HubScreen::Trunk));
}
