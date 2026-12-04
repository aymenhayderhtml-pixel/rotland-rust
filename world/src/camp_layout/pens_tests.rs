use std::f32::consts::FRAC_PI_2;

use glam::{Vec2, Vec3};

use super::pens::{camp_pen_place, camp_pen_props, PenKind, PenPlace};
use super::types::CampLayoutConfigData;
use crate::settlement::SettlementSite;

fn site(yaw: f32) -> SettlementSite {
    SettlementSite::new("camp_test", Vec3::ZERO, yaw)
}

#[test]
fn pen_model_place_stable_is_south_of_centre() {
    let cfg = CampLayoutConfigData::default();
    let place = camp_pen_place(&site(0.0), &cfg, PenKind::Stable);
    assert!(place.centre.z > 0.0, "stable should be on the south half: {:?}", place.centre);
}

#[test]
fn pen_model_place_kennel_east_of_stable() {
    let cfg = CampLayoutConfigData::default();
    let stable = camp_pen_place(&site(0.0), &cfg, PenKind::Stable);
    let kennel = camp_pen_place(&site(0.0), &cfg, PenKind::Kennel);
    assert!(kennel.centre.x > stable.centre.x, "kennel {:?} stable {:?}", kennel.centre, stable.centre);
}

#[test]
fn pen_model_props_use_model_names() {
    let cfg = CampLayoutConfigData::default();
    let props = camp_pen_props(&site(0.0), &cfg);
    assert_eq!(props.len(), 2);
    assert!(props.iter().any(|p| p.model == "camp_stable"));
    assert!(props.iter().any(|p| p.model == "camp_kennel"));
}

#[test]
fn pen_model_place_follows_site_yaw() {
    // Stable offset is (-10.5, 9.5). Turned a quarter circle, local x maps onto z and local z onto -x.
    let cfg = CampLayoutConfigData::default();
    let turned = camp_pen_place(&site(FRAC_PI_2), &cfg, PenKind::Stable);
    assert!((turned.centre.x - 9.5).abs() < 1e-3, "x {:?}", turned.centre);
    assert!((turned.centre.z - 10.5).abs() < 1e-3, "z {:?}", turned.centre);
    assert!((turned.yaw - FRAC_PI_2).abs() < 1e-5);
}

#[test]
fn pen_model_config_parses_without_pen_keys() {
    let mut value = serde_json::to_value(CampLayoutConfigData::default()).expect("serialise");
    let map = value.as_object_mut().expect("object");
    for key in ["stableOffset", "stableYaw", "stableHalf", "kennelOffset", "kennelYaw", "kennelHalf"] {
        map.remove(key);
    }
    let json = serde_json::to_string(&value).expect("json");
    let cfg = CampLayoutConfigData::from_json(&json).expect("old data must still parse");
    let default = CampLayoutConfigData::default();
    assert_eq!(cfg.stable_offset, default.stable_offset);
    assert_eq!(cfg.stable_half, default.stable_half);
    assert_eq!(cfg.kennel_offset, default.kennel_offset);
    assert_eq!(cfg.kennel_half, default.kennel_half);
}

// new: DECISIONS 2026-12-04 (clear space around a pen box for any camp prop centre, test only)
const PEN_CLEAR_M: f32 = 3.0;

/// True when a world XZ point is within `margin` of an unrotated box (site yaw 0 in these tests).
fn point_near_box(p: Vec3, place: &PenPlace, margin: f32) -> bool {
    let d = p - place.centre;
    d.x.abs() <= place.half.x + margin && d.z.abs() <= place.half.y + margin
}

/// Every camp prop (walls, gate, towers, buildings, gunsmith) at level 0 and at max levels keeps clear of both pens.
#[test]
fn pen_rules_boxes_clear_of_camp_props() {
    use super::buildings::camp_gunsmith_prop_with_config;
    use super::{camp_upgrade_props_with_config, CampLevels};

    let cfg = CampLayoutConfigData::default();
    let site = site(0.0);
    let zero = CampLevels::default();
    let max = CampLevels { walls: 3, guards: 3, workshop: 3, traders: 4, gunsmith: 3 };
    for levels in [zero, max] {
        let mut props = camp_upgrade_props_with_config(&site, levels, &cfg);
        props.push(camp_gunsmith_prop_with_config(&site, &cfg));
        for kind in [PenKind::Stable, PenKind::Kennel] {
            let place = camp_pen_place(&site, &cfg, kind);
            for prop in &props {
                assert!(
                    !point_near_box(prop.position, &place, PEN_CLEAR_M),
                    "{kind:?} pen {:?} half {:?} is too close to {} at {:?} (levels {levels:?})",
                    place.centre,
                    place.half,
                    prop.model,
                    prop.position
                );
            }
        }
    }
}

/// Both pen boxes stay inside the perimeter wall.
#[test]
fn pen_rules_boxes_inside_wall() {
    let cfg = CampLayoutConfigData::default();
    for kind in [PenKind::Stable, PenKind::Kennel] {
        let place = camp_pen_place(&site(0.0), &cfg, kind);
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let corner = Vec2::new(place.centre.x + sx * place.half.x, place.centre.z + sz * place.half.y);
                // The wall is a square ring: each side sits at +/- wall_radius.
                assert!(corner.abs().max_element() < cfg.wall_radius - 1.0, "{kind:?} corner {corner:?} past the wall");
            }
        }
    }
}
