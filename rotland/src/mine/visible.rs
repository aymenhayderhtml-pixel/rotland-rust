//! Which mine blocks are drawn (MINE-3), through the generic inside-world rules (V10 W3):
//! inside mode draws the blocks of parts near the camera's part in the layout graph; outside mode
//! draws only the blocks of the parts seen from outside.

/// True when one of the block's parts is at most `max_hops` graph steps away (`hops` per part).
pub fn within_hops(parts: &[usize], hops: &[usize], max_hops: usize) -> bool {
    world::inside_world::within_hops(parts, hops, max_hops)
}

/// True when the block touches one of the listed parts.
pub fn touches_any(parts: &[usize], set: &[usize]) -> bool {
    world::inside_world::touches_any(parts, set)
}
