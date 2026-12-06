use super::*;

/// `--horse=<spot>`: teleports to a plains horse picture spot (R51-04).
pub(super) fn apply_horse_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    flag: HorseFlag,
) {
    let Some(world_gen) = world.world_gen.clone() else {
        return;
    };
    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    // --horse=home: the start 40 m outside the camp's real gate, and the walk in (R51-06b)
    if flag == HorseFlag::Home {
        let Some(route) = crate::horse_tame_play::run::home_route(&world_gen, &ground) else {
            log::warn!("--horse=home: no camp found");
            return;
        };
        log::info!("--horse=home: start ({:.1}, {:.1}, {:.1}), gate and camp centre {:?}", route.start.x, route.start.y, route.start.z, route.waypoints);
        teleport_player_and_stream(gpu, render, world, actors, session, glam::Vec2::new(route.start.x, route.start.z), route.yaw);
        let ground_after = |x: f32, z: f32| world.height(x, z);
        if let Some(h) = actors.horses.as_mut() {
            h.reset_spots();
            crate::horse_tame_play::run::start_home(&mut h.sim, &route, &ground_after);
        }
        return;
    }
    let Some(pose) = horse_flag_pose(&world_gen, flag, &ground) else {
        log::warn!("--horse={}: no suitable plains anchor found", flag.key());
        return;
    };
    log::info!(
        "--horse={}: player at ({:.1}, {:.1}, {:.1}), yaw {:.2}, anchor ({:.1}, {:.1})",
        flag.key(),
        pose.pos.x,
        pose.pos.y,
        pose.pos.z,
        pose.yaw,
        pose.anchor_xz.x,
        pose.anchor_xz.y
    );
    let xz = glam::Vec2::new(pose.pos.x, pose.pos.z);
    // The coats line up across the view from the player's spot to the anchor (before the teleport,
    // while the ground closure still borrows the world)
    if let Some(h) = actors.horses.as_mut()
        && flag == HorseFlag::Coats
    {
        h.spawn_pose_coats(pose.anchor_xz, pose.anchor_xz - xz, &ground);
    }
    if let Some(h) = actors.horses.as_mut()
        && flag == HorseFlag::Clips
    {
        h.spawn_pose_clips(pose.anchor_xz, pose.anchor_xz - xz, &ground);
    }
    teleport_player_and_stream(gpu, render, world, actors, session, xz, pose.yaw);
    let ground_after = |x: f32, z: f32| world.height(x, z);
    // R53 hook: danger, hurt, dead (the tamed horse at the anchor, its health, the zombie)
    if matches!(flag, HorseFlag::Danger | HorseFlag::Hurt | HorseFlag::Dead) {
        apply_danger_pictures(flag, session.test_flags.horse_hp, &pose, actors, &ground_after);
    }
    // R52-07/R52-08 hook: ride, mount, gaits, solid, care (the plain spot until the riding code lands)
    if let Some(h) = actors.horses.as_mut() {
        h.reset_spots();
        // The pose is placed once the herds exist (R51-06b): the run starts on a real horse
        h.sim.tame.pending_pose = test_pose(flag);
        // --horse=ride: the scripted run's setup (R52-07a); fight (R53-08) rides too, with a weapon
        if matches!(flag, HorseFlag::Ride | HorseFlag::Fight) {
            h.ride_pending = Some(0.0);
        }
        // The ride pictures (R52-07b): the same setup, then a held gait or the middle of the mount
        if let Some(picture) = ride_picture_for(flag, session.test_flags.horse_gait, session.test_flags.horse_cam) {
            h.sim.ride_picture = Some(picture);
            h.ride_pending = Some(0.0);
        }
    }
}
