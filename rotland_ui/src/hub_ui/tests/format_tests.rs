use std::collections::HashMap;

use crate::hub_ui::draw_factions::format_rep;
use crate::hub_ui::view::{DogView, HubView};

#[test]
fn test_format_faction_rep() {
    assert_eq!(format_rep(0), "0");
    assert_eq!(format_rep(25), "+25");
    assert_eq!(format_rep(-10), "-10");
    assert_eq!(format_rep(100), "+100");
}

#[test]
fn test_format_play_time() {
    assert_eq!(HubView::format_play_time(0.0), "0h 00m");
    assert_eq!(HubView::format_play_time(59.0), "0h 00m");
    assert_eq!(HubView::format_play_time(60.0), "0h 01m");
    assert_eq!(HubView::format_play_time(3600.0), "1h 00m");
    assert_eq!(HubView::format_play_time(3665.0), "1h 01m");
    assert_eq!(HubView::format_play_time(7325.0), "2h 02m");
}

#[test]
fn test_format_distance() {
    assert_eq!(HubView::format_distance(0.0), "0 m");
    assert_eq!(HubView::format_distance(450.0), "450 m");
    assert_eq!(HubView::format_distance(999.0), "999 m");
    assert_eq!(HubView::format_distance(1000.0), "1.00 km");
    assert_eq!(HubView::format_distance(1250.0), "1.25 km");
}

#[test]
fn test_format_by_type() {
    let empty = HashMap::new();
    assert_eq!(HubView::format_by_type(&empty), "None yet");

    let mut kills = HashMap::new();
    kills.insert("walker".to_string(), 9);
    kills.insert("runner".to_string(), 3);
    assert_eq!(HubView::format_by_type(&kills), "Walker 9, Runner 3");

    let mut tied = HashMap::new();
    tied.insert("spitter".to_string(), 5);
    tied.insert("crawler".to_string(), 5);
    assert_eq!(HubView::format_by_type(&tied), "Crawler 5, Spitter 5");
}

#[test]
fn test_format_dog() {
    assert_eq!(HubView::format_dog(None), "No dog");

    let dog = DogView {
        name: "Rex".to_string(),
        mode: "Follow".to_string(),
        hunger: 0.0,
        health: 64.0,
        max_health: 80.0,
        age: 3,
        has_food_in_bag: false,
        pack_inventory: None,
        pack_max_weight: 10.0,
        pack_slots: 4,
    };
    assert_eq!(
        HubView::format_dog(Some(&dog)),
        "Rex (64/80 HP), together 3 days"
    );

    let puppy = DogView {
        name: "Buddy".to_string(),
        mode: "Follow".to_string(),
        hunger: 0.0,
        health: 80.0,
        max_health: 80.0,
        age: 1,
        has_food_in_bag: true,
        pack_inventory: None,
        pack_max_weight: 10.0,
        pack_slots: 4,
    };
    assert_eq!(
        HubView::format_dog(Some(&puppy)),
        "Buddy (80/80 HP), together 1 day"
    );
}
