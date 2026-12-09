//! Map, compass markers, and exploration system (port of scripts/UI/ and scripts/World/ map logic).

mod buildings;
mod city;
mod compass;
mod explore;
mod job_pins;
mod icons;
mod lake;
mod markers;
mod math;
mod minimap;
mod minimap_tiles;
pub mod noise_rings;
mod pins;
mod state;
mod tiles;

pub use buildings::*;
pub use city::{
    CITY_BLOCKED_COLOR, CITY_ROAD_COLOR, CITY_STREET_COLOR, CITY_STREET_MIN_PX, city_center,
    district_center, explored_segment_spans, is_city_center_revealed, is_district_revealed,
    is_road_discovered, is_segment_any_explored, is_segment_explored, map_visible_world_bounds,
    segment_in_bounds,
};
pub use compass::{
    HALF_VIEW_DEG, bearing_to_view_deg, direction_name, marker_x, relative_angle_deg,
};
pub use explore::{CELL_SIZE, CELLS_PER_CHUNK, MapExplore};
pub use icons::{
    BOUNTY_COLOR, BUILDING_COLOR, CAMP_COLOR, DIM_COLOR, MapIconKind, OUTLINE_COLOR, PLAYER_COLOR,
    SKULL_COLOR, WAYPOINT_COLOR,
};
pub use job_pins::{JobPinSources, job_pin_markers};
pub use lake::{
    is_lake_discovered, simplify_shore, LakeMapData, LakeMapDock, LakeMapFishingSpot, LakeMapLot,
    LAKE_DOCK_COLOR, LAKE_DOCK_WIDTH, LAKE_FISHING_SPOT_COLOR, LAKE_FISHING_SPOT_RADIUS,
    LAKE_LABEL_COLOR, LAKE_LABEL_SIZE, LAKE_SHORE_COLOR, LAKE_SHORE_WIDTH, LAKE_VILLAGE_LOT_COLOR,
    LAKE_VILLAGE_LOT_OUTLINE, LAKE_WATER_COLOR, MAX_SHORE_POINTS,
};
pub use markers::{MapMarker, MapMarkerKind, collect_markers, letter_for};
pub use math::{MAP_DEFAULT_ZOOM, SCALES, screen_to_world, step_zoom, world_to_screen};
pub use minimap::{
    MinimapCampOutline, MinimapCampSite, MinimapConfig, MinimapCorner, MinimapMarker, MinimapScale,
    clip_segment_to_circle, collect_minimap_camp_outlines, collect_minimap_markers,
    collect_minimap_zombies, minimap_chunk_window, minimap_circle, minimap_player_axes,
    world_to_minimap_offset,
};
pub use minimap_tiles::{
    MINIMAP_PATCH_SIZE, MINIMAP_UNEXPLORED_RGB, minimap_patch_bounds, render_minimap_patch,
    sample_chunk_terrain_bilinear, smooth_explored_coverage,
};
pub use noise_rings::{NoiseKind, NoiseRing, NoiseRingConfig, NoiseRings};
pub use pins::{
    MAP_PINS_SAVE_ID, MAX_PIN_LABEL_LEN, MapLayer, MapLayerToggles, MapPin, MapPinsState,
    PinColor, sanitize_pin_label,
};
pub use state::{MapBuilding, MapState};
pub use tiles::{
    CLIFF_COLOR, CLIFF_SLOPE, TEXEL_METRES, TEXELS_PER_CHUNK, UNEXPLORED_COLOR,
    render_chunk_terrain_rgb, render_chunk_tiles,
};
