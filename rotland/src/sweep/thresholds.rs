//! Numbers the checks compare against (the limits come from `data/sweep.json`).

/// A prop whose origin is this far above the ground under it is floating.
pub const PROP_FLOAT_M: f32 = 0.25; // new: DECISIONS 2026-12-15 (V3.1 W4 sweep limits)
/// A prop whose origin is this far below the ground is buried.
pub const PROP_BURY_M: f32 = 0.5; // new: DECISIONS 2026-12-15 (V3.1 W4 sweep limits)
/// A ray this short from a body point counts as starting inside a solid.
pub const INSIDE_RAY_M: f32 = 0.01; // new: DECISIONS 2026-12-15 (V3.1 W4 sweep limits)

/// True when the average FPS is under the floor.
pub fn fps_below(avg: f32, floor: f32) -> bool {
    avg < floor
}

/// True when a chasing zombie moved less than `moved_min_m` in `window_s` seconds (it is stuck).
pub fn stuck(moved_m: f32, waited_s: f32, window_s: f32, moved_min_m: f32) -> bool {
    waited_s >= window_s && moved_m < moved_min_m
}

/// `floating` or `buried` for a prop whose origin is `offset_m` above the ground (negative = below).
pub fn prop_offset_problem(offset_m: f32) -> Option<&'static str> {
    if offset_m > PROP_FLOAT_M {
        Some("floating")
    } else if offset_m < -PROP_BURY_M {
        Some("buried")
    } else {
        None
    }
}

/// True when a ray from inside a solid hit it at once (its distance is about zero).
pub fn inside_solid(hit_distance: Option<f32>) -> bool {
    hit_distance.is_some_and(|d| d <= INSIDE_RAY_M)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stuck_needs_the_full_window_and_no_move() {
        assert!(stuck(0.2, 10.0, 10.0, 0.5));
        assert!(!stuck(0.2, 9.9, 10.0, 0.5));
        assert!(!stuck(0.6, 12.0, 10.0, 0.5));
    }

    #[test]
    fn fps_floor_is_strict() {
        assert!(fps_below(19.9, 20.0));
        assert!(!fps_below(20.0, 20.0));
    }

    #[test]
    fn prop_float_and_bury_limits() {
        assert_eq!(prop_offset_problem(0.3), Some("floating"));
        assert_eq!(prop_offset_problem(0.25), None);
        assert_eq!(prop_offset_problem(-0.5), None);
        assert_eq!(prop_offset_problem(-0.6), Some("buried"));
        assert_eq!(prop_offset_problem(0.0), None);
    }

    #[test]
    fn inside_solid_needs_a_zero_length_hit() {
        assert!(inside_solid(Some(0.0)));
        assert!(!inside_solid(Some(0.5)));
        assert!(!inside_solid(None));
    }
}
