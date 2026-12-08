//! Seats the rider on the carriage's rear platform each frame (the camera rig follows).

use glam::Vec3;

use crate::app::state::{ActorsState, WorldState};

use super::TrainWorld;

/// Puts the player on the train when riding; does nothing otherwise.
pub fn seat(world: &WorldState, actors: &mut ActorsState, train: &TrainWorld) {
    if actors.riding.train_id().is_none() {
        return;
    }
    let Some(wgen) = world.world_gen.as_ref() else {
        return;
    };
    let tp = wgen.rail().point_at(super::seat_track_distance(train));
    let y = world.height(tp.pos.x, tp.pos.y) + train.cfg.car_seat_up_m;
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = Vec3::new(tp.pos.x, y, tp.pos.y);
        p.velocity = Vec3::ZERO;
        p.yaw = tp.yaw;
    }
}
