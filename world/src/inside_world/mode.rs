//! The inside mode rules shared by every interior: where the camera is and which blocks are drawn.

use glam::Vec3;

use super::layout::InsideLayout;

/// Where the camera is in an inside world.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InsideView {
    /// The camera is in a part not seen from outside: draw the interior only.
    pub inside: bool,
    /// The part the camera is in (None in rock or outside every part).
    pub part: Option<usize>,
}

/// Inside mode for an interior-local point: it is inside when its part is not one of the parts
/// seen from outside.
pub fn classify(layout: &dyn InsideLayout, outside: &[usize], local: Vec3) -> InsideView {
    let part = layout.part_at(local);
    InsideView { inside: part.is_some_and(|p| !outside.contains(&p)), part }
}

/// The part numbers of a list of names; names that are not in the layout are skipped.
pub fn resolve_parts(layout: &dyn InsideLayout, names: &[String]) -> Vec<usize> {
    names.iter().filter_map(|name| layout.part_index(name)).collect()
}

/// True when one of the block's parts is at most `max_hops` graph steps away (`hops` per part).
pub fn within_hops(parts: &[usize], hops: &[usize], max_hops: usize) -> bool {
    parts.iter().any(|&p| hops.get(p).is_some_and(|&h| h <= max_hops))
}

/// True when the block touches one of the listed parts.
pub fn touches_any(parts: &[usize], set: &[usize]) -> bool {
    parts.iter().any(|p| set.contains(p))
}
