//! Owner care in the game (R52-08): the horse dealer (buy a horse, buy a saddle), the whistle (H),
//! the E choice next to the tamed horse (feed, saddle, mount, or follow/stay), and the horse's marker
//! on the maps. The rules are in `game_world::horses::care`; this file wires them to the dealer, the
//! bag, the wallet and the tamed horse.

use game::horses::care::{CareConfig, HorseCare, SADDLE_ITEM, buy_horse, pick_name, whistle_ready};
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::economy::Wallet;
use game::Inventory;
use glam::{Vec2, Vec3};
use std::sync::OnceLock;

use world::towns::horse_dealer::{HorseDealerPlace, horse_dealer_spawn};
use world::towns::TownsData;
use world::WorldGenerator;

use crate::horse_view::{FIRST_HORSE_ID, HorseSim};

/// The bought horse's id: one below the wild horse ids, so it never meets a wild herd horse.
// new: DECISIONS 2026-12-03 (the bought horse has no wild twin: its id sits just below FIRST_HORSE_ID)
pub const DEALER_HORSE_ID: u64 = FIRST_HORSE_ID - 1;

/// What E does next to the tamed horse (R52-08 order: feed, saddle, mount, then follow/stay).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TamedAction {
    Feed,
    Saddle,
    Mount,
    Toggle,
}

/// The E choice next to the tamed horse. (a) feed when food is in the bag, the horse is in reach
/// and not full; (b) saddle when a saddle is in the bag and the horse has none; (c) otherwise a
/// saddled horse is mounted, and any other horse toggles follow/stay.
pub fn tamed_action(in_reach: bool, food_in_bag: bool, fed: f32, feed_max: f32, saddle_in_bag: bool, saddled: bool) -> TamedAction {
    if in_reach && food_in_bag && fed < feed_max {
        TamedAction::Feed
    } else if saddle_in_bag && !saddled {
        TamedAction::Saddle
    } else if saddled {
        TamedAction::Mount
    } else {
        TamedAction::Toggle
    }
}

/// True when the bag holds any food the horse eats (`feedRestore` ids).
pub fn food_in_bag(bag: &Inventory, cfg: &CareConfig) -> bool {
    cfg.feed_restore.keys().any(|id| bag.has(id, 1))
}

/// The owned horse's marker for the maps: its position (x, z) and yaw. `None` without a horse.
/// The position is the horse's own, so the marker shows even when the horse is out of loaded chunks.
pub fn horse_map_mark(sim: &HorseSim) -> Option<(Vec2, f32)> {
    sim.tamed.as_ref().map(|t| (Vec2::new(t.position.x, t.position.z), t.yaw))
}

/// The prompt at the dealer: what E buys now.
pub fn dealer_prompt(has_horse: bool, has_saddle: bool, cfg: &CareConfig) -> String {
    if !has_horse {
        format!("[E] Horse dealer: horse ${}", cfg.horse_price)
    } else if !has_saddle {
        format!("[E] Horse dealer: saddle ${}", cfg.saddle_price)
    } else {
        "[E] Horse dealer (you have a horse and a saddle)".to_string()
    }
}

/// Buys a horse at the dealer. It appears at `spot` (3.5 m from the player), tamed, not saddled,
/// with a name picked by `seed`. Refusals come back as the toast text.
pub fn buy_dealer_horse(sim: &mut HorseSim, wallet: &mut Wallet, spot: Vec3, yaw: f32, seed: u64) -> Result<String, String> {
    let cfg = sim.care_cfg.clone();
    buy_horse(wallet, sim.tamed.is_some(), &cfg)?;
    let name = pick_name(seed, &cfg);
    let coats = HorseCoat::all();
    let coat = coats[(seed as usize) % coats.len()];
    sim.tamed = Some(TamedHorse {
        id: DEALER_HORSE_ID,
        wild_uid: None,
        coat,
        name: name.clone(),
        mode: HorseMode::Follow,
        position: spot,
        yaw,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.tamed_draw_clip = "idle".to_string();
    sim.tamed_clock = ("idle".to_string(), 0.0);
    sim.care = HorseCare { fed: cfg.fed_start, saddled: false, name: name.clone() };
    Ok(format!("You bought {name}, a horse. Feed it, then saddle it"))
}

/// Buys a saddle at the dealer (a `saddle` item for the bag). Needs a horse; refusals come back as text.
pub fn buy_dealer_saddle(sim: &HorseSim, wallet: &mut Wallet, bag: &mut Inventory) -> Result<String, String> {
    let cfg = &sim.care_cfg;
    if sim.tamed.is_none() {
        return Err("Buy a horse first".to_string());
    }
    if sim.care.saddled || bag.has(SADDLE_ITEM, 1) {
        return Err("You already have a saddle".to_string());
    }
    let price = cfg.saddle_price;
    if wallet.dollars() < price {
        return Err(format!("A saddle costs ${price}. You have ${}.", wallet.dollars()));
    }
    if !wallet.try_spend(price) {
        return Err("Not enough dollars.".to_string());
    }
    bag.add(SADDLE_ITEM, 1);
    Ok("You bought a saddle. Press E by your horse to saddle it".to_string())
}

/// The H key: the tamed horse comes to the player (Follow). Once per `whistleCooldownSec`.
/// Returns the toast text. A whistle inside the cooldown does nothing.
pub fn whistle(sim: &mut HorseSim) -> String {
    if sim.tamed.is_none() {
        return "You have no horse to whistle for".to_string();
    }
    if !whistle_ready(sim.whistle_cooldown) {
        return "Wait a moment before the next whistle".to_string();
    }
    if let Some(t) = sim.tamed.as_mut() {
        t.mode = HorseMode::Follow;
    }
    sim.whistle_cooldown = sim.care_cfg.whistle_cooldown_sec;
    "Your horse comes to you".to_string()
}

/// The town data (`data/towns.json`), read once.
fn towns_data() -> &'static TownsData {
    static DATA: OnceLock<TownsData> = OnceLock::new();
    DATA.get_or_init(TownsData::load_embedded)
}

/// Every town's horse dealer stand, on the ground of the world (one per town with a gun shop).
pub fn dealer_places(wgen: &WorldGenerator) -> Vec<HorseDealerPlace> {
    let data = towns_data();
    wgen.towns()
        .iter()
        .filter_map(|town| {
            let lot = town.gun_shop_lot()?;
            let ground = wgen.height(lot.pos.x, lot.pos.y);
            horse_dealer_spawn(town, data, ground)
        })
        .collect()
}

/// The dealer stand the player faces: the nearest within `range` m, in front (the shopkeeper rule).
/// Returns the stand and its distance.
pub fn dealer_in_front(
    places: &[HorseDealerPlace],
    player: Vec3,
    facing: Vec3,
    range: f32,
) -> Option<(&HorseDealerPlace, f32)> {
    let flat_fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
    if flat_fwd == Vec3::ZERO {
        return None;
    }
    let mut best: Option<(&HorseDealerPlace, f32)> = None;
    for place in places {
        let to = place.position - player;
        let dist = to.length();
        if dist > range {
            continue;
        }
        let flat_to = Vec3::new(to.x, 0.0, to.z).normalize_or_zero();
        if (flat_to == Vec3::ZERO || flat_to.dot(flat_fwd) >= 0.45) && best.is_none_or(|(_, d)| dist < d) {
            best = Some((place, dist));
        }
    }
    best
}

#[cfg(test)]
mod tests;
