//! Raft storage: how many stacks and how much weight the hold takes.

use super::config::RaftTuning;

/// True when `add_slots` more stacks weighing `add_weight` more fit in the hold on top of what is
/// already there (`used_slots`, `used_weight`).
pub fn fits(cfg: &RaftTuning, used_slots: usize, used_weight: f32, add_slots: usize, add_weight: f32) -> bool {
    used_slots + add_slots <= cfg.hold_slots && used_weight + add_weight <= cfg.hold_max_weight + 1e-4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_refuses_too_many_slots_or_too_much_weight() {
        let cfg = RaftTuning::default();
        assert!(fits(&cfg, 0, 0.0, 1, 10.0));
        assert!(!fits(&cfg, cfg.hold_slots, 0.0, 1, 0.0));
        assert!(!fits(&cfg, 0, cfg.hold_max_weight, 1, 1.0));
    }
}
