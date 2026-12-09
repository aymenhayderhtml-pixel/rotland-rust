//! Tests for the generic inside-world data and mode rules (V10 W3).

use glam::Vec3;

use super::*;

/// A tiny two-part layout: part 0 ("door", seen from outside) then part 1 ("hall"), along +X.
struct Line;

impl InsideLayout for Line {
    fn part_at(&self, local: Vec3) -> Option<usize> {
        match local.x {
            x if (0.0..5.0).contains(&x) => Some(0),
            x if (5.0..10.0).contains(&x) => Some(1),
            _ => None,
        }
    }

    fn part_index(&self, name: &str) -> Option<usize> {
        match name {
            "door" => Some(0),
            "hall" => Some(1),
            _ => None,
        }
    }

    fn part_name(&self, part: usize) -> String {
        ["door", "hall"][part].into()
    }

    fn hops_from(&self, part: usize) -> Vec<usize> {
        if part == 0 { vec![0, 1] } else { vec![1, 0] }
    }
}

#[test]
fn classify_is_inside_only_past_the_outside_parts() {
    let line = Line;
    let outside = [0];
    let door = classify(&line, &outside, Vec3::new(1.0, 0.0, 0.0));
    assert!(!door.inside, "the door part is seen from outside");
    assert_eq!(door.part, Some(0));
    let hall = classify(&line, &outside, Vec3::new(7.0, 0.0, 0.0));
    assert!(hall.inside, "the hall part is past the door");
    assert_eq!(hall.part, Some(1));
    let rock = classify(&line, &outside, Vec3::new(20.0, 0.0, 0.0));
    assert!(!rock.inside && rock.part.is_none(), "a point in rock is not inside");
}

#[test]
fn resolving_names_skips_unknown_ones() {
    let line = Line;
    let names = vec!["hall".to_string(), "nowhere".to_string(), "door".to_string()];
    assert_eq!(resolve_parts(&line, &names), vec![1, 0]);
}

#[test]
fn blocks_are_drawn_by_hops_inside_and_by_outside_parts_outside() {
    let hops = [0, 1, 2];
    assert!(within_hops(&[0], &hops, 1), "the camera's own part is drawn");
    assert!(within_hops(&[2], &hops, 2), "two hops away is drawn at max 2");
    assert!(!within_hops(&[2], &hops, 1), "two hops away is not drawn at max 1");
    assert!(!within_hops(&[], &hops, 3), "a block with no parts is never drawn");
    assert!(touches_any(&[3, 0], &[0]), "a block touching an outside part is drawn outside");
    assert!(!touches_any(&[3], &[0]), "a block away from every outside part is hidden");
}

#[test]
fn the_mine_is_entry_one_of_the_data_list() {
    let cfg = InsideWorldsConfig::from_repo().expect("data/inside_worlds.json");
    assert_eq!(cfg.worlds[0].id, "mine", "the mine is entry #1");
    let mine = cfg.world("mine").expect("the mine entry");
    assert_eq!(mine.layout, "mine");
    assert!(!mine.outside_parts.is_empty(), "the mine has parts seen from outside");
    assert!(mine.draw.visible_hops > 0);
}

#[test]
fn bad_data_is_an_error() {
    let twice = r#"{"worlds":[
        {"id":"a","layout":"x","portal":[0,0,0],"outsideParts":[],"lamps":{"rgb":[1,1,1],"rangeM":1,"energy":1,"angleDeg":90,"dynamic":1},"draw":{"rangeM":1,"uploadsPerFrame":1,"visibleHops":1},"solid":{"rangeM":1,"offExtraM":0},"insideSdfM":1,"actorKeepM":1},
        {"id":"a","layout":"x","portal":[0,0,0],"outsideParts":[],"lamps":{"rgb":[1,1,1],"rangeM":1,"energy":1,"angleDeg":90,"dynamic":1},"draw":{"rangeM":1,"uploadsPerFrame":1,"visibleHops":1},"solid":{"rangeM":1,"offExtraM":0},"insideSdfM":1,"actorKeepM":1}
    ]}"#;
    assert!(InsideWorldsConfig::from_json(twice).is_err(), "a repeated id is an error");
    let none = r#"{"worlds":[]}"#;
    assert!(InsideWorldsConfig::from_json(none).is_err(), "an empty list is an error");
}
