//! The per-route herd steps from `play_metro::MetroHerdRuntime::tick`.

use super::*;

pub(super) fn despawn_route(route: u32, zombies: &mut Zombies, route_leader: &mut HashMap<u32, u64>) {
    let ids: Vec<u64> = zombies
        .list
        .iter()
        .filter(|z| z.herd_route == Some(route))
        .map(|z| z.id)
        .collect();
    if !ids.is_empty() {
        zombies.despawn(&ids);
    }
    route_leader.remove(&route);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_route(
    route: u32,
    positions: Vec<Vec3>,
    hard_cap: usize,
    zombies: &mut Zombies,
    speed: f32,
    route_leader: &mut HashMap<u32, u64>,
    herds: &mut StreetHerds,
    player: Vec3,
    world_time: f64,
    adapt: &mut crate::rot_adapt_play::RotAdaptPlay,
    region: &crate::region_play::RegionPlay,
) {
    let room = hard_cap.saturating_sub(zombies.alive());
    if room == 0 || positions.is_empty() {
        return;
    }
    let take = positions.len().min(room);
    let mut spawned_ids = Vec::with_capacity(take);
    for pos in positions.into_iter().take(take) {
        // V3 W7: street herds take the territory's Rot variant.
        if let Some(id) = crate::rot_adapt_play::spawn_adapted(adapt, region, zombies, "walker", pos, None) {
            if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) {
                z.herd_route = Some(route);
                z.brain.set_wander_speed(speed);
            }
            spawned_ids.push(id);
        }
    }
    if let Some((&leader, members)) = spawned_ids.split_first() {
        let leader_pos = zombies
            .list
            .iter()
            .find(|z| z.id == leader)
            .map_or(player, |z| z.position);
        let h_idx = zombies
            .hordes
            .create_horde(leader, members.to_vec(), leader_pos);
        let target = herds.leader_target(route, world_time);
        if let Some(h) = zombies.hordes.hordes_mut().get_mut(h_idx) {
            h.speed = speed;
            h.set_target_pos(Some(target));
        }
        route_leader.insert(route, leader);
    }
}

pub(super) fn update_active_route(
    route: u32,
    leader: u64,
    herds: &mut StreetHerds,
    zombies: &mut Zombies,
    player: Vec3,
    world_time: f64,
    speed: f32,
) {
    // A member noticed the player only when it is close and hunting (horde followers can
    // be in the chase state just from following the leader).
    let any_noticed = zombies.list.iter().any(|z| {
        z.herd_route == Some(route)
            && !z.health.is_dead()
            && z.position.distance(player) <= HERD_NOTICE_M
            && !matches!(
                z.brain.state(),
                game::zombie::ZombieState::Idle | game::zombie::ZombieState::Wander
            )
    });
    if any_noticed {
        herds.on_noticed(route);
    }

    let chasing = herds.is_chasing(route);
    let whole_aggro = herds.is_whole_herd_aggro(route);
    if whole_aggro {
        for z in &mut zombies.list {
            if z.herd_route == Some(route) && !z.health.is_dead() {
                z.brain.alert_chase(player);
            }
        }
    }

    let target = if chasing {
        player
    } else {
        herds.leader_target(route, world_time)
    };
    let speed = if chasing { CHASE_HORDE_SPEED } else { speed };
    if let Some(h) = zombies
        .hordes
        .hordes_mut()
        .iter_mut()
        .find(|h| h.leader == leader)
    {
        h.speed = speed;
        h.set_target_pos(Some(target));
    }
}
