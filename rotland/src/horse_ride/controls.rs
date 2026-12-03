//! The riding keys (R52-07a): W trots, W + Shift gallops, W + C walks, A and D turn the horse.
//! The keys come from `keys.movement` (the rebindable bindings), so a scripted run presses the same keys.

use engine::Input;
use game::horses::ride::{Gait, gait_from_keys};

/// The keys held this frame, as the riding rules read them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RideControls {
    pub forward: bool,
    pub sprint: bool,
    pub walk: bool,
    /// -1 turns left (A), 1 turns right (D), 0 straight. A and D together cancel out.
    pub turn: f32,
}

impl RideControls {
    /// The gait the held keys ask for (before stamina and hunger).
    pub fn wanted_gait(&self) -> Gait {
        gait_from_keys(self.forward, self.sprint, self.walk)
    }
}

/// Reads the riding keys from the input, with the bindings in `keys`.
pub fn read(input: &Input, keys: &game::InputBindings) -> RideControls {
    let right = input.held(keys.move_right);
    let left = input.held(keys.move_left);
    RideControls {
        forward: input.held(keys.move_forward),
        sprint: input.held(keys.sprint),
        walk: input.held(keys.crouch),
        turn: f32::from(u8::from(right)) - f32::from(u8::from(left)),
    }
}
