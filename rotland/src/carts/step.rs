//! The per-frame cart step: the pulled hand cart follows the player, a hitched trailer follows
//! its car. Wired in `app/frame_sim.rs`.

use glam::Vec2;

use crate::app::state::{ActorsState, WorldState};

/// Steps the cart follow for this frame.
pub fn step(dt: f32, world: &mut WorldState, actors: &mut ActorsState) {
    let ground = |x: f32, z: f32| {
        // The cart boxes are skipped, or the box top would become the ground (V10 QG).
        super::solid::ground_without_carts(&world.physics, x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    // While riding a car, boat or horse the hand cart is left where it is.
    let player = if actors.riding.is_none() {
        actors
            .player_ctrl
            .as_ref()
            .map(|p| (Vec2::new(p.position.x, p.position.z), p.yaw))
    } else {
        None
    };
    let cars = actors.cars.as_ref();
    let Some(carts) = actors.carts.as_mut() else {
        return;
    };
    carts.follow(dt, player, cars, &ground);
    carts.sync_solids(&mut world.physics);
}
