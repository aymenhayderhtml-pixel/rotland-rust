//! Small deterministic random numbers for the raiders (xorshift64, like `AnimalRng`).

/// A tiny seeded generator: the same seed gives the same raider groups and loot.
#[derive(Clone, Debug)]
pub struct RaiderRng {
    state: u64,
}

impl RaiderRng {
    /// A generator from a seed. Zero is remapped so it never sticks.
    pub fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// A number in `[0, 1)`.
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// A number in `[min, max)` (or `min` when the range is empty).
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        if max <= min {
            return min;
        }
        min + (max - min) * self.next_f32()
    }

    /// An integer in `[min, max)` (or `min` when the range is empty).
    pub fn range_usize(&mut self, min: usize, max: usize) -> usize {
        if max <= min {
            return min;
        }
        min + (self.next_u64() % (max - min) as u64) as usize
    }

    /// True with probability `chance`.
    pub fn chance(&mut self, chance: f32) -> bool {
        chance > 0.0 && self.next_f32() < chance
    }
}
