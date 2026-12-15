use super::*;
use game::mystery::FragmentKind;

fn config() -> MysteryConfig {
    MysteryConfig::from_json(
        r#"{"fragments":[
        {"id":"n1","kind":"note","text":"first","where":"camp","pos":[0,0]},
        {"id":"p1","kind":"place","text":"place line","where":"camp","pos":[3,0]}]}"#,
    )
    .expect("test config")
}

fn play_with_spots() -> MysteryPlay {
    let config = config();
    let mut play = MysteryPlay::with_config(Some(config.clone()));
    play.spots = resolve_spots(&config, |_, p| Some(Vec3::new(p.x, 0.0, p.y)));
    play
}

#[test]
fn read_counts_once_and_fills_the_toast() {
    let mut play = play_with_spots();
    let line = play.read("n1").expect("first read");
    assert_eq!((line.count, line.total), (1, 2));
    assert_eq!(MysteryPlay::toast(&line), "Fragment 1/2");
    assert!(play.read("n1").is_none());
    assert!(play.read("missing").is_none());
}

#[test]
fn places_speak_only_at_night_and_close_by() {
    let mut play = play_with_spots();
    assert!(play.place_line(Vec3::new(3.0, 0.0, 0.0), false).is_none());
    assert!(play.place_line(Vec3::new(100.0, 0.0, 0.0), true).is_none());
    assert_eq!(play.place_line(Vec3::new(3.0, 0.0, 0.0), true).map(|l| l.text), Some("place line".into()));
    assert!(play.place_line(Vec3::new(3.0, 0.0, 0.0), true).is_none());
}

#[test]
fn page_shows_found_lines_only() {
    let mut play = play_with_spots();
    assert_eq!(play.page_lines(), vec!["...".to_string(), "...".to_string()]);
    play.read("n1");
    assert_eq!(play.page_lines(), vec!["first".to_string(), "...".to_string()]);
}

#[test]
fn save_round_trip_and_old_saves_start_empty() {
    let mut play = play_with_spots();
    play.read("n1");
    let mut back = MysteryPlay::with_config(None);
    back.load_save(&play.to_save());
    assert_eq!(back.state(), play.state());
    back.load_save(&serde_json::Value::Null);
    assert_eq!(back.state().count(), 0);
}

#[test]
fn unknown_place_is_skipped() {
    let spots = resolve_spots(&config(), |loc, p| (loc == "camp").then(|| Vec3::new(p.x, 0.0, p.y)));
    assert_eq!(spots.len(), 2);
    assert!(resolve_spots(&config(), |_, _| None).is_empty());
    assert!(model_for(FragmentKind::Place).is_none());
    assert_eq!(model_for(FragmentKind::Note), Some("body_sheet"));
}
