//! The passenger train for a 3D frame: the locomotive at the head, one carriage behind,
//! and the wreck when the track is blocked (R101).

use engine::Gpu;
use glam::Vec3;

use super::super::state::{ActorsState, RenderState, WorldState};

/// Adds the train cars (and a wreck) to the placed list.
pub(super) fn train_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    world: &WorldState,
    beds: &mut Vec<crate::props::Placed>,
) {
    let (Some(train), Some(wgen), Some(pack)) = (
        actors.train.as_ref(),
        world.world_gen.as_ref(),
        render.pack.as_ref(),
    ) else {
        return;
    };
    let line = wgen.rail();
    if line.is_empty() {
        return;
    }
    let cars = [("train_loco", 0.0), ("train_car", -train.cfg.car_spacing_m)];
    for (model, along) in cars {
        let tp = line.point_at(train.state.distance + along);
        let y = world.height(tp.pos.x, tp.pos.y);
        if let Some(slot) = render.library.get(&gpu.device, pack, model, false) {
            beds.push(render.library.place(slot, Vec3::new(tp.pos.x, y, tp.pos.y), tp.yaw, 1.0));
        }
    }
    if let Some(wreck_s) = train.wreck_s {
        let tp = line.point_at(wreck_s);
        let y = world.height(tp.pos.x, tp.pos.y);
        if let Some(slot) = render.library.get(&gpu.device, pack, "train_wreck", false) {
            beds.push(render.library.place(
                slot,
                Vec3::new(tp.pos.x, y, tp.pos.y),
                tp.yaw + 1.2,
                1.0,
            ));
        }
    }
}
