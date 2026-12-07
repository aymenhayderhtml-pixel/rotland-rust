//! Small egui drawing helpers for the HUD mini-map.

mod features;
mod markers;
mod streets;

pub(super) use features::{draw_horse_mark, draw_lake_features, draw_mega_herd_marks, draw_player};
pub(super) use markers::{draw_camp_outlines, draw_marker};
pub(super) use streets::draw_streets_and_road;

#[cfg(test)]
mod tests {
    use glam::Vec2;

    #[test]
    fn minimap_lake_dock_endpoint_world_to_minimap_transform() {
        let player = Vec2::new(100.0, 200.0);
        let radius_metres = 60.0;
        let radius_px = 86.0;

        let dock_start = Vec2::new(130.0, 200.0);
        let off = game::world_to_minimap_offset(dock_start, player, radius_metres, radius_px);
        assert!((off.x - 43.0).abs() < 1e-4);
        assert!(off.y.abs() < 1e-4);
    }

    #[test]
    fn minimap_street_endpoint_world_to_minimap_transform() {
        let player = Vec2::new(100.0, 200.0);
        let radius_metres = 60.0;
        let radius_px = 86.0;

        // Street end point 30m East of player (+X)
        let street_end_east = Vec2::new(130.0, 200.0);
        let off_east =
            game::world_to_minimap_offset(street_end_east, player, radius_metres, radius_px);
        assert!((off_east.x - 43.0).abs() < 1e-4);
        assert!(off_east.y.abs() < 1e-4);

        // Street end point 40m North of player (-Y/-Z)
        let street_end_north = Vec2::new(100.0, 160.0);
        let off_north =
            game::world_to_minimap_offset(street_end_north, player, radius_metres, radius_px);
        assert!(off_north.x.abs() < 1e-4);
        assert!((off_north.y - (-40.0 / 60.0 * 86.0)).abs() < 1e-4);

        // Clipping: segment crossing the minimap boundary
        let seg_start = off_east;
        let seg_end = Vec2::new(200.0, 0.0);
        let clipped = game::clip_segment_to_circle(seg_start, seg_end, radius_px);
        assert!(clipped.is_some());
        let (ca, cb) = clipped.unwrap();
        assert_eq!(ca, seg_start);
        assert!((cb.length() - radius_px).abs() < 1e-4);
    }
}
