//! Owner care in the game (R52-08): the horse dealer (buy a horse, buy a saddle), the whistle (H),
//! the E choice next to the tamed horse (feed, saddle, mount, or follow/stay), and the horse's marker
//! on the maps. The rules are in `game_world::horses::care`; this file wires them to the dealer, the
//! bag, the wallet and the tamed horse.

use game::horses::care::{CareConfig, HorseCare, SADDLE_ITEM, buy_horse, pick_name, try_barding, try_saddle, whistle_ready};
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game_player::horse_gear::BardingConfig;
use game::economy::Wallet;
use game::Inventory;
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use std::sync::OnceLock;

use world::towns::horse_dealer::{HorseDealerPlace, horse_dealer_spawn};
use world::towns::TownsData;
use world::WorldGenerator;

use crate::horse_ride::request_mount;
use crate::horse_tame_play::follow::purchase_spot;
use crate::horse_tame_play::prompt;
use crate::horse_view::{FIRST_HORSE_ID, HorseSim};

pub mod heal;

/// The toast when a gallop is refused for hunger (R52-10). Shown once per hungry spell.
pub const HUNGRY_TOAST: &str = "Your horse is hungry. It will not gallop until you feed it.";

/// The ground and the solids a bought horse must fit on (`purchase_spot`).
pub struct HorseGround<'a> {
    pub wgen: &'a WorldGenerator,
    pub physics: &'a PhysicsWorld,
    pub ground: &'a dyn Fn(f32, f32) -> f32,
}

/// The bought horse's id: one below the wild horse ids, so it never meets a wild herd horse.
// new: DECISIONS 2026-12-03 (the bought horse has no wild twin: its id sits just below FIRST_HORSE_ID)
pub const DEALER_HORSE_ID: u64 = FIRST_HORSE_ID - 1;

/// What E does next to the tamed horse (R52-08 order: feed, saddle, mount, then follow/stay; R52-10
/// adds the saddling pause, during which E does nothing else).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TamedAction {
    Feed,
    Bandage,
    /// The horse is dead: E does nothing (R53-09).
    Dead,
    Saddle,
    Saddling,
    /// Fit horse barding from the bag (V10 V7).
    Barding,
    Mount,
    Toggle,
}

/// The barding numbers, loaded once from `data/horse_gear.json`.
fn barding_cfg() -> &'static BardingConfig {
    static CFG: OnceLock<BardingConfig> = OnceLock::new();
    CFG.get_or_init(|| {
        BardingConfig::from_repo().unwrap_or(BardingConfig {
            item: "horse_barding".to_string(),
            label: "Horse barding".to_string(),
            // data: horse_gear.json barding
            damage_taken_mul: 0.6,
            craft_cost_items: Vec::new(),
        })
    })
}

/// The E choice next to the tamed horse. (a) feed when food is in the bag, the horse is in reach
/// and not full; (b) saddle when a saddle is in the bag and the horse has none; (while the saddle is
/// going on, `Saddling`); (c) otherwise a saddled horse is mounted, and any other horse toggles
/// follow/stay.
pub fn tamed_action(in_reach: bool, food_in_bag: bool, fed: f32, feed_max: f32, saddle_in_bag: bool, saddled: bool, saddling: bool) -> TamedAction {
    if in_reach && food_in_bag && fed < feed_max {
        TamedAction::Feed
    } else if saddling {
        TamedAction::Saddling
    } else if saddle_in_bag && !saddled {
        TamedAction::Saddle
    } else if saddled {
        TamedAction::Mount
    } else {
        TamedAction::Toggle
    }
}

/// The heal part of E (R53-09), before the saddle rules: feed when food is in reach and the horse
/// has room to eat or is hurt; bandage when it is hurt and a bandage is in the bag. None otherwise.
pub fn heal_action(in_reach: bool, food_in_bag: bool, bandage_in_bag: bool, hurt: bool, fed_has_room: bool) -> Option<TamedAction> {
    if !in_reach {
        None
    } else if food_in_bag && (hurt || fed_has_room) {
        Some(TamedAction::Feed)
    } else if bandage_in_bag && hurt {
        Some(TamedAction::Bandage)
    } else {
        None
    }
}

/// The E press next to the tamed horse (R52-10): the one function the game calls for E (feed,
/// saddle, mount, or follow/stay). `dist` is the flat distance to the horse, `feed_range` the feed
/// reach. Without `press` it only says what E would do. Returns the action and the toast, if any.
pub fn tamed_e(sim: &mut HorseSim, inventory: &mut Inventory, dist: f32, feed_range: f32, press: bool) -> (TamedAction, Option<String>) {
    let cfg = sim.care_cfg.clone();
    let food = food_in_bag(inventory, &cfg);
    let saddle_item = inventory.has(SADDLE_ITEM, 1);
    let in_reach = dist <= feed_range;
    let hurt = sim.danger.hp < sim.danger.max;
    let bandage = inventory.has(&sim.danger_cfg.bandage_item, 1);
    let barding = inventory.has(&barding_cfg().item, 1);
    let action = if sim.danger.is_dead() {
        TamedAction::Dead
    } else if let Some(heal) = heal_action(in_reach, food, bandage, hurt, sim.care.fed < cfg.feed_max) {
        heal
    } else if in_reach && barding && !sim.care.barded {
        TamedAction::Barding
    } else {
        tamed_action(in_reach, food, sim.care.fed, cfg.feed_max, saddle_item, sim.care.saddled, sim.saddling.is_some())
    };
    if !press {
        return (action, None);
    }
    let toast = match action {
        TamedAction::Feed => Some(heal::feed(sim, inventory).unwrap_or_else(|e| e)),
        TamedAction::Bandage => Some(heal::bandage(sim, inventory).unwrap_or_else(|e| e)),
        TamedAction::Dead => None,
        TamedAction::Saddle => Some(start_saddling(sim, inventory)),
        TamedAction::Saddling => Some("The saddle is going on. Wait a moment.".to_string()),
        TamedAction::Barding => Some(fit_barding(sim, inventory)),
        TamedAction::Mount => request_mount(sim, dist).err().map(str::to_string),
        TamedAction::Toggle => {
            let next = match sim.tamed.as_ref().map(|t| t.mode) {
                Some(HorseMode::Follow) => HorseMode::Stay,
                _ => HorseMode::Follow,
            };
            if let Some(t) = sim.tamed.as_mut() {
                t.mode = next;
            }
            Some(prompt::tamed_toggle_toast(next).to_string())
        }
    };
    (action, toast)
}

/// Takes the saddle from the bag and starts the saddling pause (`saddleSeconds`). The horse is
/// saddled when the pause ends (`tick_care`), so mounting waits for it.
fn start_saddling(sim: &mut HorseSim, inventory: &mut Inventory) -> String {
    match try_saddle(&mut sim.care, inventory) {
        Ok(_) => {
            // try_saddle saddles at once; the pause puts the saddle on instead (R52-10)
            sim.care.saddled = false;
            sim.saddling = Some(0.0);
            "You start to saddle the horse".to_string()
        }
        Err(e) => e.to_string(),
    }
}

/// Fits horse barding from the bag (V10 V7): the horse takes less damage from then on.
fn fit_barding(sim: &mut HorseSim, inventory: &mut Inventory) -> String {
    let cfg = barding_cfg();
    match try_barding(&mut sim.care, inventory, &cfg.item) {
        Ok(()) => format!("You fit the {}. Your horse takes less damage", cfg.label),
        Err(e) => e.to_string(),
    }
}

/// The prompt for what E does next to the tamed horse.
pub fn tamed_prompt_for(action: TamedAction, sim: &HorseSim) -> String {
    match action {
        TamedAction::Feed => "[E] Feed the horse".to_string(),
        TamedAction::Bandage => "[E] Bandage the horse".to_string(),
        TamedAction::Dead => "Your horse is dead".to_string(),
        TamedAction::Saddle => "[E] Saddle the horse".to_string(),
        TamedAction::Saddling => "[E] Saddling the horse...".to_string(),
        TamedAction::Barding => "[E] Fit horse barding".to_string(),
        TamedAction::Mount => "[E] Mount the horse".to_string(),
        TamedAction::Toggle => sim.tamed.as_ref().map_or(String::new(), |t| prompt::tamed_prompt(t.mode).to_string()),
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

/// Buys a horse at the dealer (R52-10). The spot is the first free one near `cand` (`purchase_spot`:
/// no wall, water or building in the way). With no free spot the purchase is refused and no money
/// is taken. The horse is tamed, not saddled, with a name picked by `seed`. Refusals come back as text.
pub fn buy_dealer_horse(sim: &mut HorseSim, wallet: &mut Wallet, cand: Vec3, yaw: f32, seed: u64, ground: &HorseGround) -> Result<String, String> {
    let cfg = sim.care_cfg.clone();
    let spot = purchase_spot(ground.wgen, ground.physics, ground.ground, cand)
        .ok_or_else(|| "No room for a horse here. Step aside and try again.".to_string())?;
    buy_horse(wallet, has_living_horse(sim), &cfg)?;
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
    sim.care = HorseCare { fed: cfg.fed_start, saddled: false, barded: false, name: name.clone() };
    // V10 V7: the bought horse's breed sets its saddlebag carry
    crate::horse_ride::breed::apply_carry(sim);
    sim.danger = game::horses::danger::HorseHealth::new(&sim.danger_cfg);
    sim.danger_events.clear();
    Ok(format!("You bought {name}, a horse. Feed it, then saddle it"))
}

/// Buys a saddle at the dealer (a `saddle` item for the bag). Needs a horse; refusals come back as text.
pub fn buy_dealer_saddle(sim: &HorseSim, wallet: &mut Wallet, bag: &mut Inventory) -> Result<String, String> {
    let cfg = &sim.care_cfg;
    if !has_living_horse(sim) {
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
    if sim.danger.is_dead() {
        return heal::DEAD_TEXT.to_string();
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

/// True when the player has a horse that is alive (a dead horse's body does not count: R53-09).
pub fn has_living_horse(sim: &HorseSim) -> bool {
    sim.tamed.is_some() && !sim.danger.is_dead()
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
