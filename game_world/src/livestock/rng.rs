//! Small seeded random numbers for livestock rolls (splitmix64). Pure, no game state.

/// Seeded generator. The same seed always gives the same rolls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivestockRng {
    state: u64,
}

impl LivestockRng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Random number in `[0, 1)`.
    pub fn next_unit(&mut self) -> f32 {
        // 24 random bits give an exact f32 fraction.
        ((self.next_u64() >> 40) as f32) / (1u32 << 24) as f32
    }
}
