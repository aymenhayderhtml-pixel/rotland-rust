use game_player::Riding;

#[test]
fn riding_default_is_none() {
    assert!(Riding::default().is_none());
}

#[test]
fn riding_car_id_only_for_car() {
    assert_eq!(Riding::Car("a".into()).car_id(), Some("a"));
    assert_eq!(Riding::Boat("a".into()).car_id(), None);
    assert_eq!(Riding::None.car_id(), None);
}

#[test]
fn riding_boat_id_only_for_boat() {
    assert_eq!(Riding::Boat("b".into()).boat_id(), Some("b"));
    assert_eq!(Riding::Car("b".into()).boat_id(), None);
}

#[test]
fn riding_car_and_boat_differ_with_same_id() {
    assert_ne!(Riding::Car("a".into()), Riding::Boat("a".into()));
}

#[test]
fn riding_is_none_only_for_none() {
    assert!(!Riding::Car("a".into()).is_none());
    assert!(!Riding::Horse("h".into()).is_none());
    assert!(Riding::None.is_none());
}
