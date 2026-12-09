//! What an interior's layout generator must answer for the generic inside mode.

use glam::Vec3;

/// One interior's layout, as the generic inside mode sees it. The mountain mine implements this
/// in `world::mine` (`MineLayout`); a new interior implements it in its own layout generator.
pub trait InsideLayout {
    /// The part holding this interior-local point (None in rock or outside every part).
    fn part_at(&self, local: Vec3) -> Option<usize>;
    /// The part with this name (node ids, "from-to" for links), if any.
    fn part_index(&self, name: &str) -> Option<usize>;
    /// The display name of a part.
    fn part_name(&self, part: usize) -> String;
    /// Graph steps from a part to every part (`usize::MAX` when unreachable).
    fn hops_from(&self, part: usize) -> Vec<usize>;
}
