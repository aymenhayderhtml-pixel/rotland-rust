//! The one place where boat and car noise events go into the list the zombies hear (R50-06b1).
//! Cars (`app/frame_cars.rs`) and the motor boat (`motor_rider`) both call `push_noise`.

use game::zombie::Noise;
use glam::Vec3;

/// Adds `(position, radius)` noise events to `out`, as zombie `Noise` values.
pub fn push_noise(out: &mut Vec<Noise>, events: &[(Vec3, f32)]) {
    out.extend(events.iter().map(|&(position, radius)| Noise { position, radius }));
}
