use glam::Vec2;

use super::*;
use crate::biome::BiomeId;
use crate::towns::TownSite;

fn data() -> RailData {
    RailData::from_json(include_str!("../../../data/train.json")).expect("valid train.json")
}

fn towns() -> Vec<TownSite> {
    let d = data();
    d.route
        .iter()
        .enumerate()
        .map(|(i, key)| {
            let angle = i as f32 * std::f32::consts::FRAC_PI_2;
            TownSite {
                key: key.clone(),
                name: key.clone(),
                biome: BiomeId::Plains,
                center: Vec2::new(angle.cos(), angle.sin()) * (3400.0 + i as f32 * 200.0),
                radius: 120.0,
                street_dir: Vec2::X,
                lots: Vec::new(),
            }
        })
        .collect()
}

#[test]
fn rail_line_has_every_route_station_in_order() {
    let line = RailLine::build(&data(), &towns(), Vec2::ZERO);
    assert_eq!(line.stations().len(), 4);
    assert!(line.length() > 10_000.0, "length {}", line.length());
    for pair in line.stations().windows(2) {
        assert!(pair[1].s > pair[0].s, "station distance must grow: {:?} {:?}", pair[0], pair[1]);
    }
    assert!(line.stations()[0].s.abs() < 1e-3, "first station starts the loop");
}

#[test]
fn point_at_wraps_and_agrees_with_stations() {
    let line = RailLine::build(&data(), &towns(), Vec2::ZERO);
    let len = line.length();
    let a = line.point_at(50.0);
    let b = line.point_at(50.0 + len);
    assert!((a.pos - b.pos).length() < 1e-3, "point_at wraps the loop");
    for st in line.stations() {
        let tp = line.point_at(st.s);
        assert!((tp.pos - st.pos).length() < 1e-3);
        assert!((tp.tangent.length() - 1.0).abs() < 1e-3);
    }
}

#[test]
fn nearest_station_and_town_lookup() {
    let line = RailLine::build(&data(), &towns(), Vec2::ZERO);
    let st = &line.stations()[2];
    let (idx, dist) = line.station_near(st.pos + Vec2::new(3.0, 0.0), 10.0).expect("station near");
    assert_eq!(idx, 2);
    assert!(dist < 4.0);
    assert_eq!(line.station_index(&st.town), Some(2));
    assert!(line.station_near(Vec2::new(-9000.0, 0.0), 10.0).is_none());
}

#[test]
fn height_field_flattens_the_bed() {
    let d = data();
    let line = RailLine::build(&d, &towns(), Vec2::ZERO);
    let base = |x: f32, z: f32| 12.0 + x * 0.02 + z * 0.01;
    let field = RailHeightField::build(&line, &d, &base);
    let st = &line.stations()[1];
    let (h, w) = field.sample(st.pos.x, st.pos.y).expect("on the track");
    assert!((w - 1.0).abs() < 1e-3, "centre weight {w}");
    assert!((h - base(st.pos.x, st.pos.y)).abs() < 6.0, "bed follows the ground: {h}");
    assert!(field.sample(st.pos.x + 500.0, st.pos.y).is_none(), "far from the track");
}

#[test]
fn track_and_station_props_fall_in_the_station_chunk() {    let d = data();
    let line = RailLine::build(&d, &towns(), Vec2::ZERO);
    let st = &line.stations()[0];
    let coord = chunk_of(st.pos);
    let height = |x: f32, z: f32| 5.0 + x * 0.01 + z * 0.01;
    let track = track_props_in_chunk(&line, &d, coord, &height);
    assert!(!track.is_empty(), "track pieces in the station chunk");
    for p in &track {
        assert_eq!(p.model, TRACK_MODEL);
        assert!((p.position.y - height(p.position.x, p.position.z)).abs() < 1e-4);
        assert_eq!(chunk_of(Vec2::new(p.position.x, p.position.z)), coord);
    }
    let station = station_props_in_chunk(&line, &d, coord, &height);
    assert!(station.iter().any(|p| p.model == PLATFORM_MODEL));
    assert!(station.iter().any(|p| p.model == SIGN_MODEL));
}

