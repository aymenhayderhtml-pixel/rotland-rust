use glam::Vec3;

use super::super::state::{PlaySide, WorldState};

/// Wakes POI zombies near the player, despawns distant ones, and credits cleared POIs.
pub(crate) fn step_poi_zombies(
    z: &mut crate::zombies::Zombies,
    world: &mut WorldState,
    pack: Option<&pack::ModelPack>,
    play: &mut PlaySide,
    player: Vec3,
    zombie_pos_scratch: &mut Vec<(u64, Vec3)>,
) {
    // Buildings near the player wake the zombies waiting inside; a building is cleared when they are all dead
    if world.poi_zombies.is_none() || world.streamer.is_none() || pack.is_none() {
        return;
    }
    rebuild_poi_sites(world, pack);
    step_poi_spawns(z, world, play, player);
    despawn_and_credit_pois(z, world, play, player, zombie_pos_scratch);
}

/// Rebuilds the POI and subway zombie sites when the streamer generation changes.
fn rebuild_poi_sites(world: &mut WorldState, pack: Option<&pack::ModelPack>) {
    let (Some(st), Some(pack)) = (world.streamer.as_ref(), pack) else {
        return;
    };
    if world.poi_sites_generation != st.generation {
        world.poi_sites_generation = st.generation;
        let markers = &mut world.poi_markers;
        world.poi_zombie_sites.clear();
        for chunk in st.chunks.values() {
            for poi in &chunk.pois {
                if poi.building_id == world::GUN_SHOP_MODEL {
                    continue;
                }
                let spawns = if poi.building_id == world::metro::ARMY_LINE_POI_ID {
                    world::metro::army_line_spawn_offsets()
                } else {
                    markers
                        .entry(poi.building_id.clone())
                        .or_insert_with(|| {
                            pack.find(&poi.building_id)
                                .map(|m| {
                                    m.markers
                                        .iter()
                                        .filter(|k| k.name.starts_with("spawn_"))
                                        .map(|k| Vec3::from(k.translation))
                                        .collect()
                                })
                                .unwrap_or_default()
                        })
                        .clone()
                };
                world.poi_zombie_sites.push(game::PoiZombieSite::new(
                    &poi.id,
                    &poi.building_id,
                    poi.position,
                    poi.yaw,
                    spawns,
                ));
            }
        }
        // New Halden subway rooms (R46a): sleeping groups at their floor Y, woken within 3 m of it.
        // R46b: the tunnel groups (3 per tunnel) come after the station groups.
        if let Some(world_gen) = world.world_gen.as_ref() {
            let stations = world_gen.subway_stations();
            let station_groups = stations
                .iter()
                .flat_map(world::metro::subway_zombies::station_zombie_groups);
            let tunnels = world::metro::tunnel::subway_tunnels(&stations);
            let tunnel_groups = tunnels.iter().flat_map(world::metro::tunnel_zombies::tunnel_zombie_groups);
            for group in station_groups.chain(tunnel_groups) {
                world.poi_zombie_sites.push(game::PoiZombieSite::new(
                    &group.id,
                    &group.id,
                    group.position,
                    group.yaw,
                    group.spawn_offsets,
                ));
            }
        }
    }
}

/// Updates the spawner, spawns the ordered zombies and handles the army-line brute.
fn step_poi_spawns(
    z: &mut crate::zombies::Zombies,
    world: &mut WorldState,
    play: &mut PlaySide,
    player: Vec3,
) {
    let Some(pz) = world.poi_zombies.as_mut() else {
        return;
    };
    let alive_count = z.list.iter().filter(|q| !q.health.is_dead()).count();
    let mut spawns = pz.update(player, &world.poi_zombie_sites, alive_count);
    crate::rescue_play::top_up_poi_zombies(
        &mut spawns,
        pz,
        &world.poi_zombie_sites,
        play.rescue.as_ref(),
        &world.physics,
    );
    let mut woke_army_line = false;
    for spawn in spawns {
        if spawn.poi_id == world::metro::ARMY_LINE_POI_ID {
            woke_army_line = true;
        }
        // V3 W7: POI zombies take their territory's Rot variant too.
        let adapted = crate::rot_adapt_play::spawn_adapted(
            &mut play.rot_adapt,
            &play.region_play,
            z,
            &spawn.kind,
            spawn.position,
            spawn.model.as_deref(),
        );
        if let Some(id) = adapted {
            pz.on_zombie_spawned(&spawn.poi_id, id);
        }
    }
    if woke_army_line {
        let day = (play.elapsed_hours / 24.0).floor() as i32;
        let brute_enabled = play.play.as_ref().is_some_and(|ps| ps.brute_at_army_line());
        if brute_enabled
            && world.army_line_brute_day != Some(day)
            && let Some(site) = world
                .poi_zombie_sites
                .iter()
                .find(|s| s.poi_id == world::metro::ARMY_LINE_POI_ID)
        {
            let pos = site.world_spawn_point(0).unwrap_or(site.position);
            if z.spawn_kind("brute", pos).is_some() {
                world.army_line_brute_day = Some(day);
            }
        }
    }
}

/// Despawns far zombies and credits the POIs they and dead zombies cleared.
fn despawn_and_credit_pois(
    z: &mut crate::zombies::Zombies,
    world: &mut WorldState,
    play: &mut PlaySide,
    player: Vec3,
    zombie_pos_scratch: &mut Vec<(u64, Vec3)>,
) {
    let Some(pz) = world.poi_zombies.as_mut() else {
        return;
    };
    // Far behind: gone for good (the building does not wait for them)
    let mut at = std::mem::take(zombie_pos_scratch);
    at.clear();
    at.extend(z.list.iter().map(|q| (q.id, q.position)));
    let far = pz.check_despawns(player, &at);
    *zombie_pos_scratch = at;
    z.despawn(&far);

    let mut cleared = std::mem::take(&mut world.cleared_poi_scratch);
    cleared.clear();
    cleared.extend(far.iter().filter_map(|id| pz.on_zombie_despawned(*id)));
    // Dead, or removed by the spawner
    let mut tracked = std::mem::take(&mut world.tracked_zombie_scratch);
    tracked.clear();
    tracked.extend(pz.zombie_to_poi.keys().copied());
    for &id in &tracked {
        if z.list.iter().find(|q| q.id == id).is_none_or(|q| q.health.is_dead())
            && let Some(poi) = pz.on_zombie_died(id)
        {
            cleared.push(poi);
        }
    }
    world.tracked_zombie_scratch = tracked;
    if let Some(play_state) = play.play.as_mut() {
        for poi in &cleared {
            play_state.camp.bounties.on_poi_cleared(poi);
            // The guild names buildings by type (data/guild.json poi_id), not by the spot's own id
            let building = world
                .poi_zombie_sites
                .iter()
                .find(|s| s.poi_id == *poi)
                .map(|s| s.building_id.as_str());
            if let Some(building) = building {
                play_state.camp.guild.on_poi_cleared(building);
            }
            play.pois_cleared += 1;
        }
    }
    world.cleared_poi_scratch = cleared;
}
