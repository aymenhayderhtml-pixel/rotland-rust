//! Unit tests for `tunnel.rs` and `tunnel_path.rs` (R46b tunnel layout).

use glam::{Vec2, Vec3};

use crate::metro::config::MetroConfig;
use crate::metro::layout::MetroLayout;
use crate::metro::place::MetroSite;
use crate::metro::subway::{SubwayStation, subway_stations};
use crate::metro::tunnel::{
    SubwayTunnel, default_tunnels, piece_count, piece_span, point_at_fraction, subway_tunnels,
    tunnel_at, tunnel_contains_underground, tunnel_length_m,
};
use crate::metro::tunnel_path::{locate, runs};
use crate::metro::tunnel_props::tunnel_pieces;

fn stations() -> Vec<SubwayStation> {
    stations_at_yaw(0.3)
}

/// The stations on a metro grid turned by `yaw` (the real site yaw varies per seed).
fn stations_at_yaw(yaw: f32) -> Vec<SubwayStation> {
    let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json")).unwrap();
    let site = MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw,
        half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
        ground_y: 12.0,
    };
    let layout = MetroLayout::generate(site, &cfg);
    subway_stations(&layout)
}

fn tunnels() -> (Vec<SubwayStation>, Vec<SubwayTunnel>) {
    let st = stations();
    let tu = subway_tunnels(&st);
    (st, tu)
}

fn named<'a>(tu: &'a [SubwayTunnel], id: &str) -> &'a SubwayTunnel {
    tu.iter().find(|t| t.id == id).expect("tunnel exists")
}

fn station<'a>(st: &'a [SubwayStation], id: &str) -> &'a SubwayStation {
    st.iter().find(|s| s.id == id).expect("station exists")
}

/// The two platform ends of `st` at track centre, as world XZ.
fn platform_ends(st: &SubwayStation) -> [Vec2; 2] {
    let half = st.layout.sizes.platform_m[0] * 0.5;
    let tz = crate::metro::subway::platform_track_z(&st.layout) + st.layout.sizes.car_width_m * 0.5;
    [st.to_world(Vec2::new(half, tz)), st.to_world(Vec2::new(-half, tz))]
}

fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

#[test]
fn two_tunnels_with_the_data_ids() {
    let (_, tu) = tunnels();
    let ids: Vec<&str> = tu.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids, ["centre_west", "centre_east"]);
    let pairs = &default_tunnels().pairs;
    for (t, p) in tu.iter().zip(pairs) {
        assert_eq!((t.from.as_str(), t.to.as_str()), (p.from.as_str(), p.to.as_str()));
    }
}

#[test]
fn each_mouth_is_the_platform_end_nearest_the_partner() {
    let (st, tu) = tunnels();
    for t in &tu {
        let a = station(&st, &t.from);
        let b = station(&st, &t.to);
        let ends_a = platform_ends(a);
        let ends_b = platform_ends(b);
        let near_a = ends_a.iter().min_by(|x, y| x.distance(b.centre).total_cmp(&y.distance(b.centre))).unwrap();
        let near_b = ends_b.iter().min_by(|x, y| x.distance(a.centre).total_cmp(&y.distance(a.centre))).unwrap();
        assert!(xz(t.centreline[0]).distance(*near_a) < 0.1, "{}: start mouth", t.id);
        assert!(xz(*t.centreline.last().unwrap()).distance(*near_b) < 0.1, "{}: end mouth", t.id);
    }
}

#[test]
fn centre_uses_both_ends_for_its_two_tunnels() {
    let (st, tu) = tunnels();
    let centre = station(&st, "centre");
    let starts: Vec<Vec2> = tu.iter().filter(|t| t.from == "centre").map(|t| xz(t.centreline[0])).collect();
    assert_eq!(starts.len(), 2);
    assert!(starts[0].distance(starts[1]) > 10.0, "the two centre mouths must differ");
    for m in starts {
        assert!(platform_ends(centre).iter().any(|e| e.distance(m) < 0.1));
    }
}

#[test]
fn path_is_long_gentle_and_flat() {
    let (st, tu) = tunnels();
    for t in &tu {
        let len = tunnel_length_m(t);
        assert!((150.0..=260.0).contains(&len), "{}: length {len}", t.id);
        let c = &t.centreline;
        let dirs: Vec<Vec2> = c.windows(2).map(|w| (xz(w[1]) - xz(w[0])).normalize()).collect();
        for w in dirs.windows(2) {
            let bend = w[0].dot(w[1]).clamp(-1.0, 1.0).acos().to_degrees();
            assert!(bend <= default_tunnels().max_bend_deg + 1e-3, "{}: bend {bend}", t.id);
        }
        let floor = station(&st, &t.from).platform_floor_y;
        for p in c {
            assert!((p.y - floor).abs() < 1e-4, "{}: floor", t.id);
        }
    }
}

#[test]
fn west_tunnel_jogs_sideways_and_walkway_is_world_plus_z() {
    let (_, tu) = tunnels();
    let t = named(&tu, "centre_west");
    let rs = runs(&t.centreline);
    for r in &rs {
        assert!(r.lat.y > 0.0, "walkway lateral must point to world +z");
    }
    assert_eq!(t.walkway_side_z, 1.0);
}

#[test]
fn pieces_are_at_most_one_piece_long_and_counted() {
    let (_, tu) = tunnels();
    let step = default_tunnels().piece_length_m;
    for t in &tu {
        let total = tunnel_length_m(t);
        assert_eq!(piece_count(t), (total / step).ceil() as usize, "{}", t.id);
        for k in 0..piece_count(t) {
            let (s0, s1) = piece_span(t, k);
            assert!(s1 - s0 <= step + 1e-4 && s1 > s0, "{}: piece {k}", t.id);
        }
    }
}

#[test]
fn wreck_sits_on_the_centreline_at_half_way() {
    let (_, tu) = tunnels();
    for t in &tu {
        let mid = point_at_fraction(t, 0.5);
        assert!(mid.distance(t.wreck.centre) < 0.5, "{}", t.id);
        assert!((t.wreck.gap_m - default_tunnels().gap_m).abs() < 1e-6);
    }
}

#[test]
fn underground_inside_the_bore_only() {
    let (st, tu) = tunnels();
    let t = named(&tu, "centre_east");
    let street = station(&st, &t.from).ground_y;
    let inside = point_at_fraction(t, 0.3);
    assert!(tunnel_contains_underground(t, inside), "bore point must be underground");
    let at_street = Vec3::new(inside.x, street, inside.z);
    assert!(!tunnel_contains_underground(t, at_street), "same XZ on the street is not underground");
    let before = t.centreline[0] - (t.centreline[1] - t.centreline[0]).normalize() * 1.0;
    assert!(!tunnel_contains_underground(t, before), "1 m back from the mouth is outside the tunnel");
    assert!(tunnel_at(&tu, inside).is_some_and(|x| x.id == "centre_east"));
    assert!(tunnel_at(&tu, at_street).is_none());
}

#[test]
fn door_is_on_the_far_wall_at_a_quarter() {
    let (_, tu) = tunnels();
    let d = default_tunnels();
    for t in &tu {
        assert_eq!(t.doors.len(), 1, "{}", t.id);
        let rs = runs(&t.centreline);
        let (s, lat) = locate(&rs, xz(t.doors[0].at)).expect("door on the path");
        assert!((lat + t.bore_width_m * 0.5).abs() < 0.01, "{}: far wall lateral {lat}", t.id);
        assert!((s - tunnel_length_m(t) * d.door_fraction).abs() < 0.05, "{}: door arc {s}", t.id);
        let (_, room_lat) = locate(&rs, xz(t.room_centre)).expect("room on the path");
        assert!(room_lat < -t.bore_width_m * 0.5, "{}: room lies behind the far wall", t.id);
    }
}

#[test]
fn tunnel_numbers_match_the_data_and_have_a_why() {
    let text = std::fs::read_to_string(paths::repo_path("data/subway.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let block = &json["tunnels"];
    assert!(block["_why"].is_string(), "tunnels block needs a _why");
    let d = default_tunnels();
    assert_eq!(d.bore_width_m, 6.0);
    assert_eq!(d.bore_height_m, 3.2);
    assert_eq!(d.piece_length_m, 16.0);
    assert_eq!(d.mouth_lead_m, 6.0);
    assert_eq!(d.walkway_width_m, 0.8);
    assert_eq!(d.walkway_raise_m, 0.3);
    assert_eq!(d.wreck_length_m, 10.0);
    assert_eq!(d.wreck_width_m, 2.8);
    assert_eq!(d.wreck_tilt_deg, 12.0);
    assert_eq!(d.gap_m, 0.9);
    assert_eq!(d.wreck_fraction, 0.5);
    assert_eq!(d.door_fraction, 0.25);
    assert_eq!(d.door_width_m, 1.0);
    assert_eq!(d.door_height_m, 2.2);
    assert_eq!(d.room_length_m, 6.0);
    assert_eq!(d.room_depth_m, 4.0);
    assert_eq!(d.room_height_m, 2.8);
    assert_eq!(d.zombie_fractions, vec![0.35, 0.65, 0.85]);
    assert_eq!(d.crate_counts.service, 2);
    assert_eq!(d.crate_counts.wreck, 2);
    assert_eq!(d.tunnel_walk_limit_s, 120.0);
    assert_eq!(d.signal_every_m, 48.0);
    assert_eq!(d.puddle_count, 3);
    assert!(json["flagPoses"]["tunnelPoseFraction"].is_number());
}

/// Used by the walk tests: the built tunnels from the real data.
pub(crate) fn built() -> (Vec<SubwayStation>, Vec<SubwayTunnel>) {
    tunnels()
}

#[test]
fn bends_hold_for_other_site_yaws() {
    for yaw in [0.0_f32, 0.6] {
        let st = stations_at_yaw(yaw);
        let tu = subway_tunnels(&st);
        assert_eq!(tu.len(), 2, "yaw {yaw}: both tunnels");
        for t in &tu {
            let dirs: Vec<Vec2> = t.centreline.windows(2).map(|w| (xz(w[1]) - xz(w[0])).normalize()).collect();
            for w in dirs.windows(2) {
                let bend = w[0].dot(w[1]).clamp(-1.0, 1.0).acos().to_degrees();
                assert!(bend <= default_tunnels().max_bend_deg + 1e-3, "yaw {yaw} {}: bend {bend}", t.id);
            }
            let len = tunnel_length_m(t);
            assert!((150.0..=260.0).contains(&len), "yaw {yaw} {}: length {len}", t.id);
        }
    }
}

#[test]
fn props_place_every_piece_and_fixture() {
    let (_, tu) = tunnels();
    for t in &tu {
        let pieces = tunnel_pieces(t);
        let count = |name: &str| pieces.iter().filter(|p| p.0 == name).count();
        let n = piece_count(t);
        assert_eq!(count("subway_tunnel_segment"), n, "{}: tube pieces", t.id);
        assert_eq!(count("subway_tunnel_track_segment"), n, "{}: track pieces", t.id);
        assert_eq!(count("subway_tunnel_walkway_segment"), n, "{}: walkway pieces", t.id);
        assert_eq!(count("subway_wreck_car"), 1, "{}: one wreck", t.id);
        assert_eq!(count("subway_service_door"), 1, "{}: one door", t.id);
        assert_eq!(count("subway_service_room"), 1, "{}: one room", t.id);
        assert_eq!(count("subway_tunnel_puddle"), default_tunnels().puddle_count as usize, "{}: puddles", t.id);
    }
}
