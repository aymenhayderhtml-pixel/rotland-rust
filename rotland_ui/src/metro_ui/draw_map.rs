//! Big-map drawing for New Halden: outline, explored streets and the centre label.
//! Nothing is drawn until the city is discovered (no hint before that).

/// Outline line width in screen pixels.
const OUTLINE_WIDTH_PX: f32 = 2.0; // new: DECISIONS 2026-11-26 (outline width from the task)
/// Avenue width multiplier and the zoom boost, same as the Ashford streets in `draw_city.rs`.
const AVENUE_RATIO: f32 = 1.5; // moved: rotland_ui/src/map_ui/draw_city.rs (avenue width)
const ZOOM_BOOST: f32 = 1.5; // moved: rotland_ui/src/map_ui/draw_city.rs (street zoom boost)
/// Extra world margin around the view when culling streets, in screen pixels.
const CULL_MARGIN_PX: f32 = 32.0; // moved: rotland_ui/src/map_ui/draw_city.rs (cull margin)
/// Label shadow offset in screen pixels (same as Ashford).
const SHADOW_OFFSET_PX: f32 = 1.0; // moved: rotland_ui/src/map_ui/draw_city.rs (label shadow)
/// Shadow alpha under the label (same as Ashford).
const SHADOW_ALPHA: u8 = 220; // moved: rotland_ui/src/map_ui/draw_city.rs (label shadow)
/// How far (pixels) an off-frame label is kept inside the map frame.
const LABEL_EDGE_PX: f32 = 16.0; // new: DECISIONS 2026-11-28 (keeps the edge label readable)
/// How close (metres) a point must be to a centre to take its label.
const R45_MARK_NEAR_M: f32 = 1.0; // new: DECISIONS 2026-11-28

mod config;
mod draw;
mod labels;

pub use config::MetroMapConfig;
pub use draw::draw_metro_map;
pub use labels::{
    r45_label_for, r46a_label_for, rooftop_label_for, R45MapLabels, R46aMapLabels,
    RooftopMapLabels,
};
