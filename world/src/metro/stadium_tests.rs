//! Unit tests for the stadium: data checks, site, gates, layout coverage and chunk split.

use glam::Vec2;

use crate::metro::config::MetroConfig;
use crate::metro::damage::{damage_sites, default_damage};
use crate::metro::highway::{Highway, HighwayHeightField};
use crate::metro::jam::plan_jam;
use crate::metro::layout::{MetroLayout, Reserved};
use crate::metro::paint::MetroLook;
use crate::metro::place::MetroSite;
use crate::metro::state::{MetroWorld, index_towers_by_block};
use crate::metro::stadium::{
    StadiumLayout, default_stadium, in_stadium_clear, stadium_clear_contains, stadium_contains,
    stadium_in_chunk, stadium_site,
};
use crate::metro::towers::plan_towers;

const CHUNK_M: f32 = 64.0; // data: metro.json blockSize
const GROUND_Y: f32 = 12.0; // new: DECISIONS 2026-11-28 (a flat test ground)
/// Street half width kept clear between the stadium and its group edge. // data: metro.json streetWidth
const MARGIN_M: f32 = 6.0;
/// Over-scan around the stadium centre when collecting every chunk.
const SCAN_RADIUS_M: f32 = 100.0; // new: DECISIONS 2026-11-28

fn test_metro(center: Vec2, yaw: f32) -> MetroWorld {
    let config = MetroConfig::load_from_file(paths::repo_path("data/metro.json")).expect("metro.json");
    let look = MetroLook::load_from_file(paths::repo_path("data/metro.json")).expect("look");
    let site = MetroSite {
        key: config.key.clone(), name: config.name.clone(), center, yaw, ground_y: GROUND_Y,
        half_size: config.size_blocks as f32 * config.block_size * 0.5,
    };
    let layout = MetroLayout::generate(site, &config);
    let towers = plan_towers(&layout, &config);
    let entrance = layout.site.to_world(Vec2::new(0.0, layout.site.half_size));
    let out = (entrance - layout.site.center).normalize_or(Vec2::Y);
    let highway = Highway {
        from_town: "blackwater".into(),
        points: vec![entrance + out * 800.0, entrance],
        width: config.highway.highway_width,
    };
    let highway_field = HighwayHeightField::build(&highway, GROUND_Y, &|_, _| GROUND_Y, &config);
    let jam = plan_jam(&highway, &layout, &config);
    let towers_by_block = index_towers_by_block(&towers);
    let damage = damage_sites(&layout, &towers, default_damage());
    MetroWorld { config, layout, towers, highway, highway_field, jam, look, towers_by_block, damage, car_walls: Default::default(), wire_lines: Default::default() }
}

fn flat_height(_x: f32, _z: f32) -> f32 {
    GROUND_Y
}

fn fixture() -> MetroWorld {
    test_metro(Vec2::new(6000.0, -2000.0), 0.7)
}

fn site(metro: &MetroWorld) -> crate::metro::stadium::StadiumSite {
    stadium_site(&metro.layout).expect("the reserved 2x2 stadium group must exist")
}

/// Half the size of the stadium group rectangle, in site-local metres.
fn group_half(metro: &MetroWorld) -> Vec2 {
    let blocks = metro.layout.blocks.iter().filter(|b| b.reserved == Some(Reserved::Stadium));
    let (lo, hi) = blocks.fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), b| {
        (lo.min(b.rect.0), hi.max(b.rect.1))
    });
    (hi - lo) * 0.5
}

/// Every chunk covering the stadium and a margin around it.
fn site_chunks(metro: &MetroWorld) -> Vec<(i32, i32)> {
    let c = site(metro).centre;
    let (lo, hi) = (c - Vec2::splat(SCAN_RADIUS_M), c + Vec2::splat(SCAN_RADIUS_M));
    let mut out = Vec::new();
    for cx in (lo.x / CHUNK_M).floor() as i32..=(hi.x / CHUNK_M).ceil() as i32 {
        for cz in (lo.y / CHUNK_M).floor() as i32..=(hi.y / CHUNK_M).ceil() as i32 {
            out.push((cx, cz));
        }
    }
    out
}

fn json_with(outer: &str, gates: usize, crate_table: &str) -> String {
    let gate = r#"{"model":"g","x":0.0,"z":0.0,"yaw":0.0}"#;
    let gate_list = vec![gate; gates].join(",");
    format!(
        r#"{{"outerHalf":{outer},"pitchHalf":[45.0,27.0],
        "stands":[{{"model":"s","x":0.0,"z":0.0,"yaw":0.0}}],
        "gates":[{gate_list}],
        "pitch":{{"model":"p","x":0.0,"z":0.0,"yaw":0.0}},
        "crates":[{{"x":0.0,"z":0.0,"yaw":0.0,"model":"c","table":"{crate_table}"}}]}}"#
    )
}

#[test]
fn default_data_loads_with_its_label_and_lists() {
    let d = default_stadium();
    assert_eq!(d.map_label, "Stadium");
    assert!(!d.stands.is_empty() && d.gates.len() == 4 && !d.crates.is_empty());
    assert!(d.crates.iter().all(|c| !c.table.is_empty()));
}

#[test]
fn bad_json_is_rejected() {
    assert!(StadiumLayout::from_json(&json_with("[20.0,20.0]", 4, "metro_stadium")).is_err(), "outer < pitch");
    assert!(StadiumLayout::from_json(&json_with("[56.0,42.0]", 3, "metro_stadium")).is_err(), "three gates");
    assert!(StadiumLayout::from_json(&json_with("[56.0,42.0]", 4, "")).is_err(), "empty table");
    assert!(StadiumLayout::from_json(&json_with("[56.0,42.0]", 4, "metro_stadium")).is_ok());
}

#[test]
fn site_is_some_for_the_fixture_and_none_when_a_cell_is_not_stadium() {
    let mut metro = fixture();
    let c = site(&metro).centre;
    assert!(metro.layout.site.contains_square(c));
    let block = metro.layout.blocks.iter_mut().find(|b| b.reserved == Some(Reserved::Stadium));
    block.expect("a stadium block").reserved = None;
    assert!(stadium_site(&metro.layout).is_none());
}

#[test]
fn outer_oval_and_gates_fit_the_group_minus_a_street_margin() {
    let metro = fixture();
    let s = site(&metro);
    let limit = group_half(&metro) - Vec2::splat(MARGIN_M);
    let outer = Vec2::from(default_stadium().outer_half);
    assert!(outer.x <= limit.x && outer.y <= limit.y, "outerHalf {outer:?} must fit {limit:?}");
    for (i, g) in s.gates.iter().enumerate() {
        let l = s.to_local(*g);
        assert!(l.abs().x <= limit.x && l.abs().y <= limit.y, "gate {i} outside the group");
    }
}

#[test]
fn each_gate_sits_on_the_outer_oval() {
    let metro = fixture();
    let s = site(&metro);
    for (i, g) in s.gates.iter().enumerate() {
        let l = s.to_local(*g);
        let dir = l.normalize();
        let inside = s.to_world(l.x - dir.x, l.y - dir.y);
        let outside = s.to_world(l.x + dir.x, l.y + dir.y);
        assert!(stadium_contains(&s, inside), "gate {i}: 1 m inside must be inside");
        assert!(!stadium_contains(&s, outside), "gate {i}: 1 m outside must be outside");
    }
}

#[test]
fn every_entry_is_inside_the_outer_box_and_relief_is_inside_the_pitch() {
    let d = default_stadium();
    let (o, p) = (Vec2::from(d.outer_half), Vec2::from(d.pitch_half));
    let inside = |e: &crate::metro::stadium::StadiumEntry, half: Vec2| e.x.abs() <= half.x && e.z.abs() <= half.y;
    for e in d.stands.iter().chain(&d.floodlights).chain(&d.gates).chain(&d.goals) {
        assert!(inside(e, o), "{} at ({}, {}) outside outerHalf", e.model, e.x, e.z);
    }
    assert!(inside(&d.pitch, o));
    for e in d.relief_camp.iter() {
        assert!(inside(e, p), "relief {} at ({}, {}) outside pitchHalf", e.model, e.x, e.z);
    }
    for c in &d.crates {
        assert!(c.x.abs() <= p.x && c.z.abs() <= p.y, "crate at ({}, {}) outside pitchHalf", c.x, c.z);
    }
}

#[test]
fn pitch_centre_is_the_stadium_centre() {
    let metro = fixture();
    let s = site(&metro);
    let d = default_stadium();
    assert_eq!((d.pitch.x, d.pitch.z), (0.0, 0.0));
    assert!(s.to_world(d.pitch.x, d.pitch.z).distance(s.centre) < 1e-3);
}

#[test]
fn chunks_split_every_prop_and_crate_exactly_once() {
    let metro = fixture();
    let d = default_stadium();
    let (mut props, mut crates) = (0usize, 0usize);
    for c in site_chunks(&metro) {
        let got = stadium_in_chunk(&metro, c, &flat_height);
        props += got.props.len();
        crates += got.crates.len();
    }
    let expected = d.stands.len() + d.floodlights.len() + d.gates.len() + 1 + d.goals.len() + d.relief_camp.len();
    assert_eq!(props, expected, "each prop in exactly one chunk");
    assert_eq!(crates, d.crates.len(), "each crate in exactly one chunk");
}

#[test]
fn every_crate_table_name_is_not_empty() {
    assert!(default_stadium().crates.iter().all(|c| !c.table.trim().is_empty()));
}

#[test]
fn clear_zone_covers_the_oval_the_apron_and_the_gate_plazas() {
    let metro = fixture();
    let site = site(&metro);
    let apron = default_stadium().apron_m;
    assert!(apron > 0.0, "stadium.json apronM must be set");
    // Oval centre, a point on the apron past the east and north gates, and past the south gate.
    assert!(in_stadium_clear(&metro.layout, site.centre));
    assert!(in_stadium_clear(&metro.layout, site.to_world(site.outer_half.x + apron * 0.5, 0.0)));
    assert!(in_stadium_clear(&metro.layout, site.to_world(0.0, -(site.outer_half.y + apron * 0.5))));
    assert!(in_stadium_clear(&metro.layout, site.to_world(0.0, site.outer_half.y + apron * 0.5)));
    // Just past the apron, and far away, the clear zone ends.
    assert!(!stadium_clear_contains(&site, apron, site.to_world(site.outer_half.x + apron + 2.0, 0.0)));
    assert!(!in_stadium_clear(&metro.layout, site.centre + Vec2::new(400.0, 0.0)));
    // The oval itself is inside the clear zone wherever a stand or the pitch is.
    for e in default_stadium().stands.iter().chain(&default_stadium().relief_camp) {
        assert!(in_stadium_clear(&metro.layout, site.to_world(e.x, e.z)), "{} at ({}, {})", e.model, e.x, e.z);
    }
}

