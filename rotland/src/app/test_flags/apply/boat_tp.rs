use super::*;

pub(super) fn apply_boat_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    flag: BoatFlag,
) {
    // The river boat (R50-08) has its own pose: the bank beside it, or seated in it
    if matches!(flag, BoatFlag::River | BoatFlag::RiverRow) {
        super::super::river_flags::apply_river_flag(gpu, render, world, actors, session, flag);
        return;
    }
    let Some(world_gen) = world.world_gen.clone() else {
        return;
    };
    let Some(lake) = world_gen.lake() else {
        log::warn!("--boat={}: this world has no lake", flag.key());
        return;
    };
    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    if flag.is_island_spot() && lake.island.is_none() {
        log::warn!(
            "--boat={}: the lake island is not built yet, using the dock pose",
            flag.key()
        );
    }
    let Some(pose) = boat_flag_pose(lake, flag, &ground) else {
        log::warn!("--boat={}: the lake has no dock", flag.key());
        return;
    };
    log::info!(
        "--boat={}: player at ({:.1}, {:.1}, {:.1}), yaw {:.2}",
        flag.key(),
        pose.pos.x,
        pose.pos.y,
        pose.pos.z,
        pose.yaw
    );
    let xz = glam::Vec2::new(pose.pos.x, pose.pos.z);
    teleport_player_and_stream(gpu, render, world, actors, session, xz, pose.yaw);
    match flag {
        // Seated in the first boat, so the rowing pose and camera show
        BoatFlag::Rowing => seat_in_first_boat(lake, actors),
        // The trip: frame_rider gets the rower in at the dock and steers to the far shore
        BoatFlag::Trip => {
            if let Some(bw) = actors.boats.as_mut() {
                bw.trip = true;
            }
        }
        // The repaired motor boat afloat, the player seated in it (full tank, or no fuel) (R50-06b1)
        BoatFlag::Motor | BoatFlag::MotorOut => {
            if let (Some(bw), Some(pl)) = (actors.boats.as_mut(), actors.player_ctrl.as_mut()) {
                crate::boat_world::motor_rider::seat_for_flag(
                    lake,
                    bw,
                    &mut actors.riding,
                    pl,
                    flag == BoatFlag::Motor,
                );
            }
        }
        // The motor trip (R50-06b2): seated with a full tank, then frame_rider steers the keys
        BoatFlag::MotorTrip => {
            if let (Some(bw), Some(pl)) = (actors.boats.as_mut(), actors.player_ctrl.as_mut()) {
                crate::boat_world::motor_rider::seat_for_flag(lake, bw, &mut actors.riding, pl, true);
                bw.trip = true;
            }
        }
        BoatFlag::Dock
        | BoatFlag::GetOut
        | BoatFlag::Shore
        | BoatFlag::Wade
        | BoatFlag::MotorWreck
        | BoatFlag::Island
        | BoatFlag::Wreck
        | BoatFlag::River
        | BoatFlag::RiverRow => {}
    }
}

/// Puts the player in the first boat's seat, riding it (test flag `--boat=rowing`).
pub(super) fn seat_in_first_boat(lake: &world::LakeLayout, actors: &mut ActorsState) {
    let Some(boat) = actors.boats.as_ref().and_then(|bw| bw.boats.first().cloned()) else {
        return;
    };
    let cfg = actors.boats.as_ref().map(|bw| *bw.cfg()).unwrap_or_default();
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = crate::boat_ride::seat_position(&boat, &cfg, game::boats::float_y(lake));
        p.yaw = crate::boat_ride::rower_yaw(&boat);
        p.velocity = glam::Vec3::ZERO;
    }
    actors.riding = game::Riding::Boat(boat.id);
}
