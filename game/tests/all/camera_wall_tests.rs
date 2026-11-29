use game::camera_rig::{CAMERA_BODY_HIDE_M, SPRING_MARGIN, body_hidden, pulled_spring_length};

const FULL: f32 = 4.0;

#[test]
fn no_wall_keeps_the_full_spring() {
    assert_eq!(pulled_spring_length(FULL, None), FULL);
}

#[test]
fn wall_at_three_metres_stops_the_camera_one_margin_short() {
    let len = pulled_spring_length(FULL, Some(3.0));
    assert!((len - 2.9).abs() < 1e-5, "got {len}");
    assert!((SPRING_MARGIN - 0.1).abs() < 1e-6);
}

#[test]
fn wall_at_thirty_centimetres_leaves_0_2_metres() {
    let len = pulled_spring_length(FULL, Some(0.3));
    assert!((len - 0.2).abs() < 1e-5, "got {len}");
}

#[test]
fn wall_closer_than_the_margin_never_goes_negative() {
    assert_eq!(pulled_spring_length(FULL, Some(0.05)), 0.0);
}

#[test]
fn wall_beyond_the_full_spring_keeps_the_full_spring() {
    assert_eq!(pulled_spring_length(FULL, Some(6.0)), FULL);
}

#[test]
fn body_is_hidden_only_under_the_hide_distance() {
    assert_eq!(CAMERA_BODY_HIDE_M, 1.0);
    assert!(body_hidden(0.9));
    assert!(!body_hidden(1.0));
    assert!(!body_hidden(FULL));
}
