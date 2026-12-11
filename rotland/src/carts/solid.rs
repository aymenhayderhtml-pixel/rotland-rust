//! Solid boxes for the carts (V10 P1 PH): the hand cart and the car trailer block the player and
//! zombies like a parked car. One static box per cart; it moves with the cart and is removed when
//! the cart is gone.

use std::collections::HashMap;

use game::carts::{Cart, CartKind};
use glam::Vec3;
use physics::{ColliderHandle, PhysicsWorld};

/// Collider tag of every cart box. The cart's own ground ray skips it: otherwise the box top is
/// the "ground", the cart rises by its box height every frame and flies out of view.
pub const CART_TAG: u128 = 0x5A6B_C4A7; // new: DECISIONS 2026-12-11 (QG cart tag, any non-zero)

/// The ground under (x, z) with the cart boxes ignored (None = no ground hit).
pub fn ground_without_carts(physics: &PhysicsWorld, x: f32, z: f32) -> Option<f32> {
    let origin = Vec3::new(x, 1000.0, z);
    let hit = physics.raycast_except(origin, Vec3::NEG_Y, 2000.0, CART_TAG)?;
    Some(hit.point.y)
}

/// Half-width, half-length and height of the hand cart box (metres).
// new: DECISIONS 2026-12-10 (cart box sizes, lead default)
const HAND_HALF: [f32; 3] = [0.45, 0.9, 0.7];
/// Half-width, half-length and height of the car trailer box (metres).
// new: DECISIONS 2026-12-10 (cart box sizes, lead default)
const TRAILER_HALF: [f32; 3] = [0.9, 2.0, 0.9];

/// Model-space box corners with the bottom at y = 0 (same layout as the parked car box).
fn box_shape(half: [f32; 3]) -> Vec<Vec<[f32; 3]>> {
    let [hw, hl, h] = half;
    let pts = vec![
        [-hw, 0.0, -hl],
        [hw, 0.0, -hl],
        [-hw, h, -hl],
        [hw, h, -hl],
        [-hw, 0.0, hl],
        [hw, 0.0, hl],
        [-hw, h, hl],
        [hw, h, hl],
    ];
    vec![pts]
}

struct SolidEntry {
    handle: ColliderHandle,
    pos: Vec3,
    yaw: f32,
}

/// The static cart colliders in the physics world, by cart id.
pub struct CartSolids {
    hand: Vec<Vec<[f32; 3]>>,
    trailer: Vec<Vec<[f32; 3]>>,
    entries: HashMap<String, SolidEntry>,
}

impl Default for CartSolids {
    fn default() -> Self {
        Self {
            hand: box_shape(HAND_HALF),
            trailer: box_shape(TRAILER_HALF),
            entries: HashMap::new(),
        }
    }
}

impl CartSolids {
    /// Adds, moves or removes the cart boxes so they match `carts`.
    pub fn sync(&mut self, physics: &mut PhysicsWorld, carts: &[Cart]) {
        let mut changed = false;
        for cart in carts {
            let pos = Vec3::new(cart.pos.x, cart.y, cart.pos.y);
            let yaw = cart.yaw;
            if let Some(entry) = self.entries.get(&cart.id) {
                let moved = (entry.pos - pos).length_squared() > 1e-4
                    || (entry.yaw - yaw).abs() > 1e-4;
                if !moved {
                    continue;
                }
                physics.remove(entry.handle);
                self.entries.remove(&cart.id);
            }
            let shape = match cart.kind {
                CartKind::Hand => &self.hand,
                CartKind::Trailer => &self.trailer,
            };
            let handle = physics.add_static_tagged_deferred(shape, pos, yaw, 1.0, CART_TAG);
            self.entries.insert(cart.id.clone(), SolidEntry { handle, pos, yaw });
            changed = true;
        }
        // Carts that left the list lose their box.
        self.entries.retain(|id, entry| {
            let alive = carts.iter().any(|c| &c.id == id);
            if !alive {
                physics.remove(entry.handle);
                changed = true;
            }
            alive
        });
        if changed {
            physics.update_broad_phase();
        }
    }
}
