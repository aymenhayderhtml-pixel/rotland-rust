//! Numbers the checks compare against (the limits come from `data/sweep.json`).

/// True when the average FPS is under the floor.
pub fn fps_below(avg: f32, floor: f32) -> bool {
    avg < floor
}

/// True when a chasing zombie moved less than `moved_min_m` in `window_s` seconds (it is stuck).
pub fn stuck(moved_m: f32, waited_s: f32, window_s: f32, moved_min_m: f32) -> bool {
    waited_s >= window_s && moved_m < moved_min_m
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
}
