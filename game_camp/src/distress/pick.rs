/// Picks which candidate spots are offered, deterministically.
///
/// `spots` is (id, name, position). Candidates are sorted by id, then a start
/// point is chosen from a hash of (seed, day) and `count` entries are taken in
/// rotated order. No repeats; fewer entries if there are fewer spots.
/// Returns indices into `spots`.
pub fn pick_offers(
    spots: &[(String, String, [f32; 3])],
    count: usize,
    seed: i32,
    day: i32,
) -> Vec<usize> {
    if spots.is_empty() || count == 0 {
        return Vec::new();
    }
    let mut sorted: Vec<usize> = (0..spots.len()).collect();
    sorted.sort_by(|&a, &b| spots[a].0.cmp(&spots[b].0));

    let n = sorted.len();
    let take = count.min(n);
    let start = (day_seed_hash(seed, day) % n as u64) as usize;
    (0..take).map(|k| sorted[(start + k) % n]).collect()
}

/// Small deterministic mix of seed and day (splitmix-style finaliser).
fn day_seed_hash(seed: i32, day: i32) -> u64 {
    let mut h = (seed as u32 as u64) ^ ((day as u32 as u64) << 32);
    h = h.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    h
}
