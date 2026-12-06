//! The timed boarding job (R84): the player holds still for `board_seconds` near the part.

/// One boarding in progress on a part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoardingJob {
    pub part_id: u32,
    pub elapsed: f32,
    pub total: f32,
}

impl BoardingJob {
    /// A job on `part_id` that takes `total` seconds.
    pub fn start(part_id: u32, total: f32) -> Self {
        Self { part_id, elapsed: 0.0, total: total.max(0.0) }
    }

    /// Adds `dt` seconds. True once the job is done.
    pub fn advance(&mut self, dt: f32) -> bool {
        if dt.is_finite() && dt > 0.0 {
            self.elapsed += dt;
        }
        self.elapsed >= self.total
    }

    /// Progress from 0 to 100, for the prompt.
    pub fn percent(&self) -> u32 {
        if self.total <= 0.0 {
            return 100;
        }
        ((self.elapsed / self.total).clamp(0.0, 1.0) * 100.0).floor() as u32
    }
}
