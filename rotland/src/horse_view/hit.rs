//! Hit shapes of a wild horse: four spheres along its 2.4 m body, in the direction it faces.

use game::guns_fire::GunTarget;
use game::melee::MeleeTarget;
use glam::Vec3;

/// (forward, up, radius) in metres from the horse's feet, along its facing: head, chest, barrel, rump.
/// The belly is open: the lowest sphere's bottom is 0.55 m up, so a shot under the belly misses.
const SPHERES: [(f32, f32, f32); 4] = [
    // new: DECISIONS 2026-12-01 (horse hit spheres; body 2.4 m long, 1.5 m at the withers)
    (0.95, 1.25, 0.28),
    // new: DECISIONS 2026-12-01 (horse hit spheres, chest)
    (0.55, 1.05, 0.50),
    // new: DECISIONS 2026-12-01 (horse hit spheres, barrel)
    (0.0, 1.05, 0.50),
    // new: DECISIONS 2026-12-01 (horse hit spheres, rump)
    (-0.75, 1.05, 0.45),
];

/// Melee reach radius: half the 2.4 m body.
// new: DECISIONS 2026-12-01 (half the horse body length)
pub const MELEE_RADIUS_M: f32 = 1.2;

/// Unit facing of a horse with yaw `yaw` (Godot convention: forward = (-sin yaw, 0, -cos yaw)).
pub fn facing(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// The game also tests a vertical body cylinder from `position.y` up to the head sphere. Putting
/// `position` this far above the top of the spheres turns that cylinder off (`top <= bottom`), so
/// only the spheres count. (A zero-width cylinder would catch every shot through the feet.)
// new: DECISIONS 2026-12-01 (lifts the unused body cylinder above the horse)
const CYLINDER_OFF_Y: f32 = 3.0;

/// One gun target per sphere, all with the horse's id.
pub fn horse_gun_targets(id: u64, feet: Vec3, yaw: f32) -> Vec<GunTarget> {
    let f = facing(yaw);
    let off = feet + Vec3::Y * CYLINDER_OFF_Y;
    SPHERES
        .iter()
        .map(|&(fwd, up, radius)| GunTarget {
            id,
            position: off,
            body_radius: 0.0,
            head_center: feet + f * fwd + Vec3::Y * up,
            head_radius: radius,
            headshots: false,
        })
        .collect()
}

/// The melee target of a horse: a circle of `MELEE_RADIUS_M` around its feet.
pub fn horse_melee_target(id: u64, feet: Vec3) -> MeleeTarget {
    MeleeTarget { id, position: feet, radius: MELEE_RADIUS_M }
}

/// Sphere centres in world space for a horse (tests).
#[cfg(test)]
pub fn sphere_centres(feet: Vec3, yaw: f32) -> Vec<(Vec3, f32)> {
    let f = facing(yaw);
    SPHERES.iter().map(|&(fwd, up, r)| (feet + f * fwd + Vec3::Y * up, r)).collect()
}
