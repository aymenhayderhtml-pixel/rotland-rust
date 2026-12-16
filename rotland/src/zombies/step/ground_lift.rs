//! Lifts a zombie that sank into the ground (P3-ZOMBIE-SINK). A zombie can fall before its ground
//! collider has streamed in, then stays inside the collider once it arrives. Pure logic, so it is testable.

/// A feet height this close to the ground still counts as standing on it.
const SINK_TOLERANCE_M: f32 = 0.05;
/// Deeper than this, the zombie is left alone (underground in a station, or a far fall).
const MAX_LIFT_M: f32 = 3.0;

/// The feet height to lift a sunk zombie to, or None when it is not sunk.
/// `terrain` is the analytic height (cheap, checked first); `physics` is the ray hit and only
/// runs when the zombie is below the terrain.
pub fn lift_target(y: f32, terrain: Option<f32>, physics: impl FnOnce() -> Option<f32>) -> Option<f32> {
    if terrain.is_some_and(|t| y >= t - SINK_TOLERANCE_M) {
        return None;
    }
    let target = physics().or(terrain)?;
    let lift = target - y;
    (lift > SINK_TOLERANCE_M && lift <= MAX_LIFT_M).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::lift_target;

    #[test]
    fn standing_zombie_is_not_moved() {
        assert_eq!(lift_target(0.31, Some(0.30), || Some(0.31)), None);
    }

    #[test]
    fn sunk_zombie_is_lifted_to_collider() {
        assert_eq!(lift_target(-0.5, Some(0.30), || Some(0.31)), Some(0.31));
    }

    #[test]
    fn no_collider_uses_terrain() {
        assert_eq!(lift_target(-0.5, Some(0.30), || None), Some(0.30));
    }

    #[test]
    fn deep_or_underground_is_left_alone() {
        assert_eq!(lift_target(-8.6, Some(0.30), || None), None);
        assert_eq!(lift_target(-4.0, Some(0.30), || Some(0.30)), None);
    }
}
