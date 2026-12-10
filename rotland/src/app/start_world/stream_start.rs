use super::*;

/// Starts the streamer, loads the first ring, spawns the first zombies and equips the player.
pub(super) fn start_streaming(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &SessionState,
    world_gen: Arc<WorldGenerator>,
    started: std::time::Instant,
) {
    play.metro = crate::metro_play::MetroPlay::start(&world_gen);
    let mut streamer = crate::streaming::Streamer::new(world_gen.clone());
    // Scene runs (--fixed-dt) load chunks in a fixed order, so the picture does not depend on threads (R71)
    streamer.deterministic = session.test_flags.fixed_dt;
    crate::river_view::set_deterministic(session.test_flags.fixed_dt);
    render.mine = crate::mine::MineWorld::start(&world_gen, session.test_flags.fixed_dt);
    // V10 W4B: the Sector 4 Bunker (its hatch is placed with the world).
    world.bunker = crate::bunker::BunkerWorld::start(&world_gen);
    // V10 W5 W4C: the New Halden Sewers (its manhole is placed on a city street).
    world.sewers = crate::sewers::SewersWorld::start(&world_gen);
    world.hospital = crate::hospital::HospitalWorld::start(&world_gen, world_gen.seed());
    // V10 W6 W4D: the Ruined Mall (its street door is placed in the city).
    world.mall = crate::mall::MallWorld::start(&world_gen, world_gen.seed());
    streamer.felled = world
        .trees
        .fallen
        .iter()
        .filter_map(|id| game::parse_tree_id(id))
        .collect();
    // Load the first ring before the first frame (Godot holds the player still until the ground is ready)
    if let Some(pack) = &render.pack {
        while !streamer.is_ready_around(actors.player) {
            streamer.update(
                &gpu.device,
                pack,
                &mut render.library,
                &mut world.physics,
                actors.player,
            );
            std::thread::yield_now();
        }
    }
    // Zombies need the ground's collision, so they spawn after the first ring has loaded. Like the
    // forest25 benchmark: 25 walkers 15-40 m around the player (the real spawner comes in R3-07).
    // In play mode the spawner fills the world over time instead (--zombies=N still forces a ring)
    let forced = session.forced_zombies;
    let ring = if session.scene == "play" {
        forced.unwrap_or(0)
    } else {
        forced.unwrap_or(25)
    };
    if let (Some(z), true) = (actors.zombies.as_mut(), ring > 0) {
        let count = ring;
        z.spawn_ring("walker", actors.player, count, 15.0, 40.0, &world.physics);
    }
    let has_weapon = play.play.as_ref().is_some_and(|p| p.gun.is_some() || p.hotbar.equipped_item_id().is_some())
        || actors.combat.as_ref().is_some_and(|c| c.weapon_id().is_some());
    if !has_weapon
        && let Some(change) = play.play.as_mut().and_then(|p| p.equip_first())
    {
        apply_hand(change, render, play, actors, world);
    }
    log::info!(
        "scene {} at {:?}: {} chunks, {} placed models, {} zombies, ready in {:.0} ms",
        session.scene,
        actors.player,
        streamer.chunks.len(),
        streamer
            .chunks
            .values()
            .map(|c| c.placed.len())
            .sum::<usize>(),
        actors.zombies.as_ref().map_or(0, |z| z.list.len()),
        started.elapsed().as_secs_f64() * 1000.0
    );
    world.streamer = Some(streamer);
    world.world_gen = Some(world_gen);
}
