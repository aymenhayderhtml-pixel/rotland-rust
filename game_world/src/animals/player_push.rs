//! Keeps animals and dogs from walking through the player (XZ only, no physics body).

use glam::Vec3;

/// Player body radius in metres used for the push-out distance.
// new: DECISIONS 2026-12-16 (player body radius 0.35 m for animal/dog push-out, from owner bug report)
pub(crate) const PLAYER_BODY_RADIUS: f32 = 0.35;

/// Pushes `pos` out along XZ so it sits `radius + PLAYER_BODY_RADIUS` from `player`.
/// Height is kept. A point already far enough away is returned unchanged.
pub(crate) fn push_out_of_player(pos: Vec3, radius: f32, player: Vec3) -> Vec3 {
    let min = radius + PLAYER_BODY_RADIUS;
    let dx = pos.x - player.x;
    let dz = pos.z - player.z;
    let d2 = dx * dx + dz * dz;
    if d2 >= min * min {
        return pos;
    }
    let d = d2.sqrt();
    // Exactly on top of the player: pick a fixed side so the push still works.
    let (nx, nz) = if d > 1e-4 { (dx / d, dz / d) } else { (1.0, 0.0) };
    Vec3::new(player.x + nx * min, pos.y, player.z + nz * min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_out_of_player_moves_close_animal_to_touching_distance() {
        let player = Vec3::new(10.0, 2.0, 10.0);
        // Wolf radius 0.4 at 0.2 m from the player centre: pushed to 0.75 m, same side, same height.
        let pos = Vec3::new(10.2, 2.5, 10.0);
        let out = push_out_of_player(pos, 0.4, player);
        assert!((out.x - 10.75).abs() < 1e-5, "x was {}", out.x);
        assert!((out.z - 10.0).abs() < 1e-5, "z was {}", out.z);
        assert_eq!(out.y, 2.5);
    }

    #[test]
    fn push_out_of_player_leaves_clear_animal_alone() {
        let player = Vec3::new(0.0, 0.0, 0.0);
        let pos = Vec3::new(3.0, 0.0, -4.0); // 5 m away
        assert_eq!(push_out_of_player(pos, 0.4, player), pos);
    }
}
