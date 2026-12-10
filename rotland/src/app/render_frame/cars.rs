//! Car parts for a 3D frame: each car's body, wheels, driver door and tailgate as separate placed parts.

use engine::Gpu;
use glam::{Mat4, Vec3};

use super::super::state::{ActorsState, RenderState};

/// Adds every car's parts to the placed list and returns this frame's car draw states (for lamps and smoke).
pub(super) fn car_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    beds: &mut Vec<crate::props::Placed>,
) -> Vec<game::CarDrawState> {
    if let (Some(cars), Some(pack)) = (actors.cars.as_ref(), render.pack.as_ref()) {
        use std::fmt::Write as _;
        let door_hinge = render.car_markers.door_hinge_l;
        let gate_hinge = render.car_markers.tailgate_hinge;
        let states = cars.draw_states();
        let mut name_buf = String::new();
        let mut push_part = |name: &str, matrix: Mat4, centre: Vec3| {
            if let Some(slot) = render.library.get(&gpu.device, pack, name, false) {
                let mut placed = render.library.place(slot, Vec3::ZERO, 0.0, 1.0);
                placed.centre = matrix.transform_point3(centre);
                placed.matrix = matrix;
                beds.push(placed);
            }
        };
        for d in &states {
            push_part(&d.model_name, d.world_matrix, Vec3::new(0.0, 0.85, 0.0));
            for wheel in d.wheel_matrices {
                push_part("car_wheel", wheel, Vec3::ZERO);
            }
            let door = d.world_matrix
                * Mat4::from_translation(door_hinge)
                * Mat4::from_rotation_y(-d.door_open * 1.10);
            name_buf.clear();
            let _ = write!(name_buf, "car_door_{}", d.colour);
            push_part(&name_buf, door, Vec3::new(0.0, 0.25, 0.45));
            let gate = d.world_matrix
                * Mat4::from_translation(gate_hinge)
                * Mat4::from_rotation_y(d.trunk_open * 1.35);
            name_buf.clear();
            let _ = write!(name_buf, "car_tailgate_{}", d.colour);
            push_part(&name_buf, gate, Vec3::new(-0.74, 0.15, 0.0));
            // Fitted bolt-on armor rides on the body (V10 W6 V2).
            for (name, matrix) in &d.armor_parts {
                push_part(name, *matrix, Vec3::ZERO);
            }
        }
        states
    } else {
        Vec::new()
    }
}
