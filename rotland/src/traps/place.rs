//! Placing and removing traps from build mode, and the trap ghost preview.

use engine::render::Camera;
use game::Inventory;
use physics::PhysicsWorld;

use crate::app::frame_input::build_mode::BuildModeState;

use super::play::TrapPlay;

/// How far the trap ghost may be placed.
const GHOST_REACH: f32 = 12.0;

/// True for the trap entries added to the build mode part list.
pub fn is_trap_part(part: &str) -> bool {
    part.starts_with("trap_")
}

/// Aims the trap ghost at the physics hit under the camera and marks it placeable.
pub fn update_ghost(state: &mut BuildModeState, camera: &Camera, physics: &PhysicsWorld) {
    let Some(hit) = physics.raycast(camera.position, camera.forward(), GHOST_REACH) else {
        state.current_placement = None;
        return;
    };
    let grid = state.config.grid_size.max(0.5);
    let yaw = game::building::rot_to_yaw(state.rotation);
    let part = state.selected_part().to_string();
    state.current_placement = Some(game::building::Placement {
        part,
        cell: glam::IVec2::new(
            (hit.point.x / grid).round() as i32,
            (hit.point.z / grid).round() as i32,
        ),
        floor: 0,
        rot: state.rotation,
        position: hit.point,
        yaw,
        hp: 100.0,
        cost: std::collections::HashMap::new(),
    });
    state.last_error = None;
}

/// Places the selected trap, taking its item from the bag.
pub fn try_place(
    state: &mut BuildModeState,
    traps: &mut TrapPlay,
    inventory: Option<&mut Inventory>,
) -> bool {
    if !state.active {
        return false;
    }
    let Some(placement) = state.current_placement.clone() else {
        return false;
    };
    let Some(cfg) = traps.config().cloned() else {
        return false;
    };
    let Some((kind, def)) = cfg.kind_for_part(&placement.part) else {
        return false;
    };
    let (kind, item, name) = (kind.to_string(), def.item.clone(), def.name.clone());
    let Some(inv) = inventory else {
        return false;
    };
    if !inv.remove(&item, 1) {
        state.toast = Some(format!("Need {item}"));
        return false;
    }
    if !traps.place(&kind, placement.position, placement.yaw) {
        inv.add(&item, 1);
        return false;
    }
    state.toast = Some(format!("Placed {name}"));
    true
}

/// Removes the trap under the ghost and gives its item back (a worn-out trap gives nothing).
pub fn try_remove(
    state: &mut BuildModeState,
    traps: &mut TrapPlay,
    inventory: Option<&mut Inventory>,
) -> bool {
    if !state.active {
        return false;
    }
    let Some(placement) = state.current_placement.clone() else {
        return false;
    };
    let Some(item) = traps.remove_nearest(placement.position) else {
        return false;
    };
    if !item.is_empty()
        && let Some(inv) = inventory
    {
        inv.add(&item, 1);
    }
    state.toast = Some("Removed trap".to_string());
    true
}
