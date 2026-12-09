//! Motorbike visuals (V1): the bike body and its two wheels as placed parts.

use engine::Gpu;
use glam::Vec3;

use crate::app::state::{ActorsState, RenderState};

/// Adds every motorbike (body + front and rear wheel) to the placed list.
pub fn bike_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    beds: &mut Vec<crate::props::Placed>,
) {
    let (Some(bikes), Some(pack)) = (actors.bikes.as_ref(), render.pack.as_ref()) else {
        return;
    };
    let models = &bikes.config.models;
    for d in bikes.draw_states() {
        if let Some(slot) = render.library.get(&gpu.device, pack, &d.model_name, false) {
            let mut placed = render.library.place(slot, Vec3::ZERO, 0.0, 1.0);
            placed.centre = d.world_matrix.transform_point3(Vec3::new(0.0, 0.6, 0.0));
            placed.matrix = d.world_matrix;
            beds.push(placed);
        }
        for (name, matrix) in [
            (models.wheel_front.as_str(), d.wheel_front),
            (models.wheel_rear.as_str(), d.wheel_rear),
        ] {
            if let Some(slot) = render.library.get(&gpu.device, pack, name, false) {
                let mut placed = render.library.place(slot, Vec3::ZERO, 0.0, 1.0);
                placed.centre = matrix.transform_point3(Vec3::ZERO);
                placed.matrix = matrix;
                beds.push(placed);
            }
        }
    }
}
