//! User actions resulting from interacting with the map UI.

use glam::Vec2;

/// Actions returned from the map screen when buttons are pressed or mouse clicks occur.
#[derive(Debug, Clone, PartialEq)]
pub enum MapAction {
    /// Place or move a legacy waypoint marker at the given world XZ position.
    AddMarker(Vec2),
    /// Remove or clear the current legacy waypoint marker.
    RemoveMarker,
    /// Place a custom colour-coded pin with a short label at world XZ.
    AddPin {
        position: Vec2,
        color: game::PinColor,
        label: String,
    },
    /// Remove a custom pin by its unique id.
    RemovePin(u64),
    /// Mark or unmark a map place (`poi_id` or `town:<key>`) as looted.
    SetPlaceLooted { id: String, looted: bool },
    /// Toggle visibility of one overlay layer on the big map.
    ToggleLayer(game::MapLayer),
    /// Close the map UI.
    Close,
}
