//! Tiny xorshift64 generator so the region tick is deterministic (same seed, same result).

/// Next raw xorshift64 value (never zero).
pub fn next_u64(state: &mut u64) -> u64 {
    let mut x = *state;
    if x == 0 {
        x = 1;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

/// Next value in 0..1 (24 bits of precision).
pub fn next_f32(state: &mut u64) -> f32 {
    ((next_u64(state) >> 40) as f32) / ((1u64 << 24) as f32)
}
