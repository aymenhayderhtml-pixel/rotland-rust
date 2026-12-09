//! V10 N4: the order wheel (hold Z) and the orders given to companions and the dog.
//!
//! The wheel and the order state machine are pure (`game::orders`). This module reads the
//! key, applies the picked order to the existing companion AI (`RecruitOrder` + hold point)
//! and to the dog (`Dogs::set_dog_order`), and keeps moving targets fresh.

use std::collections::HashMap;
use std::sync::OnceLock;

use engine::Input;
use game::guild::RecruitOrder;
use game::orders::{
    MemberOrder, OrderWheel, OrdersConfig, SquadOrder, nearest_point, pick_attack_target,
};
use glam::Vec3;
use winit::keyboard::KeyCode;

use crate::app::state::{ActorsState, KeyMap, PlaySide, WorldState};
use crate::play::PlayState;

/// The player's order state: the wheel and one order per hired companion.
#[derive(Default)]
pub struct CompanionOrders {
    pub wheel: OrderWheel,
    members: HashMap<String, MemberOrder>,
}

impl CompanionOrders {
    pub fn new() -> Self {
        Self::default()
    }
}

/// The shared order numbers from `data/orders.json`.
pub fn config() -> &'static OrdersConfig {
    static CFG: OnceLock<OrdersConfig> = OnceLock::new();
    CFG.get_or_init(|| OrdersConfig::from_repo().unwrap_or_default())
}

fn player_forward(actors: &ActorsState) -> Vec3 {
    actors
        .player_ctrl
        .as_ref()
        .map_or(Vec3::NEG_Z, |p| game::yaw_forward(p.yaw))
}

fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    glam::Vec2::new(a.x - b.x, a.z - b.z).length()
}

/// Nearest loot spot (crate or dropped item) within `radius` of `player`.
fn nearest_loot(player: Vec3, world: &WorldState, play: &PlaySide, radius: f32) -> Option<Vec3> {
    let mut points: Vec<Vec3> = world.near_crates_scratch.iter().map(|c| c.position).collect();
    if let Some(state) = play.play.as_ref() {
        points.extend(state.world_items.items().iter().map(|i| i.position));
    }
    nearest_point(player, &points, radius)
}

/// Which order the existing companion AI runs for a wheel order.
fn member_ai_order(order: SquadOrder) -> RecruitOrder {
    match order {
        SquadOrder::Follow | SquadOrder::Retreat => RecruitOrder::Follow,
        SquadOrder::HoldPosition
        | SquadOrder::AttackTarget
        | SquadOrder::LootNearby
        | SquadOrder::ScoutAhead => RecruitOrder::Hold,
    }
}

/// One frame of the wheel: update it, apply the pick, keep the orders fresh.
#[allow(clippy::too_many_arguments)]
pub fn on_order_input(
    input: &Input,
    keys: &KeyMap,
    dt: f32,
    blocked: bool,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    if blocked {
        play.companion_orders.wheel.cancel();
    } else {
        let held = input.held(keys.order_wheel);
        // Raw mouse motion: the wheel aims the same way whatever the look sensitivity or invert.
        let picked = play
            .companion_orders
            .wheel
            .update(held, input.mouse_delta, dt, config());
        if play.companion_orders.wheel.is_open() {
            // Number keys 1..6 pick a slot without aiming.
            for (slot, key) in [
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
            ]
            .into_iter()
            .enumerate()
            {
                if input.pressed(key) {
                    play.companion_orders.wheel.set_hover(Some(slot));
                }
            }
        }
        if let Some(order) = picked {
            apply_order(order, world, actors, play);
        }
    }
    tick_members(dt, actors, play);
}

/// Gives the picked order to every nearby companion and to the dog.
fn apply_order(
    order: SquadOrder,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    let player = actors.player;
    let forward = player_forward(actors);
    let cfg = config();
    let target = pick_attack_target(
        player,
        forward,
        &actors.zombie_status_scratch,
        cfg.attack_range_m,
    );
    let loot = nearest_loot(player, world, play, cfg.loot_radius_m);

    if let Some(dogs) = actors.dogs.as_mut() {
        dogs.sim.set_dog_order(order, player, forward, target, loot);
    }

    let PlaySide {
        play: play_state,
        companions,
        companion_orders,
        ..
    } = play;
    let Some(play_state) = play_state.as_mut() else {
        return;
    };
    let order_range = companions
        .as_ref()
        .map_or(40.0, |s| s.config().order_range_m); // new: DECISIONS 2026-12-10 (fallback when no squad)
    let members: Vec<(String, Vec3)> = companions
        .as_ref()
        .map(|squad| {
            squad
                .draws()
                .filter(|d| flat_dist(d.position, player) <= order_range)
                .map(|d| (d.id, d.position))
                .collect()
        })
        .unwrap_or_default();
    for (id, pos) in &members {
        let mut m = MemberOrder::new();
        m.apply(order, *pos, player, forward, target, loot, cfg);
        companion_orders.members.insert(id.clone(), m.clone());
        apply_member(id, &m, companions.as_mut(), play_state);
    }
    play_state.show_toast(format!("Squad: {} ({} following)", order.label(), members.len()));
}

/// Pushes one companion order into the existing AI (standing order + hold point).
fn apply_member(
    id: &str,
    m: &MemberOrder,
    squad: Option<&mut game::guild::companion::CompanionSquad>,
    play_state: &mut PlayState,
) {
    if let Err(e) = play_state
        .camp
        .guild
        .set_recruit_order(id, member_ai_order(m.order()))
    {
        log::warn!("order for {id} failed: {e}");
    }
    if let (Some(squad), Some(anchor)) = (squad, m.anchor()) {
        squad.hold_here(id, anchor);
    }
}

/// Per-frame upkeep of the active orders (timers, moving targets).
fn tick_members(dt: f32, actors: &mut ActorsState, play: &mut PlaySide) {
    let player = actors.player;
    let cfg = config();
    let zombies = actors.zombie_status_scratch.as_slice();
    let dog_target = actors
        .dogs
        .as_ref()
        .and_then(|d| d.sim.dog_order_target_id())
        .and_then(|id| live_zombie(id, zombies));
    if let Some(dogs) = actors.dogs.as_mut() {
        dogs.sim.tick_dog_order(dt, player, dog_target);
    }

    let PlaySide {
        play: play_state,
        companions,
        companion_orders,
        ..
    } = play;
    let Some(play_state) = play_state.as_mut() else {
        return;
    };
    let positions: HashMap<String, Vec3> = companions
        .as_ref()
        .map(|squad| squad.draws().map(|d| (d.id, d.position)).collect())
        .unwrap_or_default();
    let mut updates: Vec<(String, MemberOrder)> = Vec::new();
    for (id, m) in companion_orders.members.iter_mut() {
        let pos = positions.get(id).copied().unwrap_or(player);
        let target = m.target_id().and_then(|t| live_zombie(t, zombies));
        let changed = m.step(dt, pos, player, target, cfg).is_some();
        // An attack order follows its target, so it is pushed again every frame.
        if changed || m.order() == SquadOrder::AttackTarget {
            updates.push((id.clone(), m.clone()));
        }
    }
    for (id, m) in updates {
        apply_member(&id, &m, companions.as_mut(), play_state);
    }
}

/// The live zombie with this id, if it is still standing.
fn live_zombie(id: u64, zombies: &[(u64, Vec3, bool)]) -> Option<(u64, Vec3)> {
    zombies
        .iter()
        .find(|(zid, _, dead)| *zid == id && !dead)
        .map(|(zid, pos, _)| (*zid, *pos))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wheel_orders_map_to_the_existing_ai_orders() {
        assert_eq!(member_ai_order(SquadOrder::Follow), RecruitOrder::Follow);
        assert_eq!(member_ai_order(SquadOrder::Retreat), RecruitOrder::Follow);
        for order in [
            SquadOrder::HoldPosition,
            SquadOrder::AttackTarget,
            SquadOrder::LootNearby,
            SquadOrder::ScoutAhead,
        ] {
            assert_eq!(member_ai_order(order), RecruitOrder::Hold);
        }
    }

    #[test]
    fn default_member_order_is_follow() {
        let orders = CompanionOrders::new();
        assert!(orders.members.is_empty());
        assert_eq!(MemberOrder::new().order(), SquadOrder::Follow);
        assert!(!orders.wheel.is_open());
    }
}
